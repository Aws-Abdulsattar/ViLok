#![forbid(unsafe_code)]

#[path = "../src/big_decimal_prototype.rs"]
mod big_decimal_prototype;

use big_decimal_prototype::{BigDecimal, Limits};
use vilok::decimal::Decimal;

#[test]
fn ordinary_number_and_big_decimal_agree_on_shared_exact_values() {
    let limits = Limits::default();
    for (left, right) in [
        ("1.50", "0.125"),
        ("-15.25", "3.5"),
        ("0.000000000000000001", "1"),
        ("999999.99", "0.01"),
    ] {
        let a = Decimal::parse(left).unwrap();
        let b = Decimal::parse(right).unwrap();
        let big_a = BigDecimal::parse(left, limits).unwrap();
        let big_b = BigDecimal::parse(right, limits).unwrap();
        assert_eq!(big_a.rendered_bytes(), big_a.to_string().len());
        assert_eq!(
            a.checked_add(b).unwrap().to_string(),
            big_a.checked_add(&big_b, limits).unwrap().to_string()
        );
        assert_eq!(
            a.checked_sub(b).unwrap().to_string(),
            big_a.checked_sub(&big_b, limits).unwrap().to_string()
        );
        assert_eq!(
            a.checked_mul(b).unwrap().to_string(),
            big_a.checked_mul(&big_b, limits).unwrap().to_string()
        );
    }
}

#[test]
fn high_precision_does_not_expand_ordinary_number_implicitly() {
    let limits = Limits::default();
    for source in [
        "9223372036854775808",
        "-9223372036854775809",
        "0.000000000000000000001",
    ] {
        assert!(Decimal::parse(source).is_err());
        assert_eq!(
            BigDecimal::parse(source, limits).unwrap().to_string(),
            source
        );
    }
    assert!(Decimal::parse("+1").is_err());
    assert!(BigDecimal::parse("+1", limits).is_err());
}
