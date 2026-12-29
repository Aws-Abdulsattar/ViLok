//! Isolated, bounded JSON text <-> ViLok value prototype.
//! No public grammar, no file/network I/O, no unsafe, no external dependencies.

use std::collections::BTreeMap;

pub const MAX_JSON_BYTES: usize = 65_536;
pub const MAX_JSON_DEPTH: usize = 16;
pub const MAX_COLLECTION_LEN: usize = 1_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonVal {
    Decimal(String),
    Text(String),
    Flag(bool),
    List(Vec<JsonVal>),
    Record(BTreeMap<String, JsonVal>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub message: String,
    resource: bool,
}
impl JsonError {
    fn new(m: impl Into<String>) -> Self {
        Self {
            message: m.into(),
            resource: false,
        }
    }
    pub fn limit(m: impl Into<String>) -> Self {
        Self {
            message: m.into(),
            resource: true,
        }
    }
    pub fn is_resource_limit(&self) -> bool {
        self.resource
    }
}

const MAX_JSON_WORK: usize = 1_000_000;

fn local_work() -> impl FnMut(usize) -> Result<(), JsonError> {
    let mut remaining = MAX_JSON_WORK;
    move |cost| {
        remaining = remaining
            .checked_sub(cost)
            .ok_or_else(|| JsonError::limit("JSON work limit exceeded."))?;
        Ok(())
    }
}

pub fn parse_json(input: &str) -> Result<JsonVal, JsonError> {
    parse_json_with_work(input, &mut local_work())
}

pub fn parse_json_with_work(
    input: &str,
    charge: &mut dyn FnMut(usize) -> Result<(), JsonError>,
) -> Result<JsonVal, JsonError> {
    if input.len() > MAX_JSON_BYTES {
        return Err(JsonError::limit(format!(
            "Input exceeds MAX_JSON_BYTES ({}).",
            MAX_JSON_BYTES
        )));
    }
    // Every scan, decoded byte, number copy and node has at most constant
    // per-input-byte work. Object comparisons receive an additional charge.
    charge(input.len().saturating_mul(4))?;
    let mut p = Parser {
        s: input.as_bytes(),
        i: 0,
        charge,
    };
    p.ws();
    let v = p.val(0)?;
    p.ws();
    if p.i != p.s.len() {
        return Err(JsonError::new(format!(
            "Unexpected trailing content at byte {}.",
            p.i
        )));
    }
    Ok(v)
}

pub fn format_json(v: &JsonVal) -> Result<String, JsonError> {
    format_json_with_work(v, MAX_JSON_BYTES, &mut local_work())
}

pub fn format_json_with_work(
    value: &JsonVal,
    max_bytes: usize,
    charge: &mut dyn FnMut(usize) -> Result<(), JsonError>,
) -> Result<String, JsonError> {
    let mut out = Writer {
        text: String::new(),
        max_bytes: max_bytes.min(MAX_JSON_BYTES),
        charge,
    };
    out.value(value, 0)?;
    Ok(out.text)
}

struct Writer<'w> {
    text: String,
    max_bytes: usize,
    charge: &'w mut dyn FnMut(usize) -> Result<(), JsonError>,
}
impl Writer<'_> {
    fn push(&mut self, text: &str) -> Result<(), JsonError> {
        if text.len() > self.max_bytes.saturating_sub(self.text.len()) {
            return Err(JsonError::limit("JSON output byte limit exceeded."));
        }
        (self.charge)(text.len().saturating_add(1))?;
        self.text
            .try_reserve(text.len())
            .map_err(|_| JsonError::limit("Could not allocate JSON output."))?;
        self.text.push_str(text);
        Ok(())
    }
    fn string(&mut self, text: &str) -> Result<(), JsonError> {
        self.push("\"")?;
        for ch in text.chars() {
            match ch {
                '"' => self.push("\\\"")?,
                '\\' => self.push("\\\\")?,
                '\n' => self.push("\\n")?,
                '\r' => self.push("\\r")?,
                '\t' => self.push("\\t")?,
                '\u{8}' => self.push("\\b")?,
                '\u{c}' => self.push("\\f")?,
                ch if ch.is_control() => self.push(&format!("\\u{:04x}", ch as u32))?,
                ch => self.push(ch.encode_utf8(&mut [0; 4]))?,
            }
        }
        self.push("\"")
    }
    fn value(&mut self, value: &JsonVal, depth: usize) -> Result<(), JsonError> {
        match value {
            JsonVal::Decimal(d) => {
                // Check even values created outside the parser. Never emit
                // malformed numbers or out-of-bound decimal lexemes.
                if d.len() > self.max_bytes.saturating_sub(self.text.len()) {
                    return Err(JsonError::limit("JSON output byte limit exceeded."));
                }
                let mut index = 0;
                scan_number(d.as_bytes(), &mut index)?;
                if index != d.len() {
                    return Err(JsonError::new("Invalid JSON decimal."));
                }
                self.push(d)
            }
            JsonVal::Flag(b) => self.push(if *b { "true" } else { "false" }),
            JsonVal::Text(t) => self.string(t),
            JsonVal::List(items) => {
                check_container(depth, items.len())?;
                self.push("[")?;
                for (i, item) in items.iter().enumerate() {
                    if i != 0 {
                        self.push(",")?;
                    }
                    self.value(item, depth + 1)?;
                }
                self.push("]")
            }
            JsonVal::Record(map) => {
                check_container(depth, map.len())?;
                self.push("{")?;
                for (i, (key, value)) in map.iter().enumerate() {
                    if i != 0 {
                        self.push(",")?;
                    }
                    self.string(key)?;
                    self.push(":")?;
                    self.value(value, depth + 1)?;
                }
                self.push("}")
            }
        }
    }
}

fn check_container(depth: usize, len: usize) -> Result<(), JsonError> {
    if depth >= MAX_JSON_DEPTH {
        return Err(JsonError::limit(format!(
            "Nesting depth exceeds MAX_JSON_DEPTH ({}).",
            MAX_JSON_DEPTH
        )));
    }
    if len > MAX_COLLECTION_LEN {
        return Err(JsonError::limit(format!(
            "Collection exceeds MAX_COLLECTION_LEN ({}).",
            MAX_COLLECTION_LEN
        )));
    }
    Ok(())
}

fn scan_number(bytes: &[u8], index: &mut usize) -> Result<(), JsonError> {
    if bytes.get(*index) == Some(&b'-') {
        *index += 1;
    }
    match bytes.get(*index) {
        Some(b'0') => {
            *index += 1;
            if bytes.get(*index).is_some_and(u8::is_ascii_digit) {
                return Err(JsonError::new(
                    "Leading zeroes are not allowed in JSON numbers.",
                ));
            }
        }
        Some(b'1'..=b'9') => {
            *index += 1;
            while bytes.get(*index).is_some_and(u8::is_ascii_digit) {
                *index += 1;
            }
        }
        _ => return Err(JsonError::new("Expected a digit in JSON number.")),
    }
    if bytes.get(*index) == Some(&b'.') {
        *index += 1;
        let start = *index;
        while bytes.get(*index).is_some_and(u8::is_ascii_digit) {
            *index += 1;
        }
        if *index == start {
            return Err(JsonError::new("Invalid decimal fraction."));
        }
    }
    if matches!(bytes.get(*index), Some(b'e' | b'E')) {
        return Err(JsonError::new(
            "Scientific notation is not supported in bounded ViLok decimals.",
        ));
    }
    Ok(())
}

struct Parser<'a, 'w> {
    s: &'a [u8],
    i: usize,
    charge: &'w mut dyn FnMut(usize) -> Result<(), JsonError>,
}
impl Parser<'_, '_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\r' | b'\n') {
            self.i += 1;
        }
    }
    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }
    fn val(&mut self, depth: usize) -> Result<JsonVal, JsonError> {
        if depth > MAX_JSON_DEPTH {
            return Err(JsonError::limit(format!(
                "Nesting depth exceeds MAX_JSON_DEPTH ({}).",
                MAX_JSON_DEPTH
            )));
        }
        self.ws();
        match self.peek() {
            Some(b'{') => {
                check_container(depth, 0)?;
                self.obj(depth + 1)
            }
            Some(b'[') => {
                check_container(depth, 0)?;
                self.arr(depth + 1)
            }
            Some(b'"') => Ok(JsonVal::Text(self.str()?)),
            Some(b't') if self.lit(b"true") => Ok(JsonVal::Flag(true)),
            Some(b'f') if self.lit(b"false") => Ok(JsonVal::Flag(false)),
            Some(b'n') if self.lit(b"null") => Err(JsonError::new(
                "null is not supported yet; explicit absence is coordinated with #82.",
            )),
            Some(b'-') | Some(b'0'..=b'9') => self.num(),
            _ => Err(JsonError::new(format!(
                "Unexpected token at byte {}.",
                self.i
            ))),
        }
    }
    fn lit(&mut self, kw: &[u8]) -> bool {
        if self.s[self.i..].starts_with(kw) {
            self.i += kw.len();
            true
        } else {
            false
        }
    }
    fn str(&mut self) -> Result<String, JsonError> {
        self.i += 1;
        let mut out = String::new();
        let mut start = self.i;
        loop {
            match self.peek() {
                None => return Err(JsonError::new("Unterminated string literal.")),
                Some(b'"' | b'\\') => {
                    let plain = std::str::from_utf8(&self.s[start..self.i])
                        .map_err(|_| JsonError::new("Invalid UTF-8 in string."))?;
                    out.try_reserve(plain.len())
                        .map_err(|_| JsonError::limit("Could not allocate JSON text."))?;
                    out.push_str(plain);
                    let marker = self.s[self.i];
                    self.i += 1;
                    if marker == b'"' {
                        return Ok(out);
                    }
                    let escaped = self
                        .peek()
                        .ok_or_else(|| JsonError::new("Truncated JSON escape."))?;
                    self.i += 1;
                    let ch = match escaped {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => {
                            let first = self.hex_quad()?;
                            let scalar = if (0xd800..=0xdbff).contains(&first) {
                                if !self.s[self.i..].starts_with(b"\\u") {
                                    return Err(JsonError::new("Unpaired JSON high surrogate."));
                                }
                                self.i += 2;
                                let low = self.hex_quad()?;
                                if !(0xdc00..=0xdfff).contains(&low) {
                                    return Err(JsonError::new("Invalid JSON surrogate pair."));
                                }
                                0x10000 + ((first - 0xd800) << 10) + (low - 0xdc00)
                            } else {
                                first
                            };
                            char::from_u32(scalar)
                                .ok_or_else(|| JsonError::new("Invalid JSON Unicode scalar."))?
                        }
                        _ => return Err(JsonError::new("Unsupported JSON escape.")),
                    };
                    out.try_reserve(ch.len_utf8())
                        .map_err(|_| JsonError::limit("Could not allocate JSON text."))?;
                    out.push(ch);
                    start = self.i;
                }
                Some(0..=31) => {
                    return Err(JsonError::new(
                        "JSON strings cannot contain an unescaped control character.",
                    ));
                }
                Some(_) => self.i += 1,
            }
        }
    }
    fn hex_quad(&mut self) -> Result<u32, JsonError> {
        let mut value = 0u32;
        for _ in 0..4 {
            let digit = self
                .peek()
                .and_then(|c| (c as char).to_digit(16))
                .ok_or_else(|| JsonError::new("Invalid JSON Unicode escape."))?;
            self.i += 1;
            value = value * 16 + digit;
        }
        Ok(value)
    }
    fn num(&mut self) -> Result<JsonVal, JsonError> {
        let start = self.i;
        scan_number(self.s, &mut self.i)?;
        let raw = std::str::from_utf8(&self.s[start..self.i])
            .map_err(|_| JsonError::new("Invalid JSON number."))?;
        let mut owned = String::new();
        owned
            .try_reserve_exact(raw.len())
            .map_err(|_| JsonError::limit("Could not allocate JSON number."))?;
        owned.push_str(raw);
        Ok(JsonVal::Decimal(owned))
    }
    fn arr(&mut self, depth: usize) -> Result<JsonVal, JsonError> {
        self.i += 1;
        self.ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.i += 1;
            return Ok(JsonVal::List(items));
        }
        loop {
            if items.len() >= MAX_COLLECTION_LEN {
                return Err(JsonError::limit(format!(
                    "List length exceeds MAX_COLLECTION_LEN ({}).",
                    MAX_COLLECTION_LEN
                )));
            }
            items
                .try_reserve(1)
                .map_err(|_| JsonError::limit("Could not allocate JSON list."))?;
            items.push(self.val(depth)?);
            self.ws();
            match self.peek() {
                Some(b',') => {
                    self.i += 1;
                    self.ws();
                }
                Some(b']') => {
                    self.i += 1;
                    return Ok(JsonVal::List(items));
                }
                _ => return Err(JsonError::new("Expected ',' or ']' in list.")),
            }
        }
    }
    fn obj(&mut self, depth: usize) -> Result<JsonVal, JsonError> {
        self.i += 1;
        self.ws();
        let mut map = BTreeMap::new();
        if self.peek() == Some(b'}') {
            self.i += 1;
            return Ok(JsonVal::Record(map));
        }
        loop {
            if map.len() >= MAX_COLLECTION_LEN {
                return Err(JsonError::limit(format!(
                    "Record size exceeds MAX_COLLECTION_LEN ({}).",
                    MAX_COLLECTION_LEN
                )));
            }
            self.ws();
            if self.peek() != Some(b'"') {
                return Err(JsonError::new("Expected quoted string key in record."));
            }
            let k = self.str()?;
            // Conservative bound for all key comparisons (including duplicate
            // detection and insertion). Charge before inspecting or inserting.
            (self.charge)(
                k.len()
                    .saturating_add(1)
                    .saturating_mul(map.len().saturating_add(1))
                    .saturating_mul(2),
            )?;
            if map.contains_key(&k) {
                return Err(JsonError::new(format!(
                    "Duplicate key '{}' is not allowed in ViLok JSON records.",
                    k.chars().take(64).collect::<String>().escape_debug()
                )));
            }
            self.ws();
            if self.peek() != Some(b':') {
                return Err(JsonError::new("Expected ':' after record key."));
            }
            self.i += 1;
            let v = self.val(depth)?;
            map.insert(k, v);
            self.ws();
            match self.peek() {
                Some(b',') => {
                    self.i += 1;
                    self.ws();
                }
                Some(b'}') => {
                    self.i += 1;
                    return Ok(JsonVal::Record(map));
                }
                _ => return Err(JsonError::new("Expected ',' or '}' in record.")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_decimal_and_unicode() {
        let src = r#"{"z":12.340,"city":"München","greeting":"नमस्ते"}"#;
        let parsed = parse_json(src).unwrap();
        let out = format_json(&parsed).unwrap();
        assert_eq!(out, r#"{"city":"München","greeting":"नमस्ते","z":12.340}"#);
    }
    #[test]
    fn strict_escapes_and_surrogates_round_trip() {
        let sample = r#""quote: \" \\ \/ \b \f \n \r \t \u0000 \uD83D\uDE00""#;
        let decoded = parse_json(sample).unwrap();
        assert_eq!(
            decoded,
            JsonVal::Text("quote: \" \\ / \u{8} \u{c} \n \r \t \0 \u{1f600}".into())
        );
        let encoded = format_json(&decoded).unwrap();
        assert_eq!(parse_json(&encoded).unwrap(), decoded);
        for invalid in [
            r#""\q""#,
            r#""\uD800""#,
            r#""\uDE00""#,
            r#""\uD800\u1234""#,
            r#""\u00zz""#,
            "\"a\u{1}b\"",
        ] {
            assert!(parse_json(invalid).is_err(), "{invalid:?}");
        }
    }

    #[test]
    fn strict_decimal_grammar_and_empty_depth_limit() {
        for invalid in [
            "-",
            "00",
            "-01",
            "1.",
            ".1",
            "-.1",
            "1e2",
            "1 2",
            "[1,]",
            "{\"a\":1,}",
        ] {
            assert!(parse_json(invalid).is_err(), "{invalid}");
        }
        let exact = format!(
            "{}{}",
            "[".repeat(MAX_JSON_DEPTH),
            "]".repeat(MAX_JSON_DEPTH)
        );
        assert!(parse_json(&exact).is_ok());
        let beyond = format!("[{exact}]");
        assert!(parse_json(&beyond).unwrap_err().is_resource_limit());
        assert!(format_json(&JsonVal::Decimal("01".into())).is_err());
    }

    #[test]
    fn output_and_work_limits_are_checked_before_append_or_parse() {
        let text = JsonVal::Text("\n".repeat(MAX_JSON_BYTES));
        assert!(format_json(&text).unwrap_err().is_resource_limit());
        assert!(format_json_with_work(&JsonVal::Text("a".into()), 3, &mut local_work()).is_ok());
        assert!(
            format_json_with_work(&JsonVal::Text("a".into()), 2, &mut local_work())
                .unwrap_err()
                .is_resource_limit()
        );
        assert!(
            parse_json_with_work("1", &mut |_| Err(JsonError::limit("test work limit")))
                .unwrap_err()
                .is_resource_limit()
        );
        assert!(
            format_json_with_work(&JsonVal::Flag(true), MAX_JSON_BYTES, &mut |_| Err(
                JsonError::limit("test work limit")
            ))
            .unwrap_err()
            .is_resource_limit()
        );
    }

    #[test]
    fn rejects_null_and_duplicates() {
        assert!(parse_json("null").unwrap_err().message.contains("#82"));
        assert!(
            parse_json(r#"{"a":1,"a":2}"#)
                .unwrap_err()
                .message
                .contains("Duplicate key 'a'")
        );
    }
    #[test]
    fn rejects_scientific_notation() {
        assert!(
            parse_json("1e5")
                .unwrap_err()
                .message
                .contains("Scientific notation")
        );
    }
    #[test]
    fn enforces_nesting_limit() {
        let deep = format!(
            "{}1{}",
            "[".repeat(MAX_JSON_DEPTH + 2),
            "]".repeat(MAX_JSON_DEPTH + 2)
        );
        assert!(
            parse_json(&deep)
                .unwrap_err()
                .message
                .contains("MAX_JSON_DEPTH")
        );
    }
}
