//! Isolated, safe-Rust choice types prototype.
//! Zero external dependencies, zero unsafe, no I/O, no new public syntax.

pub const MAX_CHOICES: usize = 32;
pub const MAX_CHOICE_LABELS: usize = 16;
pub const MAX_LABEL_LEN: usize = 32;

const RESERVED_WORDS: &[&str] = &[
    "choice",
    "is",
    "set",
    "as",
    "to",
    "if",
    "end",
    "show",
    "try",
    "otherwise",
    "repeat",
    "true",
    "false",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceDef {
    pub name: String,
    pub labels: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceValue {
    pub choice_name: String,
    pub label: String,
}

impl ChoiceValue {
    pub fn display(&self) -> &str {
        &self.label
    }
}

#[derive(Debug, Clone, Default)]
pub struct ChoiceRegistry {
    pub defs: Vec<ChoiceDef>,
    pub variables: Vec<String>,
}

impl ChoiceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_variable(&mut self, var: &str) {
        if !self.variables.iter().any(|v| v == var) {
            self.variables.push(var.to_string());
        }
    }

    pub fn define(&mut self, name: &str, labels: Vec<&str>) -> Result<(), String> {
        if self.defs.len() >= MAX_CHOICES {
            return Err(format!(
                "exceeded max choice declarations ({})",
                MAX_CHOICES
            ));
        }
        if name.trim().is_empty() || name.len() > MAX_LABEL_LEN {
            return Err("invalid choice name length".to_string());
        }
        if RESERVED_WORDS.contains(&name) {
            return Err(format!("choice name collides with reserved word: {}", name));
        }
        if self.variables.iter().any(|v| v == name) {
            return Err(format!("choice name collides with variable: {}", name));
        }
        if self.defs.iter().any(|d| d.name == name) {
            return Err(format!("duplicate choice declaration: {}", name));
        }
        if labels.is_empty() || labels.len() > MAX_CHOICE_LABELS {
            return Err(format!(
                "choice must declare between 1 and {} labels",
                MAX_CHOICE_LABELS
            ));
        }
        let mut seen = Vec::with_capacity(labels.len());
        for lbl in labels {
            if lbl.trim().is_empty() || lbl.len() > MAX_LABEL_LEN {
                return Err(format!("invalid label name: {}", lbl));
            }
            if RESERVED_WORDS.contains(&lbl) {
                return Err(format!("label collides with reserved word: {}", lbl));
            }
            if seen.iter().any(|s: &String| s == lbl) {
                return Err(format!("duplicate label in choice {}: {}", name, lbl));
            }
            seen.push(lbl.to_string());
        }
        self.defs.push(ChoiceDef {
            name: name.to_string(),
            labels: seen,
        });
        Ok(())
    }

    pub fn resolve(&self, expected_choice: &str, literal: &str) -> Result<ChoiceValue, String> {
        let def = self
            .defs
            .iter()
            .find(|d| d.name == expected_choice)
            .ok_or_else(|| format!("unknown choice type: {}", expected_choice))?;
        let label = if let Some((qual, lbl)) = literal.split_once('.') {
            if qual != expected_choice {
                return Err(format!(
                    "choice type mismatch: expected {}, got {}",
                    expected_choice, qual
                ));
            }
            lbl
        } else {
            literal
        };
        if !def.labels.iter().any(|l| l == label) {
            return Err(format!(
                "unknown label {} for choice {}",
                label, expected_choice
            ));
        }
        Ok(ChoiceValue {
            choice_name: expected_choice.to_string(),
            label: label.to_string(),
        })
    }

    pub fn assign(&self, target: &mut ChoiceValue, literal: &str) -> Result<(), String> {
        let next = self.resolve(&target.choice_name, literal)?;
        *target = next;
        Ok(())
    }

    pub fn compare_eq(&self, left: &ChoiceValue, right: &ChoiceValue) -> Result<bool, String> {
        if left.choice_name != right.choice_name {
            return Err(format!(
                "cannot compare {} with {}",
                left.choice_name, right.choice_name
            ));
        }
        Ok(left.label == right.label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_registry() -> ChoiceRegistry {
        let mut reg = ChoiceRegistry::new();
        reg.define("payment_status", vec!["unpaid", "paid", "overdue"])
            .unwrap();
        reg.define("ticket_status", vec!["open", "paid", "closed"])
            .unwrap();
        reg
    }

    #[test]
    fn payment_status_example_and_display() {
        let reg = sample_registry();
        let mut status = reg.resolve("payment_status", "unpaid").unwrap();
        assert_eq!(status.display(), "unpaid");
        let target = reg
            .resolve("payment_status", "payment_status.unpaid")
            .unwrap();
        assert!(reg.compare_eq(&status, &target).unwrap());
        reg.assign(&mut status, "paid").unwrap();
        assert_eq!(status.display(), "paid");
    }

    #[test]
    fn rejects_duplicates_collisions_and_bounds() {
        let mut reg = ChoiceRegistry::new();
        reg.register_variable("existing");
        assert!(reg.define("existing", vec!["a"]).is_err());
        assert!(reg.define("set", vec!["a"]).is_err());
        assert!(reg.define("bad_empty", vec![]).is_err());
        assert!(reg.define("bad_dup", vec!["a", "a"]).is_err());
        assert!(reg.define("bad_lbl", vec!["if"]).is_err());
    }

    #[test]
    fn rejects_mismatched_types_and_preserves_state_on_error() {
        let reg = sample_registry();
        let mut status = reg.resolve("payment_status", "unpaid").unwrap();
        let ticket = reg.resolve("ticket_status", "paid").unwrap();
        assert!(reg.compare_eq(&status, &ticket).is_err());
        assert!(reg.assign(&mut status, "ticket_status.paid").is_err());
        assert!(reg.assign(&mut status, "unpaidd").is_err());
        assert_eq!(status.display(), "unpaid");
    }
}
