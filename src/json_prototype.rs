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
}
impl JsonError {
    fn new(m: impl Into<String>) -> Self {
        Self { message: m.into() }
    }
}

pub fn parse_json(input: &str) -> Result<JsonVal, JsonError> {
    if input.len() > MAX_JSON_BYTES {
        return Err(JsonError::new(format!(
            "Input size {} exceeds MAX_JSON_BYTES ({}).",
            input.len(),
            MAX_JSON_BYTES
        )));
    }
    let mut p = Parser {
        s: input.as_bytes(),
        i: 0,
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

pub fn format_json(v: &JsonVal) -> String {
    match v {
        JsonVal::Decimal(d) => d.clone(),
        JsonVal::Flag(b) => if *b { "true" } else { "false" }.to_string(),
        JsonVal::Text(t) => format!("\"{}\"", t.replace('\\', "\\\\").replace('\"', "\\\"")),
        JsonVal::List(items) => format!(
            "[{}]",
            items.iter().map(format_json).collect::<Vec<_>>().join(",")
        ),
        JsonVal::Record(map) => {
            let parts: Vec<String> = map
                .iter()
                .map(|(k, val)| {
                    format!(
                        "{}:{}",
                        format_json(&JsonVal::Text(k.clone())),
                        format_json(val)
                    )
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}
impl<'a> Parser<'a> {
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
            return Err(JsonError::new(format!(
                "Nesting depth exceeds MAX_JSON_DEPTH ({}).",
                MAX_JSON_DEPTH
            )));
        }
        self.ws();
        match self.peek() {
            Some(b'{') => self.obj(depth + 1),
            Some(b'[') => self.arr(depth + 1),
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
        let start = self.i;
        while self.i < self.s.len() {
            if self.s[self.i] == b'\\' {
                self.i += 2;
                continue;
            }
            if self.s[self.i] == b'"' {
                let out = std::str::from_utf8(&self.s[start..self.i])
                    .map_err(|_| JsonError::new("Invalid UTF-8 in string."))?
                    .to_string();
                self.i += 1;
                return Ok(out.replace("\\\"", "\"").replace("\\\\", "\\"));
            }
            self.i += 1;
        }
        Err(JsonError::new("Unterminated string literal."))
    }
    fn num(&mut self) -> Result<JsonVal, JsonError> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.i += 1;
        }
        if self.peek() == Some(b'.') {
            self.i += 1;
            let frac_start = self.i;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.i += 1;
            }
            if self.i == frac_start {
                return Err(JsonError::new("Invalid decimal fraction."));
            }
        }
        if matches!(self.peek(), Some(b'e') | Some(b'E')) {
            return Err(JsonError::new(
                "Scientific notation is not supported in bounded ViLok decimals.",
            ));
        }
        let raw = std::str::from_utf8(&self.s[start..self.i])
            .unwrap()
            .to_string();
        Ok(JsonVal::Decimal(raw))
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
                return Err(JsonError::new(format!(
                    "List length exceeds MAX_COLLECTION_LEN ({}).",
                    MAX_COLLECTION_LEN
                )));
            }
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
                return Err(JsonError::new(format!(
                    "Record size exceeds MAX_COLLECTION_LEN ({}).",
                    MAX_COLLECTION_LEN
                )));
            }
            self.ws();
            if self.peek() != Some(b'"') {
                return Err(JsonError::new("Expected quoted string key in record."));
            }
            let k = self.str()?;
            if map.contains_key(&k) {
                return Err(JsonError::new(format!(
                    "Duplicate key '{}' is not allowed in ViLok JSON records.",
                    k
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
        let out = format_json(&parsed);
        assert_eq!(out, r#"{"city":"München","greeting":"नमस्ते","z":12.340}"#);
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
