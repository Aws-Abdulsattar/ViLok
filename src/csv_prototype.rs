//! Isolated, safe-Rust bounded CSV text codec prototype.
//! Zero external dependencies, zero unsafe, no I/O, no new public syntax.

pub const MAX_CSV_BYTES: usize = 65_536;
pub const MAX_CSV_ROWS: usize = 512;
pub const MAX_CSV_COLUMNS: usize = 32;
pub const MAX_CELL_LEN: usize = 1_024;
pub const MAX_CSV_WORK: usize = 1_000_000;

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
    pub max_work: usize,
}

impl Default for CsvLimits {
    fn default() -> Self {
        Self {
            max_bytes: MAX_CSV_BYTES,
            max_rows: MAX_CSV_ROWS,
            max_columns: MAX_CSV_COLUMNS,
            max_cell_len: MAX_CELL_LEN,
            max_work: MAX_CSV_WORK,
        }
    }
}

pub fn decode_csv(input: &str, schema: &CsvSchema, limits: CsvLimits) -> Result<CsvTable, String> {
    decode_csv_with_work(input, schema, limits, &mut 0)
}

pub fn decode_csv_with_work(
    input: &str,
    schema: &CsvSchema,
    limits: CsvLimits,
    work: &mut usize,
) -> Result<CsvTable, String> {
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
    let raw_rows = parse_raw_rows(input, limits, work)?;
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
        spend_work(
            work,
            limits.max_work,
            got.len().saturating_add(spec.name.len()),
        )?;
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
            spend_work(work, limits.max_work, cell.len().max(1))?;
            let col_num = c_idx + 1;
            let val = convert_cell(cell, spec.kind, row_num, col_num)?;
            parsed.push(val);
        }
        rows.push(parsed);
    }
    for column in &schema.columns {
        spend_work(work, limits.max_work, column.name.len().max(1))?;
    }
    Ok(CsvTable {
        schema: schema.clone(),
        rows,
    })
}

pub fn encode_csv(table: &CsvTable, limits: CsvLimits) -> Result<String, String> {
    encode_csv_with_work(table, limits, &mut 0)
}

pub fn encode_csv_with_work(
    table: &CsvTable,
    limits: CsvLimits,
    work: &mut usize,
) -> Result<String, String> {
    if table.schema.columns.is_empty() || table.schema.columns.len() > limits.max_columns {
        return Err(format!(
            "schema column count {} is outside 1..={}",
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
            push_checked(&mut out, ',', limits.max_bytes, work, limits.max_work)?;
        }
        append_escaped_field(&mut out, &col.name, limits, work)?;
    }
    for row in &table.rows {
        if row.len() != table.schema.columns.len() {
            return Err("row length does not match schema column count".to_string());
        }
        spend_work(work, limits.max_work, 1)?;
        push_checked(&mut out, '\n', limits.max_bytes, work, limits.max_work)?;
        for (i, val) in row.iter().enumerate() {
            if i > 0 {
                push_checked(&mut out, ',', limits.max_bytes, work, limits.max_work)?;
            }
            let text = match val {
                CsvValue::Text(s) => s.as_str(),
                CsvValue::Decimal(d) => d.as_str(),
                CsvValue::Flag(true) => "true",
                CsvValue::Flag(false) => "false",
            };
            append_escaped_field(&mut out, text, limits, work)?;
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

fn push_checked(
    out: &mut String,
    ch: char,
    max_bytes: usize,
    work: &mut usize,
    max_work: usize,
) -> Result<(), String> {
    spend_work(work, max_work, 1)?;
    if out
        .len()
        .checked_add(ch.len_utf8())
        .is_none_or(|size| size > max_bytes)
    {
        return Err(format!(
            "csv output exceeds max bytes limit ({})",
            max_bytes
        ));
    }
    out.try_reserve(ch.len_utf8())
        .map_err(|_| "not enough memory to format CSV text".to_string())?;
    out.push(ch);
    Ok(())
}

fn append_escaped_field(
    out: &mut String,
    field: &str,
    limits: CsvLimits,
    work: &mut usize,
) -> Result<(), String> {
    if field.len() > limits.max_cell_len {
        return Err(format!(
            "csv cell length {} exceeds limit {}",
            field.len(),
            limits.max_cell_len
        ));
    }
    spend_work(work, limits.max_work, field.chars().count())?;
    let needs_quote = field
        .bytes()
        .any(|b| b == b',' || b == b'"' || b == b'\n' || b == b'\r');
    if !needs_quote {
        if out
            .len()
            .checked_add(field.len())
            .is_none_or(|size| size > limits.max_bytes)
        {
            return Err(format!(
                "csv output exceeds max bytes limit ({})",
                limits.max_bytes
            ));
        }
        out.try_reserve(field.len())
            .map_err(|_| "not enough memory to format CSV field".to_string())?;
        out.push_str(field);
        return Ok(());
    }
    push_checked(out, '"', limits.max_bytes, work, limits.max_work)?;
    for ch in field.chars() {
        if ch == '"' {
            push_checked(out, '"', limits.max_bytes, work, limits.max_work)?;
            push_checked(out, '"', limits.max_bytes, work, limits.max_work)?;
        } else {
            push_checked(out, ch, limits.max_bytes, work, limits.max_work)?;
        }
    }
    push_checked(out, '"', limits.max_bytes, work, limits.max_work)
}

fn parse_raw_rows(
    input: &str,
    limits: CsvLimits,
    work: &mut usize,
) -> Result<Vec<Vec<String>>, String> {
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
        spend_work(work, limits.max_work, 1)?;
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

        if after_closing_quote
            && ch != ','
            && ch != '\n'
            && !(ch == '\r' && bytes.get(i + 1) == Some(&b'\n'))
        {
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
                // A separator requires another field after the current one.
                // Reject it before retaining a field beyond the column budget.
                if row.len().saturating_add(1) >= limits.max_columns {
                    return Err(format!(
                        "row {}: column count exceeds limit {}",
                        line_num, limits.max_columns
                    ));
                }
                row.try_reserve(1)
                    .map_err(|_| "not enough memory to parse CSV fields".to_string())?;
                row.push(std::mem::take(&mut cell));
                field_started = false;
                after_closing_quote = false;
                i += step;
            }
            '\r' if bytes.get(i + 1) == Some(&b'\n') => {
                finish_raw_row(
                    &mut rows,
                    &mut row,
                    std::mem::take(&mut cell),
                    line_num,
                    limits,
                )?;
                line_num += 1;
                field_started = false;
                after_closing_quote = false;
                i += 2;
            }
            '\n' => {
                finish_raw_row(
                    &mut rows,
                    &mut row,
                    std::mem::take(&mut cell),
                    line_num,
                    limits,
                )?;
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

    // A final record separator terminates the preceding row; it does not add a row.
    if !row.is_empty() || !cell.is_empty() || field_started {
        finish_raw_row(&mut rows, &mut row, cell, line_num, limits)?;
    }

    Ok(rows)
}

fn finish_raw_row(
    rows: &mut Vec<Vec<String>>,
    row: &mut Vec<String>,
    cell: String,
    line: usize,
    limits: CsvLimits,
) -> Result<(), String> {
    if row.len() >= limits.max_columns {
        return Err(format!(
            "row {line}: column count exceeds limit {}",
            limits.max_columns
        ));
    }
    if rows.len() >= limits.max_rows.saturating_add(1) {
        return Err(format!("csv row count exceeds limit {}", limits.max_rows));
    }
    row.try_reserve(1)
        .map_err(|_| "not enough memory to parse CSV fields".to_string())?;
    rows.try_reserve(1)
        .map_err(|_| "not enough memory to parse CSV rows".to_string())?;
    row.push(cell);
    rows.push(std::mem::take(row));
    Ok(())
}

pub(crate) fn spend_work(work: &mut usize, max_work: usize, amount: usize) -> Result<(), String> {
    *work = work
        .checked_add(amount)
        .ok_or_else(|| "csv work counter overflow".to_string())?;
    if *work > max_work {
        return Err(format!("csv work exceeds limit {max_work}"));
    }
    Ok(())
}

fn push_cell(
    cell: &mut String,
    ch: char,
    max_len: usize,
    row_num: usize,
    col_num: usize,
) -> Result<(), String> {
    if cell
        .len()
        .checked_add(ch.len_utf8())
        .is_none_or(|size| size > max_len)
    {
        return Err(format!(
            "row {}, col {}: cell length exceeds limit {}",
            row_num, col_num, max_len
        ));
    }
    cell.try_reserve(ch.len_utf8())
        .map_err(|_| "not enough memory to parse CSV cell".to_string())?;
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
        let input = "item,amount,paid\r\n\"Tea, \"\"Masala\"\"\r\nChai\",12.50,true\r\n\"नमस्ते 😊\",0.10,false\r\n\"=SUM(A1:A2)\",-99.95,true";
        let schema = expense_schema();
        let table = decode_csv(input, &schema, CsvLimits::default()).unwrap();
        assert_eq!(table.rows.len(), 3);
        assert_eq!(
            table.rows[0][0],
            CsvValue::Text("Tea, \"Masala\"\nChai".to_string())
        );
        assert_eq!(table.rows[0][1], CsvValue::Decimal("12.50".to_string()));
        assert_eq!(table.rows[1][0], CsvValue::Text("नमस्ते 😊".to_string()));
        assert_eq!(table.rows[2][0], CsvValue::Text("=SUM(A1:A2)".to_string()));
        let exported = encode_csv(&table, CsvLimits::default()).unwrap();
        assert_eq!(
            exported,
            "item,amount,paid\n\"Tea, \"\"Masala\"\"\nChai\",12.50,true\nनमस्ते 😊,0.10,false\n=SUM(A1:A2),-99.95,true"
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
        assert!(
            decode_csv(
                "item,amount,paid\n\"Rent\"\r,100,true",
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

    #[test]
    fn enforces_work_and_output_cell_limits() {
        let schema = expense_schema();
        let tight_work = CsvLimits {
            max_work: 4,
            ..CsvLimits::default()
        };
        assert!(
            decode_csv("item,amount,paid\nTea,1,true", &schema, tight_work)
                .unwrap_err()
                .contains("csv work exceeds limit")
        );

        let table = decode_csv(
            "item,amount,paid\nTea,1,true",
            &schema,
            CsvLimits::default(),
        )
        .unwrap();
        let tight_cell = CsvLimits {
            max_cell_len: 3,
            ..CsvLimits::default()
        };
        assert!(
            encode_csv(&table, tight_cell)
                .unwrap_err()
                .contains("csv cell length")
        );
        assert!(
            encode_csv(
                &table,
                CsvLimits {
                    max_work: 4,
                    ..CsvLimits::default()
                }
            )
            .unwrap_err()
            .contains("csv work exceeds limit")
        );
        assert!(
            encode_csv(
                &table,
                CsvLimits {
                    max_bytes: 8,
                    ..CsvLimits::default()
                }
            )
            .unwrap_err()
            .contains("csv output exceeds max bytes limit")
        );
    }
}
