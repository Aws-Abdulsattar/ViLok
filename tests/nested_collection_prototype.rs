#![forbid(unsafe_code)]

#[path = "../src/nested_collection_prototype.rs"]
mod nested_collection_prototype;

use nested_collection_prototype::{
    CollectionError, CollectionValue, ErrorKind, Limits, Value, ValueType,
};
use vilok::decimal::{self, Decimal};

fn number(value: &str) -> Value {
    Value::number(value.parse::<Decimal>().expect("valid test number"))
}

fn numbers(values: &[&str], limits: Limits) -> CollectionValue {
    CollectionValue::new(
        ValueType::number(),
        values.iter().map(|value| number(value)).collect(),
        limits,
    )
    .expect("valid number list")
}

fn nested_type(item_type: ValueType) -> ValueType {
    ValueType::list_of(item_type).expect("type within the hard nesting limit")
}

fn tight_limits() -> Limits {
    Limits {
        max_depth: 4,
        max_items_per_collection: 4,
        max_values: 32,
        max_text_bytes: 32,
        max_work: 32,
    }
}

#[test]
fn typed_empty_collections_retain_type_and_compare_by_type() {
    let numeric = CollectionValue::empty(ValueType::number(), tight_limits()).unwrap();
    let same_numeric = CollectionValue::empty(ValueType::number(), Limits::default()).unwrap();
    let text = CollectionValue::empty(ValueType::text(), tight_limits()).unwrap();

    assert!(numeric.is_empty());
    assert_eq!(numeric.value_type_name(), "list of numbers");
    assert_eq!(numeric.item_type(), &ValueType::number());
    assert_eq!(numeric, same_numeric);
    assert_ne!(numeric, text);
}

#[test]
fn yes_no_values_have_a_distinct_recursive_type() {
    let flags = CollectionValue::new(
        ValueType::boolean(),
        vec![Value::boolean(true), Value::boolean(false)],
        tight_limits(),
    )
    .unwrap();
    assert_eq!(flags.value_type_name(), "list of yes/no values");

    let mismatch =
        CollectionValue::new(ValueType::boolean(), vec![number("1")], tight_limits()).unwrap_err();
    assert_eq!(mismatch.kind(), ErrorKind::TypeMismatch);
    assert!(mismatch.to_string().contains("Expected yes/no value"));
}

#[test]
fn nested_values_preserve_order_duplicates_and_structural_equality() {
    let first = numbers(&["1.00", "1"], tight_limits());
    let second = numbers(&["2"], tight_limits());
    let rows = CollectionValue::new(
        nested_type(ValueType::number()),
        vec![Value::collection(first), Value::collection(second)],
        tight_limits(),
    )
    .unwrap();

    let matching_rows = CollectionValue::new(
        nested_type(ValueType::number()),
        vec![
            Value::collection(numbers(&["1", "1.0"], tight_limits())),
            Value::collection(numbers(&["2.00"], tight_limits())),
        ],
        tight_limits(),
    )
    .unwrap();
    let reordered_rows = CollectionValue::new(
        nested_type(ValueType::number()),
        vec![
            Value::collection(numbers(&["2"], tight_limits())),
            Value::collection(numbers(&["1", "1"], tight_limits())),
        ],
        tight_limits(),
    )
    .unwrap();

    assert_eq!(rows.value_type_name(), "list of list of numbers");
    assert_eq!(rows, matching_rows);
    assert_ne!(rows, reordered_rows);
    assert_eq!(rows.items().len(), 2);
    assert_eq!(
        rows.items()[0]
            .collection_ref()
            .expect("nested collection")
            .len(),
        2
    );
}

#[test]
fn nested_empty_collection_keeps_its_declared_depth_and_type() {
    let empty_row = CollectionValue::empty(ValueType::number(), tight_limits()).unwrap();
    let matrix = CollectionValue::new(
        nested_type(ValueType::number()),
        vec![Value::collection(empty_row)],
        tight_limits(),
    )
    .unwrap();

    assert_eq!(matrix.value_type_name(), "list of list of numbers");
    assert_eq!(
        matrix.items()[0]
            .collection_ref()
            .expect("nested empty collection")
            .value_type_name(),
        "list of numbers"
    );
}

#[test]
fn wrong_nested_kind_has_a_pathful_non_resource_diagnostic() {
    let wrong = CollectionValue::new(
        ValueType::text(),
        vec![Value::text("not a number")],
        tight_limits(),
    )
    .unwrap();
    let error = CollectionValue::new(
        nested_type(ValueType::number()),
        vec![Value::collection(wrong)],
        tight_limits(),
    )
    .unwrap_err();

    assert_eq!(error.kind(), ErrorKind::TypeMismatch);
    assert!(!error.is_resource_limit());
    assert_eq!(
        error.to_string(),
        "At item 1: Expected list of numbers, but found list of text."
    );
}

#[test]
fn depth_limit_counts_typed_empty_levels_and_cannot_be_raised_by_host() {
    let expected = nested_type(nested_type(ValueType::number()));
    let error = CollectionValue::empty(
        expected,
        Limits {
            max_depth: 2,
            ..tight_limits()
        },
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NestingLimit);
    assert!(error.is_resource_limit());

    let mut too_deep_type = ValueType::number();
    for _ in 0..16 {
        too_deep_type = nested_type(too_deep_type);
    }
    let error = CollectionValue::empty(
        too_deep_type,
        Limits {
            max_depth: usize::MAX,
            ..tight_limits()
        },
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NestingLimit);
}

#[test]
fn aggregate_item_value_text_and_work_limits_are_checked() {
    let item_error = CollectionValue::new(
        ValueType::number(),
        vec![number("1"), number("2")],
        Limits {
            max_items_per_collection: 1,
            ..tight_limits()
        },
    )
    .unwrap_err();
    assert_eq!(item_error.kind(), ErrorKind::ItemLimit);

    let value_error = CollectionValue::new(
        ValueType::number(),
        vec![number("1"), number("2")],
        Limits {
            max_values: 2,
            ..tight_limits()
        },
    )
    .unwrap_err();
    assert_eq!(value_error.kind(), ErrorKind::ValueLimit);

    let text_error = CollectionValue::new(
        ValueType::text(),
        vec![Value::text("é")],
        Limits {
            max_text_bytes: 1,
            ..tight_limits()
        },
    )
    .unwrap_err();
    assert_eq!(text_error.kind(), ErrorKind::TextLimit);
    assert!(text_error.to_string().contains("item 1"));

    let work_error = CollectionValue::new(
        ValueType::number(),
        vec![number("1"), number("2")],
        Limits {
            max_work: 2,
            ..tight_limits()
        },
    )
    .unwrap_err();
    assert_eq!(work_error.kind(), ErrorKind::WorkLimit);
}

#[test]
fn every_nested_item_counts_toward_the_aggregate_value_and_byte_limits() {
    let first =
        CollectionValue::new(ValueType::text(), vec![Value::text("é")], tight_limits()).unwrap();
    let second =
        CollectionValue::new(ValueType::text(), vec![Value::text("x")], tight_limits()).unwrap();
    let error = CollectionValue::new(
        nested_type(ValueType::text()),
        vec![Value::collection(first), Value::collection(second)],
        Limits {
            max_text_bytes: 2,
            ..tight_limits()
        },
    )
    .unwrap_err();

    assert_eq!(error.kind(), ErrorKind::TextLimit);
    assert!(error.to_string().contains("nested item 1"));
}

#[test]
fn nested_collection_nodes_count_toward_the_whole_tree_limit() {
    let first = numbers(&["1"], tight_limits());
    let second = numbers(&["2"], tight_limits());
    let error = CollectionValue::new(
        nested_type(ValueType::number()),
        vec![Value::collection(first), Value::collection(second)],
        Limits {
            max_values: 4,
            ..tight_limits()
        },
    )
    .unwrap_err();

    assert_eq!(error.kind(), ErrorKind::ValueLimit);
    assert!(error.to_string().contains("nested item 1"));
}

#[test]
fn a_collection_cannot_be_mutated_through_its_read_only_accessors() {
    let value = numbers(&["3", "5"], tight_limits());
    assert_eq!(value.items().len(), 2);
    assert_eq!(
        value.items()[0],
        number("3"),
        "collection values are immutable after construction"
    );
}

#[test]
fn resource_limit_errors_are_separate_from_type_errors() {
    let mismatch: CollectionError =
        CollectionValue::new(ValueType::text(), vec![number("3")], tight_limits()).unwrap_err();
    let exhausted = CollectionValue::empty(
        ValueType::number(),
        Limits {
            max_values: 0,
            ..tight_limits()
        },
    )
    .unwrap_err();

    assert!(!mismatch.is_resource_limit());
    assert!(exhausted.is_resource_limit());
}

#[test]
fn scalar_projection_and_consuming_root_preserve_ownership() {
    use nested_collection_prototype::ScalarRef;
    let tree = Value::collection(numbers(&["1.25"], Limits::default()));
    assert!(tree.scalar_ref().is_none());
    let owned = tree.into_collection().unwrap();
    assert_eq!(
        owned.items()[0].scalar_ref(),
        Some(ScalarRef::Number("1.25".parse().unwrap()))
    );
}
