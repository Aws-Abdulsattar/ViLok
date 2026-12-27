//! Experimental check-time binder for scalar task inputs. Not wired to the interpreter.
#![forbid(unsafe_code)]

use vilok::decimal::Decimal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
    Boolean,
}

/// Text borrows the declaration's immutable source, never the caller's locals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Literal<'a> {
    Text(&'a str),
    Number(Decimal),
    Boolean(bool),
}

/// A parameter name already validated by the task-header checker; the optional
/// default is a single raw token, not an expression or a reference.
pub struct Parameter<'a> {
    pub name: &'a str,
    pub kind: Kind,
    pub default: Option<&'a str>,
}

/// Kind is furnished by the existing expression checker in caller scope.
pub struct Argument<'a> {
    pub label: Option<&'a str>,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot<'a> {
    Supplied(usize),
    Default(Literal<'a>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Limit,
    Allocation,
    DuplicateParameter(usize),
    RequiredAfterDefault(usize),
    InvalidDefault(usize),
    MixedArguments(usize),
    UnknownName(usize),
    RepeatedArgument(usize),
    TooManyArguments,
    Missing(usize),
    WrongKind(usize),
}

/// May be lowered by the host. Scripts cannot raise the host budget.
/// Each check also inherits the current source task ceiling of 32 parameters.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub inputs: usize,
    pub name_bytes: usize,
    pub literal_bytes: usize,
}

#[derive(Debug)]
pub struct Signature<'a> {
    params: Vec<(&'a str, Kind, Option<Literal<'a>>)>,
    limits: Limits,
}

fn scalar(s: &str, kind: Kind) -> Option<Literal<'_>> {
    match kind {
        Kind::Text => {
            let text = s.strip_prefix('"')?.strip_suffix('"')?;
            (!text.chars().any(|c| c == '"' || c.is_control())).then_some(Literal::Text(text))
        }
        Kind::Boolean => match s {
            "yes" => Some(Literal::Boolean(true)),
            "no" => Some(Literal::Boolean(false)),
            _ => None,
        },
        Kind::Number => Decimal::parse(s).ok().map(Literal::Number),
    }
}

impl<'a> Signature<'a> {
    /// Validate the entire declaration, including defaults that this call might override.
    pub fn check(raw: &[Parameter<'a>], limits: Limits) -> Result<Self, Error> {
        if raw.len() > limits.inputs.min(32) {
            return Err(Error::Limit);
        }
        let mut params = Vec::new();
        params
            .try_reserve_exact(raw.len())
            .map_err(|_| Error::Allocation)?;
        let mut optional = false;
        for (i, p) in raw.iter().enumerate() {
            if p.name.len() > limits.name_bytes.min(64) {
                return Err(Error::Limit);
            }
            if params.iter().any(|(name, _, _)| *name == p.name) {
                return Err(Error::DuplicateParameter(i));
            }
            let default = if let Some(s) = p.default {
                if s.len() > limits.literal_bytes {
                    return Err(Error::Limit);
                }
                optional = true;
                Some(scalar(s, p.kind).ok_or(Error::InvalidDefault(i))?)
            } else {
                if optional {
                    return Err(Error::RequiredAfterDefault(i));
                }
                None
            };
            params.push((p.name, p.kind, default));
        }
        Ok(Self { params, limits })
    }

    /// Return a new parameter-order plan. Supplied indices refer to results
    /// evaluated *once, in source order*, not instructions to re-evaluate them.
    pub fn bind(&self, args: &[Argument<'_>]) -> Result<Vec<Slot<'a>>, Error> {
        if args.len() > self.limits.inputs.min(32) {
            return Err(Error::Limit);
        }
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(self.params.len())
            .map_err(|_| Error::Allocation)?;
        slots.resize(self.params.len(), None);
        let named = args.first().is_some_and(|a| a.label.is_some());
        for (i, a) in args.iter().enumerate() {
            if named != a.label.is_some() {
                return Err(Error::MixedArguments(i));
            }
            let index = if let Some(label) = a.label {
                if label.len() > self.limits.name_bytes.min(64) {
                    return Err(Error::Limit);
                }
                self.params
                    .iter()
                    .position(|p| p.0 == label)
                    .ok_or(Error::UnknownName(i))?
            } else {
                if i >= slots.len() {
                    return Err(Error::TooManyArguments);
                }
                i
            };
            if slots[index].is_some() {
                return Err(Error::RepeatedArgument(i));
            }
            if self.params[index].1 != a.kind {
                return Err(Error::WrongKind(i));
            }
            slots[index] = Some(Slot::Supplied(i));
        }
        let mut result = Vec::new();
        result
            .try_reserve_exact(slots.len())
            .map_err(|_| Error::Allocation)?;
        for (i, slot) in slots.into_iter().enumerate() {
            result.push(
                slot.or_else(|| self.params[i].2.map(Slot::Default))
                    .ok_or(Error::Missing(i))?,
            );
        }
        Ok(result)
    }
}
