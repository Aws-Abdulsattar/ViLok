//! Isolated, safe-Rust bounded CSV text codec prototype.
//! Zero external dependencies, zero unsafe, no I/O, no new public syntax.

pub const MAX_CSV_BYTES: usize = 65_536;
pub const MAX_CSV_ROWS: usize = 512;
pub const MAX_CSV_COLUMNS: usize = 32;
pub const MAX_CELL_LEN: usize = 1_024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsvColumnKind {
    Text,
    Decimal,
    Flag,
}

impl CsvColumnKind {
    pub fn name(self) -> &'static str {
        match self {
            CsvColumnKind::Text => "text",
            CsvColumnKind::Decimal => "decimal",
            CsvColumnKind::Flag => "flag",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvColumnSpec {
    pub name: String,
    pub kind: CsvColumnKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvSchema {
    pub columns: Vec<CsvColumnSpec>,
}

/// Exact decimal stored as canonical raw string (no floating-point loss).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvValue {
    Text(String),
    Decimal(String),
    Flag(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvTable {
    pub schema: CsvSchema,
    pub rows: Vec<Vec<CsvValue>>,
}

#[derive(Debug, Clone, Copy)]
pub struct CsvLimits {
    pub max_bytes: usize,
    pub max_rows: usize,
    pub max_columns: usize,
    pub max_cell_len: usize,
}

impl Default for CsvLimits {
    fn default() -> Self {
        Self {
            max_bytes: MAX_CSV_BYTES,
            max_rows: MAX_CSV_ROWS,
            max_columns: MAX_CSV_COLUMNS,
            max_cell_len: MAX_CELL_LEN,
        }
    }
}

pub fn decode_csv(input: &str, schema: &CsvSchema, limits: CsvLimits) -> Result<CsvTable, String> {
    if input.len() > limits.max_bytes {
        return Err(format!(
            "csv input exceeds max bytes limit ({} > {})",
            input.len(),
            limits.max_bytes
        ));
    }
    if schema.columns.is_empty() || schema.columns.len() > limits.max_columns {
        return Err(format!(
            "schema column count {} is outside 1..={}",
            schema.columns.len(),
            limits.max_columns
        ));
    }
    let raw_rows = parse_raw_rows(input, limits)?;
    if raw_rows.is_empty() {
        return Err("csv input is missing required header row".to_string());
    }
    let header = &raw_rows[0];
    if header.len() != schema.columns.len() {
        return Err(format!(
            "row 1: header has {} columns, expected {}",
            header.len(),
            schema.columns.len()
        ));
    }
    for (idx, (got, spec)) in header.iter().zip(schema.columns.iter()).enumerate() {
        if got != &spec.name {
            return Err(format!(
                "row 1, col {}: header mismatch, expected {:?}, got {:?}",
                idx + 1,
                spec.name,
                got
            ));
        }
    }
    let data_rows = &raw_rows[1..];
    if data_rows.len() > limits.max_rows {
        return Err(format!(
            "csv row count {} exceeds limit {}",
            data_rows.len(),
            limits.max_rows
        ));
    }
    let mut rows = Vec::with_capacity(data_rows.len());
    for (r_idx, raw_row) in data_rows.iter().enumerate() {
        let row_num = r_idx + 2;
        if raw_row.len() != schema.columns.len() {
            return Err(format!(
                "row {}: expected {} columns, found {}",
                row_num,
                schema.columns.len(),
                raw_row.len()
            ));
        }
        let mut parsed = Vec::with_capacity(schema.columns.len());
        for (c_idx, (cell, spec)) in raw_row.iter().zip(schema.columns.iter()).enumerate() {
            let col_num = c_idx + 1;
            let val = convert_cell(cell, spec.kind, row_num, col_num)?;
            parsed.push(val);
        }
        rows.push(parsed);
    }
    Ok(CsvTable {
        schema: schema.clone(),
        rows,
    })
}

pub fn encode_csv(table: &CsvTable, limits: CsvLimits) -> Result<String, String> {
    if table.schema.columns.len() > limits.max_columns {
        return Err(format!(
            "schema column count {} exceeds limit {}",
            table.schema.columns.len(),
            limits.max_columns
        ));
    }
    if table.rows.len() > limits.max_rows {
        return Err(format!(
            "table row count {} exceeds limit {}",
            table.rows.len(),
            limits.max_rows
        ));
    }
    let mut out = String::new();
    for (i, col) in table.schema.columns.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        append_escaped_field(&mut out, &col.name, limits.max_bytes)?;
    }
    for row in &table.rows {
        if row.len() != table.schema.columns.len() {
            return Err("row length does not match schema column count".to_string());
        }
        push_checked(&mut out, '\n', limits.max_bytes)?;
        for (i, val) in row.iter().enumerate() {
            if i > 0 {
                push_checked(&mut out, ',', limits.max_bytes)?;
            }
            let text = match val {
                CsvValue::Text(s) => s.as_str(),
                CsvValue::Decimal(d) => d.as_str(),
                CsvValue::Flag(true) => "true",
                CsvValue::Flag(false) => "false",
            };
            append_escaped_field(&mut out, text, limits.max_bytes)?;
        }
    }
    Ok(out)
}

fn convert_cell(
    cell: &str,
    kind: CsvColumnKind,
    row_num: usize,
    col_num: usize,
) -> Result<CsvValue, String> {
    match kind {
        CsvColumnKind::Text => Ok(CsvValue::Text(cell.to_string())),
        CsvColumnKind::Decimal => {
            if is_valid_exact_decimal(cell) {
                Ok(CsvValue::Decimal(cell.to_string()))
            } else {
                Err(format!(
                    "row {}, col {}: expected {}, got {:?}",
                    row_num,
                    col_num,
                    kind.name(),
                    cell
                ))
            }
        }
        CsvColumnKind::Flag => match cell {
            "true" => Ok(CsvValue::Flag(true)),
            "false" => Ok(CsvValue::Flag(false)),
            _ => Err(format!(
                "row {}, col {}: expected {}, got {:?}",
                row_num,
                col_num,
                kind.name(),
                cell
            )),
        },
    }
}

fn is_valid_exact_decimal(s: &str) -> bool {
    let body = s.strip_prefix('-').unwrap_or(s);
    if body.is_empty() {
        return false;
    }
    let mut parts = body.split('.');
    let int_part = match parts.next() {
        Some(p) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => p,
        _ => return false,
    };
    let _ = int_part;
    match parts.next() {
        None => true,
        Some(frac) => {
            !frac.is_empty() && frac.bytes().all(|b| b.is_ascii_digit()) && parts.next().is_none()
        }
    }
}

fn push_checked(out: &mut String, ch: char, max_bytes: usize) -> Result<(), String> {
    if out.len() + ch.len_utf8() > max_bytes {
        return Err(format!(
            "csv output exceeds max bytes limit ({})",
            max_bytes
        ));
    }
    out.push(ch);
    Ok(())
}

fn append_escaped_field(out: &mut String, field: &str, max_bytes: usize) -> Result<(), String> {
    let needs_quote = field
        .bytes()
        .any(|b| b == b',' || b == b'"' || b == b'\n' || b == b'\r');
    if !needs_quote {
        if out.len() + field.len() > max_bytes {
            return Err(format!(
                "csv output exceeds max bytes limit ({})",
                max_bytes
            ));
        }
        out.push_str(field);
        return Ok(());
    }
    push_checked(out, '"', max_bytes)?;
    for ch in field.chars() {
        if ch == '"' {
            push_checked(out, '"', max_bytes)?;
            push_checked(out, '"', max_bytes)?;
        } else {
            push_checked(out, ch, max_bytes)?;
        }
    }
    push_checked(out, '"', max_bytes)
}

fn parse_raw_rows(input: &str, limits: CsvLimits) -> Result<Vec<Vec<String>>, String> {
    let bytes = input.as_bytes();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut in_quotes = false;
    let mut field_started = false;
    let mut after_closing_quote = false;
    let mut i = 0usize;
    let mut line_num = 1usize;

    while i < bytes.len() {
        let ch = input[i..]
            .chars()
            .next()
            .ok_or_else(|| "invalid UTF-8 boundary".to_string())?;
        let step = ch.len_utf8();

        if in_quotes {
            if ch == '"' {
                if bytes.get(i + 1) == Some(&b'"') {
                    push_cell(&mut cell, '"', limits.max_cell_len, line_num, row.len() + 1)?;
                    i += 2;
                    continue;
                }
                in_quotes = false;
                after_closing_quote = true;
                i += step;
                continue;
            }
            if ch == '\r' && bytes.get(i + 1) == Some(&b'\n') {
                push_cell(
                    &mut cell,
                    '\n',
                    limits.max_cell_len,
                    line_num,
                    row.len() + 1,
                )?;
                line_num += 1;
                i += 2;
                continue;
            }
            if ch == '\n' {
                line_num += 1;
            }
            push_cell(&mut cell, ch, limits.max_cell_len, line_num, row.len() + 1)?;
            i += step;
            continue;
        }

        if after_closing_quote && ch != ',' && ch != '\n' && ch != '\r' {
            return Err(format!(
                "row {}, col {}: unexpected character {:?} after closing quote",
                line_num,
                row.len() + 1,
                ch
            ));
        }

        match ch {
            '"' if !field_started => {
                in_quotes = true;
                field_started = true;
                i += step;
            }
            '"' => {
                return Err(format!(
                    "row {}, col {}: unexpected quote in unquoted field",
                    line_num,
                    row.len() + 1
                ));
            }
            ',' => {
                row.push(std::mem::take(&mut cell));
                if row.len() > limits.max_columns {
                    return Err(format!(
                        "row {}: column count exceeds limit {}",
                        line_num, limits.max_columns
                    ));
                }
                field_started = false;
                after_closing_quote = false;
                i += step;
            }
            '\r' if bytes.get(i + 1) == Some(&b'\n') => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
                if rows.len() > limits.max_rows + 1 {
                    return Err(format!("csv row count exceeds limit {}", limits.max_rows));
                }
                line_num += 1;
                field_started = false;
                after_closing_quote = false;
                i += 2;
            }
            '\n' => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
                if rows.len() > limits.max_rows + 1 {
                    return Err(format!("csv row count exceeds limit {}", limits.max_rows));
                }
                line_num += 1;
                field_started = false;
                after_closing_quote = false;
                i += step;
            }
            _ => {
                field_started = true;
                push_cell(&mut cell, ch, limits.max_cell_len, line_num, row.len() + 1)?;
                i += step;
            }
        }
    }

    if in_quotes {
        return Err(format!(
            "row {}, col {}: unclosed quoted field",
            line_num,
            row.len() + 1
        ));
    }

    if !rows.is_empty() || !row.is_empty() || !cell.is_empty() || field_started {
        row.push(cell);
        rows.push(row);
    }

    Ok(rows)
}

fn push_cell(
    cell: &mut String,
    ch: char,
    max_len: usize,
    row_num: usize,
    col_num: usize,
) -> Result<(), String> {
    if cell.len() + ch.len_utf8() > max_len {
        return Err(format!(
            "row {}, col {}: cell length exceeds limit {}",
            row_num, col_num, max_len
        ));
    }
    cell.push(ch);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expense_schema() -> CsvSchema {
        CsvSchema {
            columns: vec![
                CsvColumnSpec {
                    name: "item".to_string(),
                    kind: CsvColumnKind::Text,
                },
                CsvColumnSpec {
                    name: "amount".to_string(),
                    kind: CsvColumnKind::Decimal,
                },
                CsvColumnSpec {
                    name: "paid".to_string(),
                    kind: CsvColumnKind::Flag,
                },
            ],
        }
    }

    #[test]
    fn round_trips_commas_quotes_newlines_unicode_and_exact_decimals() {
        let input = "item,amount,paid\r\n\"Tea, \"\"Masala\"\"\r\nChai\",12.50,true\r\n\"à¤¨à¤®à¤¸à¥à¤¤à¥‡\",0.10,false\r\n\"=SUM(A1:A2)\",-99.95,true";
        let schema = expense_schema();
        let table = decode_csv(input, &schema, CsvLimits::default()).unwrap();
        assert_eq!(table.rows.len(), 3);
        assert_eq!(
            table.rows[0][0],
            CsvValue::Text("Tea, \"Masala\"\nChai".to_string())
        );
        assert_eq!(table.rows[0][1], CsvValue::Decimal("12.50".to_string()));
        assert_eq!(
            table.rows[1][0],
            CsvValue::Text("à¤¨à¤®à¤¸à¥à¤¤à¥‡".to_string())
        );
        assert_eq!(table.rows[2][0], CsvValue::Text("=SUM(A1:A2)".to_string()));
        let exported = encode_csv(&table, CsvLimits::default()).unwrap();
        assert_eq!(
            exported,
            "item,amount,paid\n\"Tea, \"\"Masala\"\"\nChai\",12.50,true\nà¤¨à¤®à¤¸à¥à¤¤à¥‡,0.10,false\n=SUM(A1:A2),-99.95,true"
        );
    }

    #[test]
    fn rejects_header_mismatch_malformed_quotes_wrong_len_and_type_errors() {
        let schema = expense_schema();
        assert!(
            decode_csv(
                "wrong,amount,paid\nRent,100,true",
                &schema,
                CsvLimits::default()
            )
            .is_err()
        );
        assert!(
            decode_csv(
                "item,amount,paid\n\"unclosed,10,true",
                &schema,
                CsvLimits::default()
            )
            .is_err()
        );
        assert!(decode_csv("item,amount,paid\nRent,100", &schema, CsvLimits::default()).is_err());
        assert!(
            decode_csv(
                "item,amount,paid\nRent,,true",
                &schema,
                CsvLimits::default()
            )
            .is_err()
        );
        assert!(
            decode_csv(
                "item,amount,paid\nRent,abc,true",
                &schema,
                CsvLimits::default()
            )
            .is_err()
        );
        assert!(
            decode_csv(
                "item,amount,paid\nRent,10.00,yes",
                &schema,
                CsvLimits::default()
            )
            .is_err()
        );
    }

    #[test]
    fn enforces_limits_before_allocation_and_allows_empty_text_cells() {
        let schema = expense_schema();
        let tiny = CsvLimits {
            max_bytes: 10,
            ..CsvLimits::default()
        };
        assert!(decode_csv("item,amount,paid\nRent,10.00,true", &schema, tiny).is_err());

        let one_row = CsvLimits {
            max_rows: 1,
            ..CsvLimits::default()
        };
        assert!(decode_csv("item,amount,paid\nA,1,true\nB,2,false", &schema, one_row).is_err());

        let table = decode_csv(
            "item,amount,paid\n,10.00,true",
            &schema,
            CsvLimits::default(),
        )
        .unwrap();
        assert_eq!(table.rows[0][0], CsvValue::Text(String::new()));
    }
}
