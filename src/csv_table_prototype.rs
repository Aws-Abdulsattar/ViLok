//! In-memory CSV bridge for the bounded typed table prototype.
//! CSV text is supplied by the caller; this module never accesses files.

use crate::csv_prototype::{
    CsvColumnKind, CsvColumnSpec, CsvLimits, CsvSchema, CsvTable, CsvValue, decode_csv_with_work,
    encode_csv_with_work, spend_work,
};
use crate::table_prototype::{Cell, Column, ColumnKind, Table, TableBudget};

pub fn parse_table(input: &str, schema: Vec<Column>, limits: CsvLimits) -> Result<Table, String> {
    parse_table_with_work(input, schema, limits, &mut 0)
}

pub fn parse_table_with_work(
    input: &str,
    schema: Vec<Column>,
    limits: CsvLimits,
    work: &mut usize,
) -> Result<Table, String> {
    let budget = table_budget(limits);
    let mut table = Table::empty(schema, budget)?;
    let csv_schema = CsvSchema {
        columns: table
            .schema()
            .iter()
            .map(|column| {
                spend_work(work, limits.max_work, column.name.len().max(1))?;
                Ok(CsvColumnSpec {
                    name: column.name.clone(),
                    kind: csv_kind(column.kind),
                })
            })
            .collect::<Result<_, String>>()?,
    };
    let parsed = decode_csv_with_work(input, &csv_schema, limits, work)?;
    let mut rows = Vec::new();
    rows.try_reserve(parsed.rows.len())
        .map_err(|_| "not enough memory to convert CSV rows".to_string())?;
    for row in parsed.rows {
        let mut values = Vec::new();
        values
            .try_reserve(row.len())
            .map_err(|_| "not enough memory to convert CSV cells".to_string())?;
        for value in row {
            spend_work(work, limits.max_work, csv_value_size(&value).max(1))?;
            values.push(table_cell(value));
        }
        rows.push(values);
    }
    table.add_rows_with_work(rows, budget, work)?;
    Ok(table)
}

pub fn format_table(table: &Table, limits: CsvLimits) -> Result<String, String> {
    format_table_with_work(table, limits, &mut 0)
}

pub fn format_table_with_work(
    table: &Table,
    limits: CsvLimits,
    work: &mut usize,
) -> Result<String, String> {
    let budget = table_budget(limits);
    table.validate_for_budget(budget, work)?;
    let schema = CsvSchema {
        columns: table
            .schema()
            .iter()
            .map(|column| {
                spend_work(work, limits.max_work, column.name.len().max(1))?;
                Ok(CsvColumnSpec {
                    name: column.name.clone(),
                    kind: csv_kind(column.kind),
                })
            })
            .collect::<Result<_, String>>()?,
    };
    let mut rows = Vec::new();
    rows.try_reserve(table.rows().len())
        .map_err(|_| "not enough memory to serialize table rows".to_string())?;
    for row in table.rows() {
        let mut values = Vec::new();
        values
            .try_reserve(row.len())
            .map_err(|_| "not enough memory to serialize table cells".to_string())?;
        for cell in row {
            spend_work(work, limits.max_work, cell.byte_size().max(1))?;
            values.push(csv_value(cell));
        }
        rows.push(values);
    }
    encode_csv_with_work(&CsvTable { schema, rows }, limits, work)
}

fn csv_kind(kind: ColumnKind) -> CsvColumnKind {
    match kind {
        ColumnKind::Text => CsvColumnKind::Text,
        ColumnKind::Number => CsvColumnKind::Decimal,
        ColumnKind::Flag => CsvColumnKind::Flag,
    }
}

fn table_cell(value: CsvValue) -> Cell {
    match value {
        CsvValue::Text(value) => Cell::Text(value),
        CsvValue::Decimal(value) => Cell::Number(value),
        CsvValue::Flag(value) => Cell::Flag(value),
    }
}

fn csv_value_size(value: &CsvValue) -> usize {
    match value {
        CsvValue::Text(value) | CsvValue::Decimal(value) => value.len(),
        CsvValue::Flag(_) => 1,
    }
}

fn csv_value(value: &Cell) -> CsvValue {
    match value {
        Cell::Text(value) => CsvValue::Text(value.clone()),
        Cell::Number(value) => CsvValue::Decimal(value.clone()),
        Cell::Flag(value) => CsvValue::Flag(*value),
    }
}

fn table_budget(limits: CsvLimits) -> TableBudget {
    TableBudget {
        max_rows: limits.max_rows,
        max_columns: limits.max_columns,
        max_bytes: limits.max_bytes,
        max_cell_bytes: limits.max_cell_len,
        max_work: limits.max_work,
    }
}
