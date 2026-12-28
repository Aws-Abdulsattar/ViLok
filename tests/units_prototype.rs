#![forbid(unsafe_code)]

#[path = "../src/units_prototype.rs"]
mod units_prototype;

use units_prototype::{Decimal, Quantity, Unit};

#[test]
fn converts_250_cm_to_exact_2_point_5_metres() {
    let len = Quantity::new(Decimal::new(250, 0).unwrap(), Unit::Centimetre);
    let metres = len.convert_to(Unit::Metre).unwrap();
    assert_eq!(metres.value.format_canonical(), "2.5");
}

#[test]
fn adds_same_dimension_and_multiplies_length_to_area() {
    let m1 = Quantity::new(Decimal::new(1, 0).unwrap(), Unit::Metre);
    let cm5 = Quantity::new(Decimal::new(50, 0).unwrap(), Unit::Centimetre);
    let sum = m1.add(cm5).unwrap();
    assert_eq!(sum.value.format_canonical(), "1.5");

    let area = Quantity::new(Decimal::new(200, 0).unwrap(), Unit::Centimetre)
        .mul_length(Quantity::new(
            Decimal::new(300, 0).unwrap(),
            Unit::Centimetre,
        ))
        .unwrap();
    assert_eq!(area.unit, Unit::SquareMetre);
    assert_eq!(area.value.format_canonical(), "6");
}

#[test]
fn rejects_incompatible_addition_cross_dimension_and_unknown_units() {
    let len = Quantity::new(Decimal::new(10, 0).unwrap(), Unit::Metre);
    let mass = Quantity::new(Decimal::new(5, 0).unwrap(), Unit::Kilogram);
    assert!(len.add(mass).is_err());
    assert!(len.convert_to(Unit::Kilogram).is_err());
    assert!(Unit::parse("lightyears").is_err());
}

#[test]
fn rejects_silent_rounding_and_overflow() {
    let tiny = Quantity::new(Decimal::new(1, 11).unwrap(), Unit::Metre);
    assert!(tiny.convert_to(Unit::Kilometre).is_err());

    let high = Quantity::new(Decimal::new(i128::MAX, 0).unwrap(), Unit::Kilometre);
    assert!(high.convert_to(Unit::Millimetre).is_err());
}

#[test]
fn adds_mixed_scale_exact_decimals() {
    let a = Quantity::new(Decimal::new(12, 1).unwrap(), Unit::Metre);
    let b = Quantity::new(Decimal::new(123, 2).unwrap(), Unit::Metre);
    let sum = a.add(b).unwrap();
    assert_eq!(sum.unit, Unit::Metre);
    assert_eq!(sum.value.format_canonical(), "2.43");
}
