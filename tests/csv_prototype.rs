#![forbid(unsafe_code)]

#[path = "../src/csv_prototype.rs"]
mod csv_prototype;

#[path = "../src/table_prototype.rs"]
mod table_prototype;

#[path = "../src/csv_table_prototype.rs"]
mod csv_table_prototype;

use csv_prototype::CsvLimits;
use csv_table_prototype::{format_table, parse_table};
use table_prototype::{Cell, Column, ColumnKind, Table};

fn expense_schema() -> Vec<Column> {
    vec![
        Column {
            name: "item".into(),
            kind: ColumnKind::Text,
        },
        Column {
            name: "amount".into(),
            kind: ColumnKind::Number,
        },
        Column {
            name: "paid".into(),
            kind: ColumnKind::Flag,
        },
    ]
}

#[test]
fn csv_round_trips_through_the_typed_table_model() {
    let schema = expense_schema();
    let table = parse_table(
        "item,amount,paid\r\n\"Tea, \"\"Masala\"\"\r\nChai\",12.50,true\r\n\"नमस्ते 😊\",0.10,false",
        schema.clone(),
        CsvLimits::default(),
    )
    .unwrap();
    assert_eq!(
        table.cell(1, "item").unwrap(),
        &Cell::Text("Tea, \"Masala\"\nChai".into())
    );
    assert_eq!(
        table.cell(1, "amount").unwrap(),
        &Cell::Number("12.50".into())
    );
    assert_eq!(
        table.cell(2, "item").unwrap(),
        &Cell::Text("नमस्ते 😊".into())
    );

    let encoded = format_table(&table, CsvLimits::default()).unwrap();
    assert_eq!(
        encoded,
        "item,amount,paid\n\"Tea, \"\"Masala\"\"\nChai\",12.50,true\nनमस्ते 😊,0.10,false"
    );
    let decoded = parse_table(&encoded, schema, CsvLimits::default()).unwrap();
    assert_eq!(decoded, table);
}

#[test]
fn typed_table_csv_rejects_schema_type_width_and_limit_errors() {
    let schema = expense_schema();
    assert!(
        parse_table(
            "item,amount,paid\nTea,not-a-number,true",
            schema.clone(),
            CsvLimits::default(),
        )
        .is_err()
    );
    assert!(
        parse_table(
            "item,amount,paid\nTea,2",
            schema.clone(),
            CsvLimits::default(),
        )
        .is_err()
    );
    assert!(
        parse_table(
            "wrong,amount,paid\nTea,2,true",
            schema.clone(),
            CsvLimits::default()
        )
        .is_err()
    );
    assert!(
        parse_table(
            "item,amount,paid\nTea,2,true",
            schema.clone(),
            CsvLimits {
                max_rows: 0,
                ..CsvLimits::default()
            },
        )
        .is_err()
    );
    assert!(
        parse_table(
            "item,amount,paid\nTea,2,true",
            schema,
            CsvLimits {
                max_work: 4,
                ..CsvLimits::default()
            },
        )
        .unwrap_err()
        .contains("work exceeds limit")
    );
}

#[test]
fn empty_typed_tables_serialize_with_their_header() {
    let table = Table::empty(expense_schema(), Default::default()).unwrap();
    assert_eq!(
        format_table(&table, CsvLimits::default()).unwrap(),
        "item,amount,paid"
    );
    let decoded = parse_table("item,amount,paid", expense_schema(), CsvLimits::default()).unwrap();
    assert_eq!(decoded.row_count(), 0);
}
