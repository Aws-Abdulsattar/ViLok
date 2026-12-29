//! Immutable trees for the opt-in source preview. All sizes are preflighted
//! before retaining values; successful and failed runs share normal list quotas.
use super::*;
use crate::nested_collection_prototype as model;

#[derive(Debug, Copy, Clone, PartialEq)]
pub(super) struct Shape {
    pub kind: ElementKind,
    pub depth: usize,
}
impl Shape {
    pub fn scalar(self) -> Kind {
        match self.kind {
            ElementKind::Text => Kind::Text,
            ElementKind::Boolean => Kind::Boolean,
            _ => Kind::Number,
        }
    }
    fn item_type(self, depth: usize) -> Result<model::ValueType, Fault> {
        let mut ty = match self.kind {
            ElementKind::Text => model::ValueType::text(),
            ElementKind::Boolean => model::ValueType::boolean(),
            _ => model::ValueType::number(),
        };
        for _ in 1..depth {
            ty = model::ValueType::list_of(ty).map_err(|e| e.to_string())?;
        }
        Ok(ty)
    }
}

pub(super) enum Tree<'a> {
    Branch(Vec<Tree<'a>>),
    Leaf(Term<'a>),
}
pub(super) struct Spec<'a> {
    pub shape: Shape,
    pub tree: Tree<'a>,
}
#[derive(Debug)]
pub(super) struct Nested {
    pub shape: Shape,
    root: model::CollectionValue,
    _storage: crate::list::StorageClaim,
}

// Walk before allocating runtime storage; charge visits up front, including
// bounded revalidation work in each ancestor in the reference constructor.
fn measure(
    tree: &Tree<'_>,
    values: &Values<'_>,
    budget: &RunBudget,
    depth: usize,
    total: &mut (usize, usize),
) -> Result<(), Fault> {
    budget.charge_steps(depth + 1).map_err(|e| e.to_string())?;
    total.0 = total
        .0
        .checked_add(1)
        .ok_or_else(|| "Too many nested values.".to_owned())?;
    match tree {
        Tree::Branch(items) => {
            for item in items {
                measure(item, values, budget, depth + 1, total)?;
            }
        }
        Tree::Leaf(t) => {
            if let Value::Text(text) = t.get(values) {
                total.1 = total
                    .1
                    .checked_add(text.len())
                    .ok_or_else(|| "Too much nested text.".to_owned())?;
                budget.charge_steps(text.len()).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

fn build(
    shape: Shape,
    tree: &Tree<'_>,
    remaining: usize,
    values: &Values<'_>,
) -> Result<model::Value, Fault> {
    match tree {
        Tree::Leaf(t) => match t.get(values) {
            Value::Number(n) => Ok(model::Value::number(n)),
            Value::Boolean(b) => Ok(model::Value::boolean(b)),
            Value::Text(text) => {
                let mut copy = String::new();
                copy.try_reserve_exact(text.len())
                    .map_err(|_| "Could not reserve memory for nested text.".to_owned())?;
                copy.push_str(&text);
                Ok(model::Value::text(copy))
            }
            _ => Err("A leaf must be a scalar.".to_owned().into()),
        },
        Tree::Branch(items) => {
            let mut children = Vec::new();
            children
                .try_reserve_exact(items.len())
                .map_err(|_| "Could not reserve nested storage.".to_owned())?;
            for child in items {
                children.push(build(shape, child, remaining - 1, values)?);
            }
            let node = model::CollectionValue::new(
                shape.item_type(remaining)?,
                children,
                model::Limits::default(),
            )
            .map_err(|e| e.to_string())?;
            Ok(model::Value::collection(node))
        }
    }
}

impl Nested {
    pub fn create(spec: &Spec<'_>, values: &Values<'_>, budget: &RunBudget) -> Result<Self, Fault> {
        let mut totals = (0, 0);
        measure(&spec.tree, values, budget, 0, &mut totals)?;
        let storage = budget
            .claim_storage(totals.0, totals.1)
            .map_err(|e| e.to_string())?;
        let root = build(spec.shape, &spec.tree, spec.shape.depth, values)?
            .into_collection()
            .ok_or_else(|| "Expected a nested collection.".to_owned())?;
        Ok(Self {
            shape: spec.shape,
            root,
            _storage: storage,
        })
    }
    /// Shared immutable access for the bounded JSON formatter.
    pub(super) fn json_root(&self) -> &model::CollectionValue {
        &self.root
    }

    pub fn len(&self) -> usize {
        self.root.len()
    }
    pub fn leaf(
        &self,
        path: &[Term<'_>],
        values: &Values<'_>,
        budget: &RunBudget,
    ) -> Result<Value, Fault> {
        let mut node = &self.root;
        for (level, t) in path.iter().enumerate() {
            budget.charge_steps(1).map_err(|e| e.to_string())?;
            let idx=t.number(values).to_i64().and_then(|v|usize::try_from(v).ok()).and_then(|v|v.checked_sub(1)).filter(|i|*i<node.len())
                .ok_or_else(|| Fault::skippable(format!("Path position {} must be a whole number between 1 and {} (this level's length).",level+1,node.len())))?;
            let val = &node.items()[idx];
            if level + 1 == path.len() {
                return match val.scalar_ref() {
                    Some(model::ScalarRef::Number(n)) => Ok(Value::Number(n)),
                    Some(model::ScalarRef::Boolean(b)) => Ok(Value::Boolean(b)),
                    Some(model::ScalarRef::Text(text)) => {
                        budget.charge_steps(text.len()).map_err(|e| e.to_string())?;
                        Ok(Value::Text(Rc::from(text)))
                    }
                    None => Err("This path ends at a collection instead of a scalar."
                        .to_owned()
                        .into()),
                };
            }
            node = val
                .collection_ref()
                .ok_or_else(|| "This path continues past a scalar.".to_owned())?;
        }
        Err("A nested path needs at least one position."
            .to_owned()
            .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::RunLimits;

    #[test]
    fn aggregate_claim_released_after_drop_and_unchanged_on_failure() {
        let budget = RunBudget::with_limits(RunLimits {
            max_live_elements: 4,
            max_live_text_bytes: 2,
            max_iterations: 100,
        });
        let vals = Values::new();
        let spec = Spec {
            shape: Shape {
                kind: ElementKind::Text,
                depth: 2,
            },
            tree: Tree::Branch(vec![Tree::Branch(vec![Tree::Leaf(Term::Literal(
                Value::Text(Rc::from("é")),
            ))])]),
        };
        let n = Nested::create(&spec, &vals, &budget).unwrap();
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (3, 2));
        let mut ordinary = List::new_typed(ElementKind::Decimal, ListLimits::default(), &budget);
        ordinary
            .add(ListElement::decimal(Decimal::from(1)))
            .unwrap();
        assert!(Nested::create(&spec, &vals, &budget).is_err());
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (4, 2));
        let before = budget.steps();
        drop(n);
        assert_eq!((budget.live_elements(), budget.live_text_bytes()), (1, 0));
        assert_eq!(budget.steps(), before);
    }
}
