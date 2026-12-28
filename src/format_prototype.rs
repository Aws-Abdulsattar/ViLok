#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

pub const MAX_TEMPLATE_BYTES: usize = 4096;
pub const MAX_SEGMENTS: usize = 256;
pub const MAX_BINDINGS: usize = 64;
pub const MAX_DECIMAL_SCALE: u32 = 18;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Prototype-only decimal representation (not ViLok's existing Decimal).
pub struct ExactDecimal {
    pub unscaled: i128,
    pub scale: u32,
}

impl ExactDecimal {
    pub fn new(unscaled: i128, scale: u32) -> Result<Self, FormatError> {
        if scale > MAX_DECIMAL_SCALE {
            return Err(FormatError::new(format!(
                "Decimal scale {scale} exceeds maximum supported scale {MAX_DECIMAL_SCALE}"
            )));
        }
        Ok(Self { unscaled, scale })
    }

    pub fn formatted_len(&self) -> Result<usize, FormatError> {
        if self.scale > MAX_DECIMAL_SCALE {
            return Err(FormatError::new(format!(
                "Decimal scale {} exceeds maximum supported scale {MAX_DECIMAL_SCALE}",
                self.scale
            )));
        }
        let sign_len = usize::from(self.unscaled < 0);
        let digits = self.unscaled.unsigned_abs().to_string().len();
        let scale = self.scale as usize;
        let body_len = if scale == 0 {
            digits
        } else if digits <= scale {
            scale
                .checked_add(2)
                .ok_or_else(|| FormatError::new("Output text budget overflow"))?
        } else {
            digits
                .checked_add(1)
                .ok_or_else(|| FormatError::new("Output text budget overflow"))?
        };
        sign_len
            .checked_add(body_len)
            .ok_or_else(|| FormatError::new("Output text budget overflow"))
    }

    pub fn write_canonical(&self, out: &mut String) -> Result<(), FormatError> {
        if self.scale > MAX_DECIMAL_SCALE {
            return Err(FormatError::new(format!(
                "Decimal scale {} exceeds maximum supported scale {MAX_DECIMAL_SCALE}",
                self.scale
            )));
        }
        if self.scale == 0 {
            out.push_str(&self.unscaled.to_string());
            return Ok(());
        }
        if self.unscaled < 0 {
            out.push('-');
        }
        let abs = self.unscaled.unsigned_abs().to_string();
        let scale = self.scale as usize;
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
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatValue {
    Text(String),
    Decimal(ExactDecimal),
    Flag(bool),
    Collection,
}

impl FormatValue {
    fn rendered_len(&self, name: &str) -> Result<usize, FormatError> {
        match self {
            FormatValue::Text(s) => Ok(s.len()),
            FormatValue::Decimal(d) => d.formatted_len(),
            FormatValue::Flag(b) => Ok(if *b { 3 } else { 2 }),
            FormatValue::Collection => Err(FormatError::new(format!(
                "Incompatible value for '{name}': collections cannot be formatted as scalar text"
            ))),
        }
    }

    fn write_into(&self, name: &str, out: &mut String) -> Result<(), FormatError> {
        match self {
            FormatValue::Text(s) => {
                out.push_str(s);
                Ok(())
            }
            FormatValue::Decimal(d) => d.write_canonical(out),
            FormatValue::Flag(b) => {
                out.push_str(if *b { "yes" } else { "no" });
                Ok(())
            }
            FormatValue::Collection => Err(FormatError::new(format!(
                "Incompatible value for '{name}': collections cannot be formatted as scalar text"
            ))),
        }
    }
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

fn push_segment<'a>(segments: &mut Vec<Segment<'a>>, seg: Segment<'a>) -> Result<(), FormatError> {
    if segments.len() >= MAX_SEGMENTS {
        return Err(FormatError::new(format!(
            "Template exceeds maximum segment limit ({MAX_SEGMENTS})"
        )));
    }
    segments.push(seg);
    Ok(())
}

fn parse_template(template: &str) -> Result<Vec<Segment<'_>>, FormatError> {
    if template.len() > MAX_TEMPLATE_BYTES {
        return Err(FormatError::new(format!(
            "Template exceeds maximum byte limit ({MAX_TEMPLATE_BYTES} bytes)"
        )));
    }
    let bytes = template.as_bytes();
    let mut i = 0usize;
    let mut lit_start = 0usize;
    let mut segments = Vec::new();

    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                if lit_start < i {
                    push_segment(&mut segments, Segment::Literal(&template[lit_start..i]))?;
                }
                if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                    push_segment(&mut segments, Segment::Brace('{'))?;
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
                    push_segment(&mut segments, Segment::Placeholder(name))?;
                    i = j + 1;
                    lit_start = i;
                }
            }
            b'}' => {
                if lit_start < i {
                    push_segment(&mut segments, Segment::Literal(&template[lit_start..i]))?;
                }
                if i + 1 < bytes.len() && bytes[i + 1] == b'}' {
                    push_segment(&mut segments, Segment::Brace('}'))?;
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
        push_segment(&mut segments, Segment::Literal(&template[lit_start..]))?;
    }
    Ok(segments)
}

pub fn format_bounded(
    template: &str,
    bindings: &[(&str, FormatValue)],
    max_bytes: usize,
) -> Result<String, FormatError> {
    if bindings.len() > MAX_BINDINGS {
        return Err(FormatError::new(format!(
            "Too many bindings ({} > {MAX_BINDINGS})",
            bindings.len()
        )));
    }
    let segments = parse_template(template)?;

    let mut binding_map: BTreeMap<&str, (&FormatValue, usize)> = BTreeMap::new();
    for (name, value) in bindings {
        if !is_valid_identifier(name) {
            return Err(FormatError::new(format!(
                "Invalid binding name '{name}': expected lowercase identifier [a-z][a-z0-9_]*"
            )));
        }
        if binding_map.contains_key(name) {
            return Err(FormatError::new(format!("Duplicate binding name '{name}'")));
        }
        let len = value.rendered_len(name)?;
        binding_map.insert(name, (value, len));
    }

    let mut used_names: BTreeSet<&str> = BTreeSet::new();
    let mut total_bytes: usize = 0;

    for seg in &segments {
        let seg_len = match seg {
            Segment::Literal(s) => s.len(),
            Segment::Brace(_) => 1,
            Segment::Placeholder(name) => {
                let &(_, len) = binding_map.get(name).ok_or_else(|| {
                    FormatError::new(format!("Missing binding for placeholder '{{{name}}}'"))
                })?;
                used_names.insert(name);
                len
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

    for name in binding_map.keys() {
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
            Segment::Placeholder(name) => {
                let (value, _) = binding_map[name];
                value.write_into(name, &mut output)?;
            }
        }
    }
    Ok(output)
}
