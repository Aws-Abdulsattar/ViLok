//! Bounded semantics for #122. The source adapter reuses the field-limit validation.
//! Inputs model already evaluated scalars and resolved call-frame slots, not source code.
use crate::decimal::Decimal;
use std::fmt;

// Absolute prototype ceilings. Hosts may lower either; a program cannot raise them.
pub const MAX_FIELDS: usize = 8;
pub const MAX_TEXT_BYTES: usize = 1024;

pub struct Limits {
    pub fields: usize,
    pub text_bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Number,
    Text,
    Boolean,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scalar<'a> {
    Number(Decimal),
    Text(&'a str),
    Boolean(bool),
}

impl Scalar<'_> {
    fn kind(self) -> Kind {
        match self {
            Self::Number(_) => Kind::Number,
            Self::Text(_) => Kind::Text,
            Self::Boolean(_) => Kind::Boolean,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    TooFewFields,
    FieldLimit,
    TextLimit,
    InvalidPosition,
    WrongArity,
    WrongKind { position: usize },
    WrongReturnShape,
    UnknownTarget { position: usize },
    ReadOnlyTarget { position: usize },
    DuplicateTarget { position: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub struct Tuple<'a>(Box<[Scalar<'a>]>);

impl<'a> Tuple<'a> {
    pub fn new(fields: &[Scalar<'a>], limits: &Limits) -> Result<Self, Error> {
        Self::validate(fields, limits)?;
        Ok(Self(fields.into()))
    }

    pub fn validate(fields: &[Scalar<'_>], limits: &Limits) -> Result<(), Error> {
        if fields.len() < 2 {
            return Err(Error::TooFewFields);
        }
        if fields.len() > limits.fields.min(MAX_FIELDS) {
            return Err(Error::FieldLimit);
        }
        let mut remaining = limits.text_bytes.min(MAX_TEXT_BYTES);
        for field in fields {
            if let Scalar::Text(text) = field {
                remaining = remaining.checked_sub(text.len()).ok_or(Error::TextLimit)?;
            }
        }
        // Only bounded field descriptors are copied. Text borrows immutable UTF-8.
        Ok(())
    }

    pub fn at(&self, position: Decimal) -> Result<Scalar<'a>, Error> {
        position
            .to_i64()
            .and_then(|n| usize::try_from(n).ok())
            .and_then(|n| n.checked_sub(1))
            .and_then(|i| self.0.get(i).copied())
            .ok_or(Error::InvalidPosition)
    }

    // Compiler/checker resolves a name to an index before calling this function.
    // None is unresolved; targets must already exist. Indices are internal, zero-based.
    pub fn unpack(&self, targets: &[Option<usize>], frame: &mut [Slot<'a>]) -> Result<(), Error> {
        if targets.len() != self.0.len() {
            return Err(Error::WrongArity);
        }
        let mut verified = [0; MAX_FIELDS];
        for (i, (target, field)) in targets.iter().zip(self.0.iter()).enumerate() {
            let position = i + 1;
            let index = target.ok_or(Error::UnknownTarget { position })?;
            let slot = frame.get(index).ok_or(Error::UnknownTarget { position })?;
            if !slot.mutable {
                return Err(Error::ReadOnlyTarget { position });
            }
            if verified[..i].contains(&index) {
                return Err(Error::DuplicateTarget { position });
            }
            if slot.value.kind() != field.kind() {
                return Err(Error::WrongKind { position });
            }
            verified[i] = index;
        }
        // All indices and types were checked against this same slice. No allocations,
        // callbacks or fallible conversions in the commit pass.
        for (index, field) in verified.iter().zip(self.0.iter()) {
            frame[*index].value = *field;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot<'a> {
    pub value: Scalar<'a>,
    pub mutable: bool,
}

impl fmt::Display for Tuple<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("(")?;
        for (i, field) in self.0.iter().enumerate() {
            if i != 0 {
                out.write_str(", ")?;
            }
            match field {
                Scalar::Number(number) => write!(out, "{number}")?,
                Scalar::Boolean(value) => write!(out, "{value}")?,
                Scalar::Text(text) => write!(out, "{text:?}")?,
            }
        }
        out.write_str(")")
    }
}

// A caller's existing single-result path stays distinct, not a tuple of arity one.
pub enum ResultKind<'k> {
    One(Kind),
    Tuple(&'k [Kind]),
}

pub enum Returned<'a, 'v> {
    One(Scalar<'a>),
    Tuple(&'v Tuple<'a>),
}

impl ResultKind<'_> {
    pub fn check(&self, returned: Returned<'_, '_>) -> Result<(), Error> {
        match (self, returned) {
            (Self::One(kind), Returned::One(value)) if *kind == value.kind() => Ok(()),
            (Self::One(_), Returned::One(_)) => Err(Error::WrongKind { position: 1 }),
            (Self::Tuple(kinds), Returned::Tuple(tuple)) => {
                if kinds.len() != tuple.0.len() {
                    return Err(Error::WrongArity);
                }
                for (i, (kind, value)) in kinds.iter().zip(tuple.0.iter()).enumerate() {
                    if *kind != value.kind() {
                        return Err(Error::WrongKind { position: i + 1 });
                    }
                }
                Ok(())
            }
            _ => Err(Error::WrongReturnShape),
        }
    }
}
