//! Candidate dictionary storage: deterministic insertion order, exact UTF-8
//! keys, scalar-only values, and shared live resource reservations.
use super::*;
use crate::list::StorageClaim;

#[derive(Debug)]
struct Entry {
    key: Rc<str>,
    value: Value,
    claim: StorageClaim,
}

#[derive(Debug)]
pub(super) struct Dictionary {
    pub kind: ElementKind,
    entries: Vec<Entry>,
    text_bytes: usize,
    limits: ListLimits,
}

pub(super) fn lookup<'v>(
    values: &'v Values<'_>,
    name: &str,
) -> Result<&'v RefCell<Dictionary>, Fault> {
    match values.get(name) {
        Some(Value::Dictionary(dictionary)) => Ok(dictionary),
        _ => Err("Expected a dictionary.".into()),
    }
}

fn text_bytes(value: &Value) -> usize {
    match value {
        Value::Text(text) => text.len(),
        _ => 0,
    }
}

impl Dictionary {
    pub fn new(kind: ElementKind) -> Self {
        Self {
            kind,
            entries: Vec::new(),
            text_bytes: 0,
            limits: ListLimits::default(),
        }
    }

    /// Borrow entries without cloning or changing insertion order; callers must
    /// account for their own visits and any sorted/copy output.
    pub(super) fn json_entries(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.entries
            .iter()
            .map(|entry| (entry.key.as_ref(), &entry.value))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    fn key(&self, value: Value) -> Result<Rc<str>, Fault> {
        let Value::Text(key) = value else {
            return Err("A dictionary key must be text.".into());
        };
        if key.len() > self.limits.max_text_bytes {
            return Err("The dictionary key exceeds its text limit.".into());
        }
        Ok(key)
    }

    fn find(&self, key: &str, budget: &RunBudget) -> Result<Option<usize>, Fault> {
        // Count every visit including the worst-case compared key bytes.
        for (index, entry) in self.entries.iter().enumerate() {
            budget
                .charge_steps(entry.key.len().min(key.len()).saturating_add(1))
                .map_err(|e| e.to_string())?;
            if entry.key.as_ref() == key {
                return Ok(Some(index));
            }
        }
        Ok(None)
    }

    fn missing() -> Fault {
        Fault::skippable("This key is missing from the dictionary.")
    }

    pub fn set(&mut self, key: Value, value: Value, budget: &RunBudget) -> Result<(), Fault> {
        let key = self.key(key)?;
        let actual = match value.kind() {
            Kind::Text => ElementKind::Text,
            Kind::Number => ElementKind::Decimal,
            Kind::Boolean => ElementKind::Boolean,
            _ => return Err("A dictionary holds only scalar values.".into()),
        };
        if actual != self.kind {
            return Err("The dictionary holds a different scalar kind.".into());
        }
        let bytes = key
            .len()
            .checked_add(text_bytes(&value))
            .ok_or_else(|| Fault::from("Dictionary text is too large."))?;
        let index = self.find(&key, budget)?;
        let old = index.map_or(0, |i| {
            self.entries[i].key.len() + text_bytes(&self.entries[i].value)
        });
        let next = self
            .text_bytes
            .checked_sub(old)
            .and_then(|n| n.checked_add(bytes))
            .filter(|&n| n <= self.limits.max_text_bytes)
            .ok_or_else(|| Fault::from("The dictionary reached its text limit."))?;
        budget
            .charge_steps(bytes.saturating_add(1))
            .map_err(|e| e.to_string())?;
        if let Some(index) = index {
            let entry = &mut self.entries[index];
            entry
                .claim
                .replace_text_bytes(bytes)
                .map_err(|e| e.to_string())?;
            entry.value = value;
        } else {
            if self.entries.len() >= self.limits.max_elements {
                return Err("The dictionary reached its item limit.".into());
            }
            let claim = budget.claim_storage(1, bytes).map_err(|e| e.to_string())?;
            self.entries
                .try_reserve(1)
                .map_err(|_| Fault::from("Could not reserve dictionary storage."))?;
            self.entries.push(Entry { key, value, claim });
        }
        self.text_bytes = next;
        Ok(())
    }

    pub fn get(&self, key: Value, budget: &RunBudget) -> Result<Value, Fault> {
        let key = self.key(key)?;
        let i = self.find(&key, budget)?.ok_or_else(Self::missing)?;
        budget
            .charge_steps(text_bytes(&self.entries[i].value).saturating_add(1))
            .map_err(|e| e.to_string())?;
        Ok(self.entries[i].value.clone())
    }

    pub fn remove(&mut self, key: Value, budget: &RunBudget) -> Result<(), Fault> {
        let key = self.key(key)?;
        let i = self.find(&key, budget)?.ok_or_else(Self::missing)?;
        budget
            .charge_steps(self.entries.len() - i)
            .map_err(|e| e.to_string())?;
        let entry = self.entries.remove(i);
        self.text_bytes -= entry.key.len() + text_bytes(&entry.value);
        drop(entry);
        Ok(())
    }

    pub fn keys(&self, budget: &RunBudget) -> Result<List<ListElement>, Fault> {
        let mut list = List::new_typed(ElementKind::Text, ListLimits::default(), budget);
        for entry in &self.entries {
            budget
                .charge_steps(entry.key.len().saturating_add(1))
                .map_err(|e| e.to_string())?;
            list.add(ListElement::text_rc(entry.key.clone()))
                .map_err(|e| e.to_string())?;
        }
        Ok(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::RunLimits;

    fn text(text: &str) -> Value {
        Value::Text(Rc::from(text))
    }

    #[test]
    fn per_dictionary_bounds_do_not_depend_on_shared_limit() {
        let budget = RunBudget::new();
        let mut dict = Dictionary::new(ElementKind::Text);
        dict.limits = ListLimits {
            max_elements: 2,
            max_text_bytes: 6,
        };
        dict.set(text("a"), text("x"), &budget).unwrap();
        dict.set(text("b"), text("yyy"), &budget).unwrap();
        assert_eq!(dict.len(), 2);
        assert!(dict.set(text("c"), text(""), &budget).is_err());
        assert!(dict.set(text("a"), text("xx"), &budget).is_err());
        assert!(dict.get(text("1234567"), &budget).is_err());
        assert_eq!(dict.get(text("a"), &budget).unwrap(), text("x"));
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (2, 6));
        dict.remove(text("a"), &budget).unwrap();
        dict.set(text("c"), text("z"), &budget).unwrap();
        let snapshot = dict.keys(&budget).unwrap();
        assert_eq!(snapshot.len(), 2);
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (4, 8));
        drop(dict);
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (2, 2));
        drop(snapshot);
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (0, 0));
    }

    #[test]
    fn update_at_capacity_is_atomic_and_releases_shared_reservations() {
        let budget = RunBudget::with_limits(RunLimits {
            max_live_elements: 2,
            max_live_text_bytes: 5,
            max_iterations: 200,
        });
        let mut dict = Dictionary::new(ElementKind::Text);
        dict.set(text("a"), text("xx"), &budget).unwrap();
        dict.set(text("b"), text("z"), &budget).unwrap();
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (2, 5));
        assert!(dict.set(text("a"), text("xxx"), &budget).is_err());
        assert_eq!(dict.get(text("a"), &budget).unwrap(), text("xx"));
        dict.set(text("a"), text("y"), &budget).unwrap();
        assert_eq!(dict.get(text("a"), &budget).unwrap(), text("y"));
        assert!(dict.set(text("c"), text(""), &budget).is_err());
        assert!(dict.remove(text("missing"), &budget).unwrap_err().skippable);
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (2, 4));
        dict.remove(text("b"), &budget).unwrap();
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (1, 2));
        drop(dict);
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (0, 0));
    }
}
