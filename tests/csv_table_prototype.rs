#![forbid(unsafe_code)]

#[path = "../src/csv_prototype.rs"]
mod csv_prototype;
#[path = "../src/csv_table_prototype.rs"]
mod csv_table_prototype;
#[path = "../src/table_prototype.rs"]
mod table_prototype;

use csv_prototype::CsvLimits;
use csv_table_prototype::{format_table, parse_table};
use table_prototype::{Cell, Column, ColumnKind, Table, TableBudget};

fn schema() -> Vec<Column> {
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
fn typed_csv_bridge_round_trips_quoted_unicode_and_exact_values() {
    let input =
        "item,amount,paid\r\n\"Tea, \"\"Masala\"\"\r\nChai\",12.50,true\r\n\"नमस्ते 😊\",0.10,false";
    let table = parse_table(input, schema(), CsvLimits::default()).unwrap();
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
    let serialized = format_table(&table, CsvLimits::default()).unwrap();
    assert_eq!(
        serialized,
        "item,amount,paid\n\"Tea, \"\"Masala\"\"\nChai\",12.50,true\nनमस्ते 😊,0.10,false"
    );
    assert_eq!(
        parse_table(&serialized, schema(), CsvLimits::default()).unwrap(),
        table
    );
}

#[test]
fn bridge_checks_schema_types_rows_and_resource_limits() {
    assert!(
        parse_table(
            "wrong,amount,paid\nTea,1,true",
            schema(),
            CsvLimits::default()
        )
        .is_err()
    );
    assert!(
        parse_table(
            "item,amount,paid\nTea,not-a-number,true",
            schema(),
            CsvLimits::default()
        )
        .is_err()
    );
    assert!(parse_table("item,amount,paid\nTea,1", schema(), CsvLimits::default()).is_err());

    for (limits, source, expected) in [
        (
            CsvLimits {
                max_rows: 0,
                ..CsvLimits::default()
            },
            "item,amount,paid\nTea,1,true",
            "exceeds limit 0",
        ),
        (
            CsvLimits {
                max_columns: 2,
                ..CsvLimits::default()
            },
            "item,amount,paid",
            "column count 3 exceeds limit 2",
        ),
        (
            CsvLimits {
                max_cell_len: 3,
                ..CsvLimits::default()
            },
            "item,amount,paid\nCoffee,1,true",
            "cell length exceeds limit",
        ),
        (
            CsvLimits {
                max_bytes: 8,
                ..CsvLimits::default()
            },
            "item,amount,paid",
            "table size 14 exceeds byte limit 8",
        ),
        (
            CsvLimits {
                max_work: 4,
                ..CsvLimits::default()
            },
            "item,amount,paid\nTea,1,true",
            "work exceeds limit",
        ),
    ] {
        assert!(
            parse_table(source, schema(), limits)
                .unwrap_err()
                .contains(expected),
            "{expected}"
        );
    }
}

#[test]
fn serialization_checks_table_limits_before_copying_cells_and_schema() {
    let mut table = Table::empty(schema(), TableBudget::default()).unwrap();
    table
        .add_row(
            vec![
                Cell::Text("Coffee".into()),
                Cell::Number("1.00".into()),
                Cell::Flag(true),
            ],
            TableBudget::default(),
        )
        .unwrap();

    for (limits, expected) in [
        (
            CsvLimits {
                max_rows: 0,
                ..CsvLimits::default()
            },
            "row count 1 exceeds limit 0",
        ),
        (
            CsvLimits {
                max_cell_len: 3,
                ..CsvLimits::default()
            },
            "cell size 6 exceeds limit 3",
        ),
        (
            CsvLimits {
                max_bytes: 8,
                ..CsvLimits::default()
            },
            "table size",
        ),
        (
            CsvLimits {
                max_work: 4,
                ..CsvLimits::default()
            },
            "work exceeds limit",
        ),
    ] {
        assert!(
            format_table(&table, limits).unwrap_err().contains(expected),
            "{expected}"
        );
    }
}

#[test]
fn terminal_line_ending_is_not_an_empty_record() {
    for ending in ["\n", "\r\n"] {
        let header = format!("item,amount,paid{ending}");
        let empty = parse_table(&header, schema(), CsvLimits::default()).unwrap();
        assert_eq!(empty.row_count(), 0);
        let source = format!("{header}Tea,1,true{ending}");
        let table = parse_table(&source, schema(), CsvLimits::default()).unwrap();
        assert_eq!(table.row_count(), 1);
        assert_eq!(
            format_table(&table, CsvLimits::default()).unwrap(),
            "item,amount,paid\nTea,1,true"
        );
    }
}

#[test]
fn raw_csv_limit_cannot_be_reclassified_as_a_row_width_error() {
    let limits = CsvLimits {
        max_columns: 3,
        max_rows: 1,
        ..Default::default()
    };
    for source in [
        "item,amount,paid,extra",
        "item,amount,paid\nTea,1,true,extra",
        "item,amount,paid\r\nTea,1,true,extra\r\n",
        "item,amount,paid\nTea,1,true\nCoffee,2,false",
    ] {
        let failure = parse_table(source, schema(), limits).unwrap_err();
        assert!(failure.contains("limit"), "{source}: {failure}");
    }
}
