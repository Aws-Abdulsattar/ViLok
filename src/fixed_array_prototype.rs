//! Candidate for issue #101. Compiled only by its test harness, not by the engine.
use std::{cell::Cell, fmt};
use vilok::decimal::Decimal;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Kind {
    Number,
    Text,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Value<'a> {
    Number(Decimal),
    Text(&'a str),
}

impl Value<'_> {
    fn kind(self) -> Kind {
        match self {
            Self::Number(_) => Kind::Number,
            Self::Text(_) => Kind::Text,
        }
    }

    fn text_bytes(self) -> usize {
        match self {
            Self::Number(_) => 0,
            Self::Text(s) => s.len(),
        }
    }

    fn owned(self) -> Result<Slot, Error> {
        match self {
            Self::Number(n) => Ok(Slot::Number(n)),
            Self::Text(s) => {
                let mut copy = String::new();
                copy.try_reserve_exact(s.len()).map_err(|_| Error::Memory)?;
                copy.push_str(s);
                Ok(Slot::Text(copy))
            }
        }
    }
}

#[derive(Debug)]
enum Slot {
    Number(Decimal),
    Text(String),
}

impl Slot {
    fn value(&self) -> Value<'_> {
        match self {
            Self::Number(n) => Value::Number(*n),
            Self::Text(s) => Value::Text(s),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Error {
    Length,
    Index,
    Outside,
    WrongKind,
    LengthLimit,
    WorkLimit,
    Memory,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Length => "An array length must be a whole number of zero or more.",
            Self::Index => "An array position must be a whole number starting at 1.",
            Self::Outside => "This position is past the last item in the array.",
            Self::WrongKind => "Use a value of the array's declared element type.",
            Self::LengthLimit => "This array exceeds the host's maximum number of items.",
            Self::WorkLimit => "This run has reached the host's array work limit.",
            Self::Memory => "The host could not reserve memory for the array.",
        })
    }
}

impl std::error::Error for Error {}

/// One ledger for all arrays in a run; even a discarded array consumes work.
#[derive(Debug)]
pub struct Run {
    max_len: usize,
    work_left: Cell<usize>,
}

impl Run {
    pub fn new(max_len: usize, work: usize) -> Self {
        Self {
            max_len,
            work_left: Cell::new(work),
        }
    }

    fn charge(&self, units: usize) -> Result<(), Error> {
        let left = self
            .work_left
            .get()
            .checked_sub(units)
            .ok_or(Error::WorkLimit)?;
        self.work_left.set(left);
        Ok(())
    }
}

#[derive(Debug)]
pub struct FixedArray<'run> {
    run: &'run Run,
    kind: Kind,
    slots: Vec<Slot>,
}

impl<'run> FixedArray<'run> {
    pub fn filled(
        run: &'run Run,
        kind: Kind,
        length: Value<'_>,
        fill: Value<'_>,
    ) -> Result<Self, Error> {
        let Value::Number(n) = length else {
            return Err(Error::Length);
        };
        let n = n.to_i64().filter(|n| *n >= 0).ok_or(Error::Length)?;
        let len = usize::try_from(n).map_err(|_| Error::LengthLimit)?;
        if len > run.max_len {
            return Err(Error::LengthLimit);
        }
        if kind != fill.kind() {
            return Err(Error::WrongKind);
        }

        // Charge before any allocation or copy. A slot costs one unit plus its UTF-8 payload.
        let cost = len
            .checked_mul(fill.text_bytes())
            .and_then(|bytes| bytes.checked_add(len))
            .and_then(|units| units.checked_add(1))
            .ok_or(Error::WorkLimit)?;
        run.charge(cost)?;
        let mut slots = Vec::new();
        slots.try_reserve_exact(len).map_err(|_| Error::Memory)?;
        for _ in 0..len {
            slots.push(fill.owned()?);
        }
        Ok(Self { run, kind, slots })
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    fn offset(&self, position: Value<'_>) -> Result<usize, Error> {
        let Value::Number(n) = position else {
            return Err(Error::Index);
        };
        let n = n.to_i64().filter(|n| *n >= 1).ok_or(Error::Index)?;
        let offset = usize::try_from(n - 1).map_err(|_| Error::Outside)?;
        if offset >= self.len() {
            return Err(Error::Outside);
        }
        Ok(offset)
    }

    pub fn read(&self, position: Value<'_>) -> Result<Value<'_>, Error> {
        self.run.charge(1)?;
        let index = self.offset(position)?;
        Ok(self.slots[index].value())
    }

    pub fn replace(&mut self, position: Value<'_>, value: Value<'_>) -> Result<(), Error> {
        self.run.charge(1)?;
        let index = self.offset(position)?;
        if value.kind() != self.kind {
            return Err(Error::WrongKind);
        }
        self.run.charge(value.text_bytes())?;
        // Prepare the complete replacement before touching the old slot.
        let replacement = value.owned()?;
        self.slots[index] = replacement;
        Ok(())
    }
}
