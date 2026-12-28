//! Source adapter for the original bounded tuple prototype (#141/#122).
use super::*;
use crate::tuple_prototype as model;

/// Ordered scalar types encoded in two bits per position. Zero is unused.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shape(u16);
impl Shape {
    pub fn empty() -> Self {
        Self(0)
    }
    pub fn push(&mut self, kind: Kind) -> Result<(), String> {
        let tag = match kind {
            Kind::Number => 1,
            Kind::Text => 2,
            Kind::Boolean => 3,
            _ => return Err("Tuple positions must be text, numbers or yes/no values.".into()),
        };
        let index = self.len();
        if index >= model::MAX_FIELDS {
            return Err("A tuple holds at most 8 values.".into());
        }
        self.0 |= tag << (index * 2);
        Ok(())
    }
    pub fn len(self) -> usize {
        (0..model::MAX_FIELDS)
            .take_while(|i| (self.0 >> (i * 2)) & 3 != 0)
            .count()
    }
    pub fn at(self, one: usize) -> Option<Kind> {
        if one == 0 || one > self.len() {
            return None;
        }
        match (self.0 >> ((one - 1) * 2)) & 3 {
            1 => Some(Kind::Number),
            2 => Some(Kind::Text),
            3 => Some(Kind::Boolean),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub(super) struct Tuple {
    pub shape: Shape,
    pub fields: Vec<Value>,
    bytes: usize,
    _claim: crate::list::StorageClaim,
}

fn scalar(value: &Value) -> Result<model::Scalar<'_>, Fault> {
    match value {
        Value::Number(n) => Ok(model::Scalar::Number(*n)),
        Value::Text(t) => Ok(model::Scalar::Text(t)),
        Value::Boolean(b) => Ok(model::Scalar::Boolean(*b)),
        _ => Err("A tuple position holds one scalar value.".into()),
    }
}

pub(super) fn lookup<'v>(values: &'v Values<'_>, name: &str) -> Result<&'v Rc<Tuple>, Fault> {
    match values.get(name) {
        Some(Value::Tuple(tuple)) => Ok(tuple),
        _ => Err("Expected a tuple.".into()),
    }
}

impl Tuple {
    pub fn new(fields: Vec<Value>, shape: Shape, budget: &RunBudget) -> Result<Self, Fault> {
        let mut descriptors = [model::Scalar::Boolean(false); model::MAX_FIELDS];
        if fields.len() > model::MAX_FIELDS || fields.len() != shape.len() {
            return Err("The tuple has an invalid shape.".into());
        }
        let mut bytes = 0usize;
        for (index, field) in fields.iter().enumerate() {
            if shape.at(index + 1) != Some(field.kind()) {
                return Err("The tuple position has the wrong kind.".into());
            }
            descriptors[index] = scalar(field)?;
            if let Value::Text(text) = field {
                bytes = bytes
                    .checked_add(text.len())
                    .ok_or_else(|| Fault::from("Tuple text limit reached."))?;
            }
        }
        model::Tuple::validate(
            &descriptors[..fields.len()],
            &model::Limits {
                fields: model::MAX_FIELDS,
                text_bytes: model::MAX_TEXT_BYTES,
            },
        )
        .map_err(|_| Fault::from("The tuple reached its field or text limit."))?;
        budget
            .charge_steps(fields.len().saturating_add(bytes))
            .map_err(|e| e.to_string())?;
        let claim = budget
            .claim_storage(fields.len(), bytes)
            .map_err(|e| e.to_string())?;
        Ok(Self {
            shape,
            fields,
            bytes,
            _claim: claim,
        })
    }
    pub fn work(&self) -> usize {
        self.fields.len().saturating_add(self.bytes)
    }
    pub fn get(&self, one: usize, budget: &RunBudget) -> Result<Value, Fault> {
        let field = one
            .checked_sub(1)
            .and_then(|index| self.fields.get(index))
            .ok_or_else(|| Fault::skippable("This tuple has no such position."))?;
        budget
            .charge_steps(match field {
                Value::Text(t) => t.len().saturating_add(1),
                _ => 1,
            })
            .map_err(|e| e.to_string())?;
        Ok(field.clone())
    }
    pub fn display(&self, limit: usize, budget: &RunBudget) -> Result<String, Fault> {
        budget
            .charge_steps(self.work())
            .map_err(|e| e.to_string())?;
        let mut out = String::from("(");
        for (index, field) in self.fields.iter().enumerate() {
            if index > 0 {
                out.push_str(", ");
            }
            match field {
                Value::Number(n) => out.push_str(&n.to_string()),
                Value::Boolean(b) => out.push_str(if *b { "yes" } else { "no" }),
                Value::Text(t) => out.push_str(&format!("{t:?}")),
                _ => return Err("Expected a scalar tuple field.".into()),
            }
            if out.len() > limit {
                return Err("The tuple text exceeds the host's value size limit.".into());
            }
        }
        out.push(')');
        if out.len() > limit {
            return Err("The tuple text exceeds the host's value size limit.".into());
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::RunLimits;

    fn text(value: &str) -> Value {
        Value::Text(Rc::from(value))
    }
    fn shape() -> Shape {
        let mut shape = Shape::empty();
        shape.push(Kind::Number).unwrap();
        shape.push(Kind::Text).unwrap();
        shape
    }

    #[test]
    fn shared_claims_and_work_are_atomic_and_release_on_last_reference() {
        let budget = RunBudget::with_limits(RunLimits {
            max_live_elements: 2,
            max_live_text_bytes: 3,
            max_iterations: 50,
        });
        let tuple = Rc::new(
            Tuple::new(
                vec![Value::Number(Decimal::from(1)), text("xy")],
                shape(),
                &budget,
            )
            .unwrap(),
        );
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (2, 2));
        assert!(
            Tuple::new(
                vec![Value::Number(Decimal::from(2)), text("z")],
                shape(),
                &budget
            )
            .is_err()
        );
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (2, 2));
        let alias = Rc::clone(&tuple);
        drop(tuple);
        assert_eq!(budget.live_elements(), 2);
        assert_eq!(alias.get(2, &budget).unwrap(), text("xy"));
        drop(alias);
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (0, 0));
        let exhausted = RunBudget::with_limits(RunLimits {
            max_live_elements: 10,
            max_live_text_bytes: 10,
            max_iterations: 3,
        });
        assert!(
            !Tuple::new(
                vec![Value::Number(Decimal::from(1)), text("xy")],
                shape(),
                &exhausted
            )
            .unwrap_err()
            .skippable
        );
        assert_eq!(
            (exhausted.live_elements(), exhausted.live_text_bytes()),
            (0, 0)
        );
    }
}
