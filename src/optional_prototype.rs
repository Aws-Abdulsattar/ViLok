//! Isolated, bounded Rust prototype for ViLok optional values.
//! No public grammar is exposed until maintainer approval.

pub const MAX_OPTIONAL_DEPTH: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Number,
    Text,
    Flag,
    Optional(Box<Kind>),
}

impl Kind {
    pub fn depth(&self) -> usize {
        match self {
            Kind::Optional(inner) => 1 + inner.depth(),
            _ => 0,
        }
    }

    pub fn display_name(&self) -> String {
        match self {
            Kind::Number => "number".to_string(),
            Kind::Text => "text".to_string(),
            Kind::Flag => "flag".to_string(),
            Kind::Optional(inner) => format!("optional {}", inner.display_name()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptValue {
    Number(i64),
    Text(String),
    Flag(bool),
    Present(Box<OptValue>),
    Missing(Kind),
}

impl OptValue {
    pub fn kind(&self) -> Kind {
        match self {
            OptValue::Number(_) => Kind::Number,
            OptValue::Text(_) => Kind::Text,
            OptValue::Flag(_) => Kind::Flag,
            OptValue::Present(inner) => Kind::Optional(Box::new(inner.kind())),
            OptValue::Missing(inner_kind) => Kind::Optional(Box::new(inner_kind.clone())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
}
impl Diagnostic {
    fn new(m: impl Into<String>) -> Self {
        Self { message: m.into() }
    }
}

pub fn present(inner: OptValue) -> Result<OptValue, Diagnostic> {
    let kind = Kind::Optional(Box::new(inner.kind()));
    if kind.depth() > MAX_OPTIONAL_DEPTH {
        return Err(Diagnostic::new(format!(
            "Optional nesting limit exceeded: maximum depth is {}, got {}.",
            MAX_OPTIONAL_DEPTH,
            kind.depth()
        )));
    }
    Ok(OptValue::Present(Box::new(inner)))
}

pub fn missing(inner_kind: Kind) -> Result<OptValue, Diagnostic> {
    let kind = Kind::Optional(Box::new(inner_kind));
    if kind.depth() > MAX_OPTIONAL_DEPTH {
        return Err(Diagnostic::new(format!(
            "Optional nesting limit exceeded: maximum depth is {}, got {}.",
            MAX_OPTIONAL_DEPTH,
            kind.depth()
        )));
    }
    Ok(OptValue::Missing(match kind {
        Kind::Optional(k) => *k,
        _ => unreachable!(),
    }))
}

pub fn unwrap_or(opt: &OptValue, fallback: OptValue) -> Result<OptValue, Diagnostic> {
    let expected = match opt {
        OptValue::Present(inner) => inner.kind(),
        OptValue::Missing(k) => k.clone(),
        other => {
            return Err(Diagnostic::new(format!(
                "Expected an optional value, got {}.",
                other.kind().display_name()
            )));
        }
    };
    if fallback.kind() != expected {
        return Err(Diagnostic::new(format!(
            "Fallback type mismatch: expected {}, got {}.",
            expected.display_name(),
            fallback.kind().display_name()
        )));
    }
    match opt {
        OptValue::Present(inner) => Ok((**inner).clone()),
        OptValue::Missing(_) => Ok(fallback),
        _ => unreachable!(),
    }
}

pub fn task_lookup_score(score: Option<i64>) -> Result<OptValue, Diagnostic> {
    match score {
        Some(n) => present(OptValue::Number(n)),
        None => missing(Kind::Number),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absence_distinct_from_zero_and_empty_text() {
        assert_ne!(
            missing(Kind::Number).unwrap(),
            present(OptValue::Number(0)).unwrap()
        );
        assert_ne!(
            missing(Kind::Text).unwrap(),
            present(OptValue::Text(String::new())).unwrap()
        );
    }
    #[test]
    fn typed_defaults_no_coercion() {
        assert_eq!(
            unwrap_or(
                &missing(Kind::Text).unwrap(),
                OptValue::Text("friend".into())
            )
            .unwrap(),
            OptValue::Text("friend".into())
        );
        assert_eq!(
            unwrap_or(
                &present(OptValue::Text("Asha".into())).unwrap(),
                OptValue::Text("friend".into())
            )
            .unwrap(),
            OptValue::Text("Asha".into())
        );
    }
    #[test]
    fn flag_values_keep_their_kind() {
        let present_flag = present(OptValue::Flag(false)).unwrap();
        assert_eq!(
            unwrap_or(&present_flag, OptValue::Flag(true)).unwrap(),
            OptValue::Flag(false)
        );
    }

    #[test]
    fn wrong_kind_rejected() {
        assert!(
            unwrap_or(
                &missing(Kind::Number).unwrap(),
                OptValue::Text("zero".into())
            )
            .unwrap_err()
            .message
            .contains("expected number, got text")
        );
        assert!(
            unwrap_or(&OptValue::Number(42), OptValue::Number(0))
                .unwrap_err()
                .message
                .contains("Expected an optional value, got number")
        );
    }
    #[test]
    fn nesting_limit_enforced() {
        let mut v = OptValue::Number(1);
        for _ in 0..MAX_OPTIONAL_DEPTH {
            v = present(v).unwrap();
        }
        assert!(
            present(v)
                .unwrap_err()
                .message
                .contains("nesting limit exceeded")
        );
    }
    #[test]
    fn task_result_keeps_absence_distinct() {
        assert_ne!(
            task_lookup_score(None).unwrap(),
            task_lookup_score(Some(0)).unwrap()
        );
        assert_eq!(
            unwrap_or(&task_lookup_score(None).unwrap(), OptValue::Number(-1)).unwrap(),
            OptValue::Number(-1)
        );
        assert_eq!(
            unwrap_or(&task_lookup_score(Some(0)).unwrap(), OptValue::Number(-1)).unwrap(),
            OptValue::Number(0)
        );
    }
}
