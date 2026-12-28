#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use crate::choice_prototype::{ChoiceDef, ChoiceValue};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChooseError {
    pub message: String,
}

impl ChooseError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChooseBranch<'a> {
    pub case_name: &'a str,
    pub output: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChooseBlock<'a> {
    pub target_type: &'a ChoiceDef,
    pub branches: Vec<ChooseBranch<'a>>,
    pub otherwise: Option<&'a str>,
}

impl<'a> ChooseBlock<'a> {
    pub fn check(&self) -> Result<(), ChooseError> {
        let declared: BTreeSet<&str> = self.target_type.labels.iter().map(String::as_str).collect();

        let mut seen = BTreeSet::new();
        for br in &self.branches {
            if !declared.contains(br.case_name) {
                return Err(ChooseError::new(format!(
                    "unknown case '{}' for choice type '{}'",
                    br.case_name, self.target_type.name
                )));
            }
            if !seen.insert(br.case_name) {
                return Err(ChooseError::new(format!(
                    "duplicate case '{}' in choose block",
                    br.case_name
                )));
            }
        }

        let missing: Vec<&str> = declared.difference(&seen).copied().collect();

        if self.otherwise.is_some() {
            if missing.is_empty() {
                return Err(ChooseError::new(
                    "unreachable otherwise branch: all declared cases are already covered",
                ));
            }
        } else if !missing.is_empty() {
            return Err(ChooseError::new(format!(
                "missing cases in choose block: {}",
                missing.join(", ")
            )));
        }

        Ok(())
    }

    pub fn evaluate(&self, value: &ChoiceValue) -> Result<&'a str, ChooseError> {
        self.check()?;

        if value.choice_name != self.target_type.name {
            return Err(ChooseError::new(format!(
                "choice type mismatch: expected '{}', got '{}'",
                self.target_type.name, value.choice_name
            )));
        }

        if !self.target_type.labels.iter().any(|l| l == &value.label) {
            return Err(ChooseError::new(format!(
                "unknown runtime case '{}' for choice type '{}'",
                value.label, self.target_type.name
            )));
        }

        for br in &self.branches {
            if br.case_name == value.label {
                return Ok(br.output);
            }
        }

        if let Some(fallback) = self.otherwise {
            Ok(fallback)
        } else {
            Err(ChooseError::new(format!(
                "unmatched runtime case '{}' for choice type '{}'",
                value.label, self.target_type.name
            )))
        }
    }
}
