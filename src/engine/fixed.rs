//! Default-off candidate source integration. Fixed collections use the same
//! element, text and cumulative work ledgers as ordinary lists in this run.
use super::*;
use crate::matrix_prototype::{MatrixLimits, checked_dimensions};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum FixedKind {
    Numbers,
    Text,
    Matrix,
}
impl FixedKind {
    pub(super) fn description(self) -> &'static str {
        match self {
            Self::Numbers => "array of numbers",
            Self::Text => "array of text",
            Self::Matrix => "matrix",
        }
    }
    pub(super) fn scalar(self) -> Kind {
        if self == Self::Text {
            Kind::Text
        } else {
            Kind::Number
        }
    }
}

pub(super) struct Fill<'a> {
    pub kind: FixedKind,
    pub first: Term<'a>,
    pub second: Option<Term<'a>>,
    pub fill: Term<'a>,
}
pub(super) struct FixedPosition<'a>(pub Term<'a>, pub Option<Term<'a>>);
#[derive(Debug)]
pub(super) struct Fixed {
    pub kind: FixedKind,
    pub first: usize,
    pub columns: usize,
    slots: List<ListElement>,
}

pub(super) fn lookup<'v>(values: &'v Values<'_>, name: &str) -> Result<&'v RefCell<Fixed>, Fault> {
    match values.get(name) {
        Some(Value::Fixed(f)) => Ok(f),
        _ => Err("Expected a fixed collection here.".to_owned().into()),
    }
}

fn count(n: Decimal) -> Result<usize, Fault> {
    n.to_i64()
        .and_then(|v| usize::try_from(v).ok())
        .ok_or_else(|| Fault::skippable("Use a nonnegative whole number for the size."))
}

fn one_based(n: Decimal, bound: usize) -> Result<usize, Fault> {
    n.to_i64().and_then(|v| usize::try_from(v).ok()).and_then(|v| v.checked_sub(1))
        .filter(|v| *v < bound)
        .ok_or_else(|| Fault::skippable(format!("Position is outside this dimension (size {bound}); positions start at 1 and must be whole numbers.")))
}

impl Fixed {
    pub(super) fn filled(
        kind: FixedKind,
        first: Decimal,
        second: Option<Decimal>,
        fill: Value,
        budget: &RunBudget,
    ) -> Result<Self, Fault> {
        if fill.kind() != kind.scalar() {
            return Err("The fill value does not match the declared element type."
                .to_owned()
                .into());
        }
        let first = count(first)?;
        let limits = ListLimits::default();
        let columns = second.map(count).transpose()?.unwrap_or(1);
        let len = if kind == FixedKind::Matrix {
            checked_dimensions(
                first,
                columns,
                MatrixLimits {
                    max_elements: limits.max_elements,
                    ..MatrixLimits::default()
                },
            )?
        } else {
            if first > limits.max_elements {
                return Err(format!(
                    "A fixed array may hold at most {} items.",
                    limits.max_elements
                )
                .into());
            }
            first
        };
        let item = list_element(fill)?;
        let text = item.as_text().map_or(0, str::len);
        let bytes = len
            .checked_mul(text)
            .filter(|n| *n <= limits.max_text_bytes)
            .ok_or_else(|| {
                format!(
                    "A fixed collection may hold at most {} text bytes.",
                    limits.max_text_bytes
                )
            })?;
        let cost = bytes
            .checked_add(len)
            .and_then(|v| v.checked_add(1))
            .ok_or_else(|| "Fixed collection work overflowed.".to_owned())?;
        budget.charge_steps(cost).map_err(|e| e.to_string())?;
        let mut slots = List::new_typed(
            if kind == FixedKind::Text {
                ElementKind::Text
            } else {
                ElementKind::Decimal
            },
            limits,
            budget,
        );
        // Drop rolls back any live storage claims on a partial constructor.
        // Cumulative work is intentionally never refunded.
        for _ in 0..len {
            slots.add(item.clone()).map_err(|e| e.to_string())?;
        }
        Ok(Self {
            kind,
            first,
            columns,
            slots,
        })
    }

    pub(super) fn offset(
        &self,
        position: &FixedPosition<'_>,
        values: &Values<'_>,
    ) -> Result<usize, Fault> {
        let row = one_based(position.0.number(values), self.first)?;
        let col = position
            .1
            .as_ref()
            .map(|v| one_based(v.number(values), self.columns))
            .transpose()?
            .unwrap_or(0);
        // checked_dimensions validated nonzero shape and the product at construction.
        Ok(row * self.columns + col)
    }
    pub(super) fn read(&self, offset: usize, budget: &RunBudget) -> Result<Value, Fault> {
        budget.charge_steps(1).map_err(|e| e.to_string())?;
        self.slots
            .get(offset)
            .map(|v| value_from_list_element(v.clone()))
            .map_err(|e| e.to_string().into())
    }
    pub(super) fn replace(
        &mut self,
        offset: usize,
        value: Value,
        budget: &RunBudget,
    ) -> Result<(), Fault> {
        let item = list_element(value)?;
        budget
            .charge_steps(1 + item.as_text().map_or(0, str::len))
            .map_err(|e| e.to_string())?;
        self.slots
            .replace_at(offset, item)
            .map(|_| ())
            .map_err(|e| e.to_string().into())
    }
}
