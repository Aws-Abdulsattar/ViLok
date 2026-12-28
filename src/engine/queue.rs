//! Default-off queue source preview. Every retained entry carries its live
//! storage reservation through priority reordering and release on removal/drop.
use super::*;
use crate::queue_prototype as model;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Shape {
    pub mode: model::Mode,
    pub element: model::Kind,
}
impl Shape {
    pub fn scalar(self) -> Kind {
        match self.element {
            model::Kind::Text => Kind::Text,
            model::Kind::Number => Kind::Number,
            model::Kind::Boolean => Kind::Boolean,
        }
    }
    pub fn description(self) -> &'static str {
        match self.mode {
            model::Mode::Fifo => "queue",
            model::Mode::Priority => "priority queue",
        }
    }
}

#[derive(Debug)]
pub(super) struct Queue {
    pub shape: Shape,
    entries: model::Queue<crate::list::StorageClaim>,
}

fn queue_fault(error: model::Error) -> Fault {
    match error {
        model::Error::WrongMode => Fault::from("This queue uses a different priority mode."),
        model::Error::WrongKind => Fault::from("This queue holds a different scalar kind."),
        model::Error::Full => Fault::from("The queue reached its item limit."),
        model::Error::TextLimit => Fault::from("The queue reached its text limit."),
        model::Error::Memory => Fault::from("Could not reserve queue storage."),
        model::Error::Empty => {
            Fault::skippable("This queue is empty; there is no value to dequeue.")
        }
    }
}

pub(super) fn lookup<'v>(values: &'v Values<'_>, name: &str) -> Result<&'v RefCell<Queue>, Fault> {
    match values.get(name) {
        Some(Value::Queue(queue)) => Ok(queue),
        _ => Err(Fault::from("Expected a queue here.")),
    }
}

impl Queue {
    pub fn new(shape: Shape) -> Self {
        let limits = ListLimits::default();
        Self {
            shape,
            entries: model::Queue::with_token(
                shape.mode,
                shape.element,
                limits.max_elements,
                limits.max_text_bytes,
            ),
        }
    }

    pub fn enqueue(
        &mut self,
        value: Value,
        priority: Option<Decimal>,
        budget: &RunBudget,
    ) -> Result<(), Fault> {
        let (kind, bytes) = match &value {
            Value::Text(text) => (model::Kind::Text, text.len()),
            Value::Number(_) => (model::Kind::Number, 0),
            Value::Boolean(_) => (model::Kind::Boolean, 0),
            _ => return Err(Fault::from("A queue holds only its declared scalar kind.")),
        };
        self.entries
            .preflight(kind, bytes, priority)
            .map_err(queue_fault)?;
        let visits = if self.shape.mode == model::Mode::Priority {
            self.entries.len()
        } else {
            0
        };
        let work = visits
            .checked_add(bytes)
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| Fault::from("Queue work is too large."))?;
        budget.charge_steps(work).map_err(|e| e.to_string())?;
        let reservation = budget.claim_storage(1, bytes).map_err(|e| e.to_string())?;
        let entry = match value {
            Value::Text(text) => {
                let mut owned = String::new();
                owned
                    .try_reserve_exact(bytes)
                    .map_err(|_| Fault::from("Could not reserve queue text."))?;
                owned.push_str(&text);
                model::Value::Text(owned)
            }
            Value::Number(number) => model::Value::Number(number),
            Value::Boolean(value) => model::Value::Boolean(value),
            _ => unreachable!("validated scalar"),
        };
        self.entries
            .enqueue_owned(entry, priority, reservation)
            .map_err(queue_fault)
    }

    pub fn dequeue(&mut self, budget: &RunBudget) -> Result<Value, Fault> {
        // Convert the result and charge copying before removing the front entry.
        let front = self
            .entries
            .front()
            .ok_or_else(|| queue_fault(model::Error::Empty))?;
        let bytes = match front {
            model::Value::Text(text) => text.len(),
            _ => 0,
        };
        budget
            .charge_steps(
                bytes
                    .checked_add(1)
                    .ok_or_else(|| Fault::from("Queue work is too large."))?,
            )
            .map_err(|e| e.to_string())?;
        let result = match front {
            model::Value::Text(text) => Value::Text(Rc::from(text.as_str())),
            model::Value::Number(number) => Value::Number(*number),
            model::Value::Boolean(value) => Value::Boolean(*value),
        };
        let (_entry, reservation) = self.entries.dequeue_owned().map_err(queue_fault)?;
        drop(reservation);
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::RunLimits;

    #[test]
    fn queue_claims_share_live_storage_and_release_in_priority_order() {
        let budget = RunBudget::with_limits(RunLimits {
            max_live_elements: 3,
            max_live_text_bytes: 5,
            max_iterations: 100,
        });
        let mut queue = Queue::new(Shape {
            mode: model::Mode::Priority,
            element: model::Kind::Text,
        });
        queue
            .enqueue(Value::Text(Rc::from("aa")), Some(Decimal::from(1)), &budget)
            .unwrap();
        queue
            .enqueue(Value::Text(Rc::from("b")), Some(Decimal::from(2)), &budget)
            .unwrap();
        let mut list = List::new_typed(ElementKind::Decimal, ListLimits::default(), &budget);
        list.add(ListElement::decimal(Decimal::from(1))).unwrap();
        assert!(
            queue
                .enqueue(
                    Value::Text(Rc::from("ccc")),
                    Some(Decimal::from(9)),
                    &budget
                )
                .is_err()
        );
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (3, 3));
        assert!(matches!(queue.dequeue(&budget).unwrap(), Value::Text(t) if t.as_ref() == "b"));
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (2, 2));
        let steps = budget.steps();
        drop(queue);
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (1, 0));
        assert_eq!(budget.steps(), steps);
    }
}
