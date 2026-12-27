use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{self, BufRead, BufReader, Write};
use std::process::ExitCode;

use vilok::budget::Budgets;
use vilok::engine;

const MAX_MESSAGE_BYTES: usize = 2 * 1024 * 1024; // 2 MiB JSON-RPC message bound
const MAX_DOCUMENT_BYTES: usize = 1024 * 1024; // 1 MiB in-memory document bound
const MAX_OPEN_DOCUMENTS: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
struct LspPosition {
    line: usize,
    character: usize, // UTF-16 code units
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LspRange {
    start: LspPosition,
    end: LspPosition,
}

#[derive(Debug, Clone)]
struct Document {
    _version: i64,
    _text: String,
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Convert a 0-based byte column within a line into UTF-16 code units.
#[cfg(test)]
fn byte_col_to_utf16(line: &str, byte_col: usize) -> usize {
    let clamped = byte_col.min(line.len());
    let prefix = if line.is_char_boundary(clamped) {
        &line[..clamped]
    } else {
        let mut idx = clamped;
        while idx > 0 && !line.is_char_boundary(idx) {
            idx -= 1;
        }
        &line[..idx]
    };
    prefix.encode_utf16().count()
}

/// Build a safe, ordered, in-bounds LSP range for a 1-based line number from checker output.
fn diagnostic_range_for_line(source: &str, line_1_based: usize) -> LspRange {
    let lines: Vec<&str> = source.split('\n').collect();
    let max_line = lines.len().saturating_sub(1);
    let line_idx = line_1_based.saturating_sub(1).min(max_line);
    let line_text = lines
        .get(line_idx)
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .unwrap_or("");
    let end_utf16 = line_text.encode_utf16().count();
    LspRange {
        start: LspPosition {
            line: line_idx,
            character: 0,
        },
        end: LspPosition {
            line: line_idx,
            character: end_utf16,
        },
    }
}

fn parse_checker_line(message: &str) -> usize {
    message
        .strip_prefix("Line ")
        .and_then(|rest| rest.split_once(':'))
        .and_then(|(n, _)| n.parse::<usize>().ok())
        .unwrap_or(1)
}

fn check_document_diagnostics(text: &str, budgets: &Budgets) -> String {
    if text.len() > MAX_DOCUMENT_BYTES {
        let range = diagnostic_range_for_line(text, 1);
        return format!(
            "[{{\"range\":{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}},\"severity\":1,\"source\":\"vilok\",\"message\":\"Document exceeds 1 MiB LSP limit.\"}}]",
            range.start.line, range.start.character, range.end.line, range.end.character
        );
    }

    match engine::check_with_budgets(text, budgets) {
        Ok(_) => "[]".to_string(),
        Err(msg) => {
            let line = parse_checker_line(&msg);
            let range = diagnostic_range_for_line(text, line);
            let clean = msg.strip_suffix(" No steps ran.").unwrap_or(&msg);
            format!(
                "[{{\"range\":{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}},\"severity\":1,\"source\":\"vilok\",\"message\":{}}}]",
                range.start.line,
                range.start.character,
                range.end.line,
                range.end.character,
                json_escape(clean)
            )
        }
    }
}

// --- Minimal JSON parser for LSP messages (stdlib-only, no unsafe) ---

#[allow(dead_code)]
#[derive(Debug, Clone)]
enum Json {
    Null,
    Bool(bool),
    Number(i64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Number(n) => Some(*n),
            _ => None,
        }
    }

    fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(a) => Some(a),
            _ => None,
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Result<Json, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_obj(),
            Some(b'[') => self.parse_arr(),
            Some(b'"') => self.parse_str().map(Json::Str),
            Some(b't') => self.consume_literal(b"true", Json::Bool(true)),
            Some(b'f') => self.consume_literal(b"false", Json::Bool(false)),
            Some(b'n') => self.consume_literal(b"null", Json::Null),
            Some(b'-' | b'0'..=b'9') => self.parse_num(),
            Some(c) => Err(format!("unexpected byte {c} at {}", self.pos)),
            None => Err("unexpected end of JSON".to_string()),
        }
    }

    fn consume_literal(&mut self, lit: &[u8], val: Json) -> Result<Json, String> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err(format!("invalid literal at {}", self.pos))
        }
    }

    fn parse_num(&mut self) -> Result<Json, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b'0'..=b'9') = self.peek() {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while let Some(b'0'..=b'9') = self.peek() {
                self.pos += 1;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid utf8 in number")?;
        let n = s
            .split('.')
            .next()
            .unwrap_or("0")
            .parse::<i64>()
            .unwrap_or(0);
        Ok(Json::Number(n))
    }

    fn parse_str(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err("expected '\"'".to_string());
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self.bytes.get(self.pos).copied().ok_or("eof in escape")?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            if self.pos + 4 > self.bytes.len() {
                                return Err("short unicode escape".to_string());
                            }
                            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                                .map_err(|_| "invalid hex")?;
                            let code =
                                u16::from_str_radix(hex, 16).map_err(|_| "bad unicode escape")?;
                            self.pos += 4;
                            if (0xD800..=0xDBFF).contains(&code)
                                && self.bytes[self.pos..].starts_with(b"\\u")
                                && self.pos + 6 <= self.bytes.len()
                            {
                                let low_hex =
                                    std::str::from_utf8(&self.bytes[self.pos + 2..self.pos + 6])
                                        .map_err(|_| "invalid low surrogate hex")?;
                                let low = u16::from_str_radix(low_hex, 16)
                                    .map_err(|_| "bad low surrogate")?;
                                if (0xDC00..=0xDFFF).contains(&low) {
                                    self.pos += 6;
                                    let combined = 0x10000
                                        + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                                    if let Some(ch) = char::from_u32(combined) {
                                        out.push(ch);
                                        continue;
                                    }
                                }
                            }
                            if let Some(ch) = char::from_u32(code as u32) {
                                out.push(ch);
                            }
                        }
                        other => return Err(format!("unknown escape \\{}", other as char)),
                    }
                }
                _ => {
                    // Decode UTF-8 sequence starting at self.pos - 1
                    let rest = std::str::from_utf8(&self.bytes[self.pos - 1..])
                        .map_err(|e| format!("invalid utf8: {e}"))?;
                    let ch = rest.chars().next().ok_or("empty char")?;
                    self.pos += ch.len_utf8() - 1;
                    out.push(ch);
                }
            }
        }
        Err("unterminated string".to_string())
    }

    fn parse_arr(&mut self) -> Result<Json, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                _ => return Err("expected ',' or ']'".to_string()),
            }
        }
    }

    fn parse_obj(&mut self) -> Result<Json, String> {
        self.pos += 1; // '{'
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Json::Obj(entries));
        }
        loop {
            self.skip_ws();
            let key = self.parse_str()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err("expected ':'".to_string());
            }
            self.pos += 1;
            let val = self.parse_value()?;
            entries.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Obj(entries));
                }
                _ => return Err("expected ',' or '}'".to_string()),
            }
        }
    }
}

fn read_lsp_message<R: BufRead>(reader: &mut R) -> io::Result<Option<String>> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some(val) = trimmed.strip_prefix("Content-Length:") {
            let parsed = val.trim().parse::<usize>().map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "invalid Content-Length")
            })?;
            if parsed > MAX_MESSAGE_BYTES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "LSP message exceeds maximum allowed size",
                ));
            }
            content_length = Some(parsed);
        }
    }
    let len = content_length.ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "missing Content-Length header")
    })?;
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    let body = String::from_utf8(buf)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid UTF-8 body"))?;
    Ok(Some(body))
}

fn write_lsp_message<W: Write>(writer: &mut W, json_body: &str) -> io::Result<()> {
    write!(
        writer,
        "Content-Length: {}\r\n\r\n{}",
        json_body.len(),
        json_body
    )?;
    writer.flush()
}

fn publish_diagnostics<W: Write>(
    writer: &mut W,
    uri: &str,
    diagnostics_json: &str,
) -> io::Result<()> {
    let msg = format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/publishDiagnostics\",\"params\":{{\"uri\":{},\"diagnostics\":{}}}}}",
        json_escape(uri),
        diagnostics_json
    );
    write_lsp_message(writer, &msg)
}

fn handle_session<R: BufRead, W: Write>(reader: &mut R, writer: &mut W) -> io::Result<u8> {
    let budgets = Budgets::default();
    let mut docs: HashMap<String, Document> = HashMap::new();
    let mut shutdown_requested = false;

    while let Some(raw) = read_lsp_message(reader)? {
        let Ok(msg) = Parser::new(&raw).parse_value() else {
            continue;
        };
        let method = msg.get("method").and_then(|v| v.as_str()).unwrap_or("");
        let id = msg.get("id").and_then(|v| v.as_i64());

        match method {
            "initialize" => {
                if let Some(req_id) = id {
                    let resp = format!(
                        "{{\"jsonrpc\":\"2.0\",\"id\":{req_id},\"result\":{{\"capabilities\":{{\"textDocumentSync\":1}}}}}}"
                    );
                    write_lsp_message(writer, &resp)?;
                }
            }
            "initialized" => {}
            "textDocument/didOpen" => {
                if let Some(td) = msg.get("params").and_then(|p| p.get("textDocument"))
                    && let (Some(uri), Some(text)) = (
                        td.get("uri").and_then(|v| v.as_str()),
                        td.get("text").and_then(|v| v.as_str()),
                    )
                {
                    let version = td.get("version").and_then(|v| v.as_i64()).unwrap_or(0);
                    if docs.len() < MAX_OPEN_DOCUMENTS || docs.contains_key(uri) {
                        docs.insert(
                            uri.to_string(),
                            Document {
                                _version: version,
                                _text: text.to_string(),
                            },
                        );
                    }
                    let diags = check_document_diagnostics(text, &budgets);
                    publish_diagnostics(writer, uri, &diags)?;
                }
            }
            "textDocument/didChange" => {
                if let Some(params) = msg.get("params")
                    && let Some(uri) = params
                        .get("textDocument")
                        .and_then(|td| td.get("uri"))
                        .and_then(|v| v.as_str())
                    && let Some(changes) = params.get("contentChanges").and_then(|c| c.as_arr())
                    && let Some(last) = changes.last()
                    && let Some(text) = last.get("text").and_then(|v| v.as_str())
                {
                    let version = params
                        .get("textDocument")
                        .and_then(|td| td.get("version"))
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0);
                    docs.insert(
                        uri.to_string(),
                        Document {
                            _version: version,
                            _text: text.to_string(),
                        },
                    );
                    let diags = check_document_diagnostics(text, &budgets);
                    publish_diagnostics(writer, uri, &diags)?;
                }
            }
            "textDocument/didClose" => {
                if let Some(uri) = msg
                    .get("params")
                    .and_then(|p| p.get("textDocument"))
                    .and_then(|td| td.get("uri"))
                    .and_then(|v| v.as_str())
                {
                    docs.remove(uri);
                    publish_diagnostics(writer, uri, "[]")?;
                }
            }
            "shutdown" => {
                shutdown_requested = true;
                if let Some(req_id) = id {
                    let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{req_id},\"result\":null}}");
                    write_lsp_message(writer, &resp)?;
                }
            }
            "exit" => {
                return Ok(if shutdown_requested { 0 } else { 1 });
            }
            _ => {}
        }
    }

    Ok(0)
}

fn main() -> ExitCode {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = BufReader::new(stdin.lock());
    let mut writer = stdout.lock();
    match handle_session(&mut reader, &mut writer) {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("vilok-lsp error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(body: &str) -> String {
        format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
    }

    #[test]
    fn utf16_positions_handle_emoji_and_unicode() {
        let line = "show \"Î©ðŸ˜€ hi\"";
        assert_eq!(byte_col_to_utf16(line, 0), 0);
        // "show \"" is 6 bytes and 6 UTF-16 units
        assert_eq!(byte_col_to_utf16(line, 6), 6);
        // Î© is 2 UTF-8 bytes, 1 UTF-16 unit
        assert_eq!(byte_col_to_utf16(line, 8), 7);
        // ðŸ˜€ is 4 UTF-8 bytes, 2 UTF-16 units (surrogate pair)
        assert_eq!(byte_col_to_utf16(line, 12), 9);
    }

    #[test]
    fn lsp_lifecycle_diagnostics_clear_multi_doc_and_shutdown() {
        let input = [
            frame(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#),
            frame(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#),
            frame(
                r#"{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///a.vilok","languageId":"vilok","version":1,"text":"show missing_var"}}}"#,
            ),
            frame(
                r#"{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///b.vilok","languageId":"vilok","version":1,"text":"show 42"}}}"#,
            ),
            frame(
                r#"{"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":"file:///a.vilok","version":2},"contentChanges":[{"text":"show \"fixed\""}]}}"#,
            ),
            frame(
                r#"{"jsonrpc":"2.0","method":"textDocument/didClose","params":{"textDocument":{"uri":"file:///a.vilok"}}}"#,
            ),
            frame(r#"{"jsonrpc":"2.0","id":2,"method":"shutdown"}"#),
            frame(r#"{"jsonrpc":"2.0","method":"exit"}"#),
        ]
        .concat();

        let mut reader = BufReader::new(input.as_bytes());
        let mut output = Vec::new();
        let code = handle_session(&mut reader, &mut output).expect("session failed");
        assert_eq!(code, 0);

        let out_str = String::from_utf8(output).expect("valid utf8 output");
        assert!(out_str.contains(r#""textDocumentSync":1"#));
        // a.vilok initially had a diagnostic
        assert!(out_str.contains(r#""uri":"file:///a.vilok","diagnostics":[{"#));
        // b.vilok was valid with empty diagnostics
        assert!(out_str.contains(r#""uri":"file:///b.vilok","diagnostics":[]"#));
        // a.vilok cleared after didChange fix and didClose
        let a_clear_count = out_str
            .matches(r#""uri":"file:///a.vilok","diagnostics":[]"#)
            .count();
        assert!(a_clear_count >= 2);
        // shutdown response
        assert!(out_str.contains(r#""id":2,"result":null"#));
    }
}
