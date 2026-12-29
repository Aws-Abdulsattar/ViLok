use super::*;
use crate::list::StorageClaim;
use crate::set_prototype::{BoundedSet, MAX_SET_ITEMS, MAX_TEXT_LEN, SetKind, SetValue};

#[derive(Debug)]
pub(super) struct OrderedSet {
    pub kind: ElementKind,
    model: BoundedSet,
    claims: Vec<StorageClaim>,
}

pub(super) fn lookup<'v>(
    values: &'v Values<'_>,
    name: &str,
) -> Result<&'v RefCell<OrderedSet>, Fault> {
    match values.get(name) {
        Some(Value::Set(set)) => Ok(set),
        _ => Err("Expected a typed set.".into()),
    }
}

impl OrderedSet {
    pub fn new(kind: ElementKind) -> Self {
        let model_kind = match kind {
            ElementKind::Text => SetKind::Text,
            ElementKind::Number | ElementKind::Decimal => SetKind::Number,
            ElementKind::Boolean => SetKind::Flag,
        };
        Self {
            kind,
            model: BoundedSet::new(model_kind),
            claims: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.model.len()
    }

    fn value(&self, value: Value, budget: &RunBudget) -> Result<SetValue, Fault> {
        match value {
            Value::Text(text) if self.kind == ElementKind::Text => {
                if text.len() > MAX_TEXT_LEN {
                    return Err("The set reached its text length limit.".into());
                }
                budget
                    .charge_steps(text.len().saturating_add(1))
                    .map_err(|e| e.to_string())?;
                let mut copy = String::new();
                copy.try_reserve_exact(text.len())
                    .map_err(|_| Fault::from("Could not reserve set text."))?;
                copy.push_str(&text);
                Ok(SetValue::Text(copy))
            }
            Value::Number(number)
                if matches!(self.kind, ElementKind::Number | ElementKind::Decimal) =>
            {
                let rendered = number.to_string();
                budget
                    .charge_steps(rendered.len().saturating_add(1))
                    .map_err(|e| e.to_string())?;
                Ok(SetValue::Number(rendered))
            }
            Value::Boolean(flag) if self.kind == ElementKind::Boolean => Ok(SetValue::Flag(flag)),
            _ => Err("The value must match this set's declared scalar kind.".into()),
        }
    }

    fn index(&self, value: &SetValue, budget: &RunBudget) -> Result<Option<usize>, Fault> {
        for (index, stored) in self.model.items().iter().enumerate() {
            let work = match (stored, value) {
                (SetValue::Text(a), SetValue::Text(b))
                | (SetValue::Number(a), SetValue::Number(b)) => {
                    a.len().min(b.len()).saturating_add(1)
                }
                _ => 1,
            };
            budget.charge_steps(work).map_err(|e| e.to_string())?;
            if value == stored {
                return Ok(Some(index));
            }
        }
        Ok(None)
    }

    pub fn contains(&self, value: Value, budget: &RunBudget) -> Result<bool, Fault> {
        let value = self.value(value, budget)?;
        Ok(self.index(&value, budget)?.is_some())
    }

    pub fn add(&mut self, value: Value, budget: &RunBudget) -> Result<(), Fault> {
        let value = self.value(value, budget)?;
        if self.index(&value, budget)?.is_some() {
            return Ok(());
        }
        if self.len() >= MAX_SET_ITEMS {
            return Err("The set reached its item limit.".into());
        }
        let bytes = match &value {
            SetValue::Text(text) => text.len(),
            _ => 0,
        };
        let work = match &value {
            SetValue::Text(s) | SetValue::Number(s) => s.len().saturating_add(1),
            _ => 1,
        };
        // The contributor model repeats the membership scan and canonicalizes a copy.
        budget
            .charge_steps(work.saturating_mul(self.len().saturating_add(2)))
            .map_err(|e| e.to_string())?;
        let claim = budget.claim_storage(1, bytes).map_err(|e| e.to_string())?;
        self.claims
            .try_reserve(1)
            .map_err(|_| Fault::from("Could not reserve set storage."))?;
        if !self.model.add(value).map_err(Fault::from)? {
            return Err("The checked set insertion was inconsistent.".into());
        }
        self.claims.push(claim);
        Ok(())
    }

    pub fn remove(&mut self, value: Value, budget: &RunBudget) -> Result<(), Fault> {
        let value = self.value(value, budget)?;
        let Some(index) = self.index(&value, budget)? else {
            return Ok(());
        };
        let work = match &value {
            SetValue::Text(s) | SetValue::Number(s) => s.len().saturating_add(1),
            _ => 1,
        };
        budget
            .charge_steps(
                work.saturating_mul(index.saturating_add(2))
                    .saturating_add(self.len() - index),
            )
            .map_err(|e| e.to_string())?;
        if !self.model.remove(&value).map_err(Fault::from)? {
            return Err("The checked set removal was inconsistent.".into());
        }
        self.claims.remove(index);
        Ok(())
    }

    pub fn display(&self, limit: usize, budget: &RunBudget) -> Result<String, Fault> {
        // Bound the exact UTF-8 rendering before allocating it.
        let kind = match self.kind {
            ElementKind::Text => "text",
            ElementKind::Number | ElementKind::Decimal => "number",
            ElementKind::Boolean => "boolean",
        };
        let mut size = "set of  []".len() + kind.len();
        for (i, value) in self.model.items().iter().enumerate() {
            let bytes = match value {
                SetValue::Text(s) => s
                    .len()
                    .saturating_add(s.bytes().filter(|b| matches!(b, b'\\' | b'"')).count())
                    .saturating_add(2),
                SetValue::Number(n) => n.len(),
                SetValue::Flag(true) => 3,
                SetValue::Flag(false) => 2,
            };
            size = size
                .checked_add(bytes)
                .and_then(|n| n.checked_add(if i == 0 { 0 } else { 2 }))
                .ok_or_else(|| Fault::from("Set display exceeds its size limit."))?;
        }
        if size > limit {
            return Err("Set display exceeds its size limit.".into());
        }
        budget.charge_steps(size).map_err(|e| e.to_string())?;
        let mut result = String::new();
        result
            .try_reserve_exact(size)
            .map_err(|_| Fault::from("Could not reserve set display."))?;
        result.push_str("set of ");
        result.push_str(kind);
        result.push_str(" [");
        for (i, value) in self.model.items().iter().enumerate() {
            if i != 0 {
                result.push_str(", ");
            }
            match value {
                SetValue::Text(s) => {
                    result.push('"');
                    for c in s.chars() {
                        if matches!(c, '\\' | '"') {
                            result.push('\\');
                        }
                        result.push(c);
                    }
                    result.push('"');
                }
                SetValue::Number(n) => result.push_str(n),
                SetValue::Flag(flag) => result.push_str(if *flag { "yes" } else { "no" }),
            }
        }
        result.push(']');
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::RunLimits;
    fn text(s: &str) -> Value {
        Value::Text(Rc::from(s))
    }

    #[test]
    fn claims_release_and_duplicate_at_capacity() {
        let budget = RunBudget::with_limits(RunLimits {
            max_live_elements: 1,
            max_live_text_bytes: 3,
            max_iterations: 100,
        });
        let mut set = OrderedSet::new(ElementKind::Text);
        set.add(text("yes"), &budget).unwrap();
        set.add(text("yes"), &budget).unwrap();
        assert!(!set.add(text("no"), &budget).unwrap_err().skippable);
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (1, 3));
        set.remove(text("abs"), &budget).unwrap();
        set.remove(text("yes"), &budget).unwrap();
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (0, 0));
        assert_eq!(set.len(), 0);
    }
}
