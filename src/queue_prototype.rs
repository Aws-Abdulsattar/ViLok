//! Issue #130: bounded queue storage reused by the approved source engine.
use crate::decimal::Decimal;
use std::collections::VecDeque;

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

#[derive(Debug)]
pub struct Queue<T = ()> {
    mode: Mode,
    kind: Kind,
    capacity: usize,
    remaining_bytes: usize,
    entries: VecDeque<(Option<Decimal>, Value, T)>,
}

impl Queue<()> {
    /// Limits come from the host. No storage is reserved for unused slots.
    pub fn new(mode: Mode, kind: Kind, capacity: usize, text_bytes: usize) -> Self {
        Self::with_token(mode, kind, capacity, text_bytes)
    }

    pub fn enqueue(&mut self, value: Value, priority: Option<Decimal>) -> Result<(), Error> {
        self.enqueue_owned(value, priority, ())
    }

    pub fn dequeue(&mut self) -> Result<Value, Error> {
        self.dequeue_owned().map(|(value, ())| value)
    }
}

impl<T> Queue<T> {
    pub fn with_token(mode: Mode, kind: Kind, capacity: usize, text_bytes: usize) -> Self {
        Self {
            mode,
            kind,
            capacity,
            remaining_bytes: text_bytes,
            entries: VecDeque::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn front(&self) -> Option<&Value> {
        self.entries.front().map(|(_, value, _)| value)
    }

    pub fn preflight(
        &self,
        kind: Kind,
        bytes: usize,
        priority: Option<Decimal>,
    ) -> Result<usize, Error> {
        if priority.is_some() != (self.mode == Mode::Priority) {
            return Err(Error::WrongMode);
        }
        if kind != self.kind {
            return Err(Error::WrongKind);
        }
        if self.entries.len() >= self.capacity {
            return Err(Error::Full);
        }
        let remaining = self
            .remaining_bytes
            .checked_sub(bytes)
            .ok_or(Error::TextLimit)?;
        Ok(remaining)
    }

    pub fn enqueue_owned(
        &mut self,
        value: Value,
        priority: Option<Decimal>,
        token: T,
    ) -> Result<(), Error> {
        let remaining = self.preflight(value.kind(), value.bytes(), priority)?;
        // Skip all equal priorities so the oldest tie stays first.
        let index = match priority {
            None => self.entries.len(),
            Some(_) => self.entries.partition_point(|(p, _, _)| *p >= priority),
        };
        self.entries.try_reserve(1).map_err(|_| Error::Memory)?;
        self.entries.insert(index, (priority, value, token));
        self.remaining_bytes = remaining;
        Ok(())
    }

    pub fn dequeue_owned(&mut self) -> Result<(Value, T), Error> {
        let (_, value, token) = self.entries.pop_front().ok_or(Error::Empty)?;
        self.remaining_bytes += value.bytes();
        Ok((value, token))
    }
}
