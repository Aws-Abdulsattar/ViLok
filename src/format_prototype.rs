#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Debug, Clone, PartialEq, Eq)]
pub struct ExactDecimal {
    pub unscaled: i128,
    pub scale: u32,
}

impl ExactDecimal {
    pub fn format_canonical(&self) -> String {
        if self.scale == 0 {
            return self.unscaled.to_string();
        }
        let negative = self.unscaled < 0;
        let abs = self.unscaled.unsigned_abs().to_string();
        let scale = self.scale as usize;
        let mut out = String::new();
        if negative {
            out.push('-');
        }
        if abs.len() <= scale {
            out.push_str("0.");
            for _ in 0..(scale - abs.len()) {
                out.push('0');
            }
            out.push_str(&abs);
        } else {
            let split = abs.len() - scale;
            out.push_str(&abs[..split]);
            out.push('.');
            out.push_str(&abs[split..]);
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatValue {
    Text(String),
    Decimal(ExactDecimal),
    Flag(bool),
    Collection,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError {
    pub message: String,
}

impl FormatError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Segment<'a> {
    Literal(&'a str),
    Brace(char),
    Placeholder(&'a str),
}

pub fn is_valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn parse_template(template: &str) -> Result<Vec<Segment<'_>>, FormatError> {
    let bytes = template.as_bytes();
    let mut i = 0usize;
    let mut lit_start = 0usize;
    let mut segments = Vec::new();

    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                if lit_start < i {
                    segments.push(Segment::Literal(&template[lit_start..i]));
                }
                if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                    segments.push(Segment::Brace('{'));
                    i += 2;
                    lit_start = i;
                } else {
                    let name_start = i + 1;
                    let mut j = name_start;
                    while j < bytes.len() && bytes[j] != b'}' {
                        if bytes[j] == b'{' {
                            return Err(FormatError::new(
                                "Malformed placeholder: unexpected '{' inside placeholder",
                            ));
                        }
                        j += 1;
                    }
                    if j >= bytes.len() {
                        return Err(FormatError::new(
                            "Malformed template: unmatched '{' without closing '}'",
                        ));
                    }
                    let name = &template[name_start..j];
                    if !is_valid_identifier(name) {
                        return Err(FormatError::new(format!(
                            "Invalid placeholder name '{{{name}}}': expected lowercase identifier [a-z][a-z0-9_]*"
                        )));
                    }
                    segments.push(Segment::Placeholder(name));
                    i = j + 1;
                    lit_start = i;
                }
            }
            b'}' => {
                if lit_start < i {
                    segments.push(Segment::Literal(&template[lit_start..i]));
                }
                if i + 1 < bytes.len() && bytes[i + 1] == b'}' {
                    segments.push(Segment::Brace('}'));
                    i += 2;
                    lit_start = i;
                } else {
                    return Err(FormatError::new(
                        "Malformed template: unmatched '}' without opening '{'",
                    ));
                }
            }
            _ => {
                i += 1;
            }
        }
    }

    if lit_start < bytes.len() {
        segments.push(Segment::Literal(&template[lit_start..]));
    }
    Ok(segments)
}

pub fn format_bounded(
    template: &str,
    bindings: &[(&str, FormatValue)],
    max_bytes: usize,
) -> Result<String, FormatError> {
    let segments = parse_template(template)?;

    let mut formatted_values: BTreeMap<&str, String> = BTreeMap::new();
    for (name, value) in bindings {
        if !is_valid_identifier(name) {
            return Err(FormatError::new(format!(
                "Invalid binding name '{name}': expected lowercase identifier [a-z][a-z0-9_]*"
            )));
        }
        if formatted_values.contains_key(name) {
            return Err(FormatError::new(format!("Duplicate binding name '{name}'")));
        }
        let rendered = match value {
            FormatValue::Text(s) => s.clone(),
            FormatValue::Decimal(d) => d.format_canonical(),
            FormatValue::Flag(b) => {
                if b {
                    "yes".to_string()
                } else {
                    "no".to_string()
                }
            }
            FormatValue::Collection => {
                return Err(FormatError::new(format!(
                    "Incompatible value for '{name}': collections cannot be formatted as scalar text"
                )));
            }
        };
        formatted_values.insert(name, rendered);
    }

    let mut used_names: BTreeSet<&str> = BTreeSet::new();
    let mut total_bytes: usize = 0;

    for seg in &segments {
        let seg_len = match seg {
            Segment::Literal(s) => s.len(),
            Segment::Brace(_) => 1,
            Segment::Placeholder(name) => {
                let val = formatted_values.get(name).ok_or_else(|| {
                    FormatError::new(format!("Missing binding for placeholder '{{{name}}}'"))
                })?;
                used_names.insert(name);
                val.len()
            }
        };
        total_bytes = total_bytes
            .checked_add(seg_len)
            .ok_or_else(|| FormatError::new("Output text budget overflow"))?;
        if total_bytes > max_bytes {
            return Err(FormatError::new(format!(
                "Formatted text exceeds output budget ({total_bytes} bytes > {max_bytes} bytes)"
            )));
        }
    }

    for name in formatted_values.keys() {
        if !used_names.contains(name) {
            return Err(FormatError::new(format!(
                "Unused extra binding '{name}' is not referenced in template"
            )));
        }
    }

    let mut output = String::with_capacity(total_bytes);
    for seg in segments {
        match seg {
            Segment::Literal(s) => output.push_str(s),
            Segment::Brace(c) => output.push(c),
            Segment::Placeholder(name) => output.push_str(&formatted_values[name]),
        }
    }
    Ok(output)
}
