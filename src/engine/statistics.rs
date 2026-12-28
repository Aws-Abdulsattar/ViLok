//! Read-only statistics on the interpreter's real Decimal and list types.
use super::{
    Decimal, Fault, IterationError, List, ListElement, Term, Value, Values, decimal_error,
    numeric_element,
};

pub(super) enum Statistic<'a> {
    Median,
    Spread,
    Percentile(Term<'a>),
}

fn scan(list: &List<ListElement>, mut visit: impl FnMut(Decimal)) -> Result<(), Fault> {
    list.try_for_each(|item| {
        let number =
            numeric_element(item).ok_or_else(|| Fault::from("Expected a numeric list."))?;
        visit(number);
        Ok(())
    })
    .map_err(|error| match error {
        IterationError::Budget(error) => Fault::from(error.to_string()),
        IterationError::Visit(error) => error,
    })
}

// Find the one-based rank without allocating or mutating a second list.
// Bounds are actual items; each pass halves the fixed-point interval or finishes.
// At most 125 passes for current Decimal bounds; every visit charges the run.
fn at_rank(
    list: &List<ListElement>,
    mut low: Decimal,
    mut high: Decimal,
    rank: usize,
) -> Result<Decimal, Fault> {
    if rank == 1 {
        return Ok(low);
    }
    if rank == list.len() {
        return Ok(high);
    }
    while low != high {
        let pivot = low.rank_key() + (high.rank_key() - low.rank_key()) / 2;
        let (mut below, mut above) = (low, high);
        let mut count = 0;
        scan(list, |value| {
            if value.rank_key() <= pivot {
                count += 1;
                below = below.max(value);
            } else {
                above = above.min(value);
            }
        })?;
        if count >= rank {
            high = below;
        } else {
            low = above;
        }
    }
    Ok(low)
}

pub(super) fn evaluate(
    values: &Values,
    name: &str,
    operation: &Statistic<'_>,
) -> Result<Value, Fault> {
    let Some(Value::List(list)) = values.get(name) else {
        unreachable!("checked numeric list")
    };
    let list = list.borrow();
    let n = list.len();
    let rank = if let Statistic::Percentile(term) = operation {
        let p = term
            .number(values)
            .to_i64()
            .filter(|p| (0..=100).contains(p))
            .ok_or_else(|| {
                Fault::skippable("The percentile must be a whole number from 0 through 100.")
            })?;
        // Split n before multiplication to work for all host usize widths.
        let p = p as usize;
        Some(((n / 100) * p + ((n % 100) * p).div_ceil(100)).max(1))
    } else {
        None
    };
    if n == 0 {
        return Err(Fault::skippable(
            "This statistic needs at least one number; the list is empty.",
        ));
    }
    let mut bounds: Option<(Decimal, Decimal)> = None;
    scan(&list, |x| {
        bounds = Some(bounds.map_or((x, x), |(lo, hi)| (lo.min(x), hi.max(x))))
    })?;
    let (lo, hi) = bounds.expect("visited a nonempty list");
    let value = match operation {
        Statistic::Spread => hi
            .checked_sub(lo)
            .map_err(|e| Fault::skippable(decimal_error(e)))?,
        Statistic::Percentile(_) => at_rank(&list, lo, hi, rank.expect("validated percentile"))?,
        Statistic::Median => {
            let middle = n.div_ceil(2);
            let left = at_rank(&list, lo, hi, middle)?;
            if n.is_multiple_of(2) {
                let right = at_rank(&list, lo, hi, middle + 1)?;
                left.checked_midpoint(right)
                    .map_err(|e| Fault::skippable(decimal_error(e)))?
            } else {
                left
            }
        }
    };
    Ok(Value::Number(value))
}
