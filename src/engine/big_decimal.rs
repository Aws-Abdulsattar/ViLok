//! Per-execution accounting shared by expressions, blocks and task frames.
use super::{Fault, RunBudget};
use crate::big_decimal_prototype::Error;
use std::cell::Cell;

pub(super) struct EvalBudget {
    pub(super) lists: RunBudget,
    big_remaining: Cell<usize>,
}

impl EvalBudget {
    pub(super) fn new(work: usize) -> Self {
        Self {
            lists: RunBudget::new(),
            big_remaining: Cell::new(work),
        }
    }
    pub(super) fn spend(&self, cost: Option<usize>) -> Result<(), Fault> {
        let remaining = cost
            .and_then(|n| self.big_remaining.get().checked_sub(n))
            .ok_or_else(|| Fault::from("The run exceeded its big decimal work limit."))?;
        self.big_remaining.set(remaining);
        Ok(())
    }
}

pub(super) fn big_fault(error: Error) -> Fault {
    match error {
        Error::InvalidNumber | Error::DivisionByZero => Fault::skippable(error.to_string()),
        Error::DigitLimit | Error::PrecisionLimit | Error::WorkLimit => {
            Fault::from(error.to_string())
        }
    }
}
