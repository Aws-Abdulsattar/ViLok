//! Issue #130. Only the integration test imports this module.
use std::collections::VecDeque;
use vilok::decimal::Decimal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
    Boolean,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Number(Decimal),
    Boolean(bool),
}

impl Value {
    fn kind(&self) -> Kind {
        match self {
            Self::Text(_) => Kind::Text,
            Self::Number(_) => Kind::Number,
            Self::Boolean(_) => Kind::Boolean,
        }
    }

    fn bytes(&self) -> usize {
        match self {
            Self::Text(s) => s.len(),
            _ => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Fifo,
    Priority,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    WrongMode,
    WrongKind,
    Full,
    TextLimit,
    Memory,
    Empty,
}

pub struct Queue {
    mode: Mode,
    kind: Kind,
    capacity: usize,
    remaining_bytes: usize,
    entries: VecDeque<(Option<Decimal>, Value)>,
}

impl Queue {
    /// Limits come from the host. No storage is reserved for unused slots.
    pub fn new(mode: Mode, kind: Kind, capacity: usize, text_bytes: usize) -> Self {
        Self {
            mode,
            kind,
            capacity,
            remaining_bytes: text_bytes,
            entries: VecDeque::new(),
        }
    }

    pub fn enqueue(&mut self, value: Value, priority: Option<Decimal>) -> Result<(), Error> {
        if priority.is_some() != (self.mode == Mode::Priority) {
            return Err(Error::WrongMode);
        }
        if value.kind() != self.kind {
            return Err(Error::WrongKind);
        }
        if self.entries.len() >= self.capacity {
            return Err(Error::Full);
        }
        let remaining = self
            .remaining_bytes
            .checked_sub(value.bytes())
            .ok_or(Error::TextLimit)?;
        // Skip all equal priorities so the oldest tie stays first.
        let index = match priority {
            None => self.entries.len(),
            Some(_) => self.entries.partition_point(|(p, _)| *p >= priority),
        };
        self.entries.try_reserve(1).map_err(|_| Error::Memory)?;
        self.entries.insert(index, (priority, value));
        self.remaining_bytes = remaining;
        Ok(())
    }

    pub fn dequeue(&mut self) -> Result<Value, Error> {
        let (_, value) = self.entries.pop_front().ok_or(Error::Empty)?;
        self.remaining_bytes += value.bytes();
        Ok(value)
    }
}
