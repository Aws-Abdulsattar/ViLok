#![forbid(unsafe_code)]

#[path = "../src/format_prototype.rs"]
mod format_prototype;

use format_prototype::{ExactDecimal, FormatValue, format_bounded};

#[test]
fn formats_exact_decimal_unicode_and_repeated_placeholders() {
    let bindings = [
        ("item", FormatValue::Text("Café ☕".to_string())),
        (
            "total",
            FormatValue::Decimal(ExactDecimal {
                unscaled: 12345,
                scale: 2,
            }),
        ),
        ("ok", FormatValue::Flag(true)),
    ];
    let out = format_bounded("{item}: {total} (again: {total}, ok={ok})", &bindings, 128)
        .expect("valid format");
    assert_eq!(out, "Café ☕: 123.45 (again: 123.45, ok=yes)");
}

#[test]
fn handles_escaped_braces_and_no_rescan() {
    let bindings = [("payload", FormatValue::Text("{total}".to_string()))];
    let out = format_bounded("{{literal}} => {payload}", &bindings, 64).expect("valid format");
    assert_eq!(out, "{literal} => {total}");
}

#[test]
fn rejects_missing_extra_and_duplicate_bindings() {
    let err_missing = format_bounded("Total: {total}", &[], 64).unwrap_err();
    assert!(err_missing.message.contains("Missing binding"));

    let extra = [
        ("total", FormatValue::Flag(false)),
        ("unused", FormatValue::Text("x".to_string())),
    ];
    let err_extra = format_bounded("Total: {total}", &extra, 64).unwrap_err();
    assert!(err_extra.message.contains("Unused extra binding"));

    let dup = [
        ("total", FormatValue::Flag(false)),
        ("total", FormatValue::Flag(true)),
    ];
    let err_dup = format_bounded("Total: {total}", &dup, 64).unwrap_err();
    assert!(err_dup.message.contains("Duplicate binding"));
}

#[test]
fn rejects_malformed_braces_uppercase_names_and_collections() {
    assert!(format_bounded("bad {Total}", &[], 64).is_err());
    assert!(format_bounded("bad {}", &[], 64).is_err());
    assert!(format_bounded("bad {123}", &[], 64).is_err());
    assert!(format_bounded("bad {unclosed", &[], 64).is_err());
    assert!(format_bounded("bad unmatched}", &[], 64).is_err());

    let col = [("items", FormatValue::Collection)];
    let err = format_bounded("Items: {items}", &col, 64).unwrap_err();
    assert!(err.message.contains("collections"));
}

#[test]
fn enforces_output_budget_before_allocation() {
    let bindings = [("text", FormatValue::Text("0123456789".to_string()))];
    let err = format_bounded("val={text}", &bindings, 10).unwrap_err();
    assert!(err.message.contains("exceeds output budget"));
}

#[test]
fn rejects_template_and_binding_limits() {
    let big_template = "a".repeat(format_prototype::MAX_TEMPLATE_BYTES + 1);
    assert!(
        format_bounded(&big_template, &[], 8192)
            .unwrap_err()
            .message
            .contains("Template exceeds maximum byte limit")
    );

    let err_scale = ExactDecimal::new(1, format_prototype::MAX_DECIMAL_SCALE + 1).unwrap_err();
    assert!(
        err_scale
            .message
            .contains("exceeds maximum supported scale")
    );

    let too_long = [("text", FormatValue::Text("a".repeat(100)))];
    assert!(
        format_bounded("{text}", &too_long, 16)
            .unwrap_err()
            .message
            .contains("exceeds output budget")
    );
}
