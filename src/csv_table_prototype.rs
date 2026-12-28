//! In-memory CSV bridge for the bounded typed table prototype.
//! CSV text is supplied by the caller; this module never accesses files.

use crate::csv_prototype::{
    CsvColumnKind, CsvColumnSpec, CsvLimits, CsvSchema, CsvTable, CsvValue, decode_csv, encode_csv,
};
use crate::table_prototype::{Cell, Column, ColumnKind, Table, TableBudget};

pub fn parse_table(input: &str, schema: Vec<Column>, limits: CsvLimits) -> Result<Table, String> {
    let csv_schema = CsvSchema {
        columns: schema
            .iter()
            .map(|column| CsvColumnSpec {
                name: column.name.clone(),
                kind: csv_kind(column.kind),
            })
            .collect(),
    };
    let parsed = decode_csv(input, &csv_schema, limits)?;
    let budget = table_budget(limits);
    let mut table = Table::empty(schema, budget)?;
    for row in parsed.rows {
        let values = row.into_iter().map(table_cell).collect();
        table.add_row(values, budget)?;
    }
    Ok(table)
}

pub fn format_table(table: &Table, limits: CsvLimits) -> Result<String, String> {
    let schema = CsvSchema {
        columns: table
            .schema()
            .iter()
            .map(|column| CsvColumnSpec {
                name: column.name.clone(),
                kind: csv_kind(column.kind),
            })
            .collect(),
    };
    let rows = table
        .rows()
        .iter()
        .map(|row| row.iter().map(csv_value).collect())
        .collect();
    encode_csv(&CsvTable { schema, rows }, limits)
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
    }
}
