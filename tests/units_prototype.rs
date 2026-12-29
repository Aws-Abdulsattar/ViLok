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

#[test]
fn converts_and_adds_volume_and_duration_without_rounding() {
    let two_litres = Quantity::new(Decimal::new(2, 0).unwrap(), Unit::Litre);
    assert_eq!(
        two_litres
            .convert_to(Unit::Millilitre)
            .unwrap()
            .value
            .format_canonical(),
        "2000"
    );

    let recipe_volume = two_litres
        .add(Quantity::new(
            Decimal::new(500, 0).unwrap(),
            Unit::Millilitre,
        ))
        .unwrap();
    assert_eq!(recipe_volume.unit, Unit::Litre);
    assert_eq!(recipe_volume.value.format_canonical(), "2.5");

    let time = Quantity::new(Decimal::new(1, 0).unwrap(), Unit::Hour)
        .add(Quantity::new(Decimal::new(30, 0).unwrap(), Unit::Minute))
        .unwrap();
    assert_eq!(time.unit, Unit::Hour);
    assert_eq!(time.value.format_canonical(), "1.5");
    assert_eq!(
        time.convert_to(Unit::Second)
            .unwrap()
            .value
            .format_canonical(),
        "5400"
    );
}

#[test]
fn temperature_conversions_apply_affine_offsets_exactly() {
    let celsius = Quantity::new(Decimal::new(20, 0).unwrap(), Unit::Celsius);
    assert_eq!(
        celsius
            .convert_to(Unit::Fahrenheit)
            .unwrap()
            .value
            .format_canonical(),
        "68"
    );
    assert_eq!(
        Quantity::new(Decimal::new(32, 0).unwrap(), Unit::Fahrenheit)
            .convert_to(Unit::Kelvin)
            .unwrap()
            .value
            .format_canonical(),
        "273.15"
    );
    assert_eq!(
        Quantity::new(Decimal::new(300, 0).unwrap(), Unit::Kelvin)
            .convert_to(Unit::Celsius)
            .unwrap()
            .value
            .format_canonical(),
        "26.85"
    );
    assert!(
        Quantity::new(Decimal::new(33, 0).unwrap(), Unit::Fahrenheit)
            .convert_to(Unit::Celsius)
            .unwrap_err()
            .message
            .contains("no exact decimal")
    );
    assert!(
        celsius
            .add(Quantity::new(Decimal::new(10, 0).unwrap(), Unit::Celsius))
            .unwrap_err()
            .message
            .contains("absolute temperatures")
    );
}

#[test]
fn quantity_subtraction_and_inexact_duration_conversions_are_checked() {
    let difference = Quantity::new(Decimal::new(250, 0).unwrap(), Unit::Centimetre)
        .subtract(Quantity::new(Decimal::new(1, 0).unwrap(), Unit::Metre))
        .unwrap();
    assert_eq!(difference.value.format_canonical(), "150");

    let one_second = Quantity::new(Decimal::new(1, 0).unwrap(), Unit::Second);
    assert!(
        one_second
            .convert_to(Unit::Minute)
            .unwrap_err()
            .message
            .contains("no exact decimal")
    );
    assert_eq!(Unit::parse("litres").unwrap(), Unit::Litre);
    assert!(Unit::parse("fortnight").is_err());
}

#[test]
fn same_unit_conversion_preserves_exact_temperature_values() {
    let exact = Quantity::new(Decimal::new(33, 0).unwrap(), Unit::Fahrenheit);
    assert_eq!(exact.convert_to(Unit::Fahrenheit).unwrap(), exact);
    assert_eq!(
        Quantity::new(Decimal::new(-40, 0).unwrap(), Unit::Celsius)
            .convert_to(Unit::Fahrenheit)
            .unwrap()
            .value
            .format_canonical(),
        "-40"
    );
}

#[test]
fn duration_precision_and_range_boundaries_fail_without_rounding() {
    let one_millisecond = Quantity::new(Decimal::new(1, 0).unwrap(), Unit::Millisecond);
    assert_eq!(
        one_millisecond
            .convert_to(Unit::Second)
            .unwrap()
            .value
            .format_canonical(),
        "0.001"
    );

    let tiny_seconds = Quantity::new(Decimal::new(1, 12).unwrap(), Unit::Second);
    assert!(
        tiny_seconds
            .convert_to(Unit::Minute)
            .unwrap_err()
            .message
            .contains("no exact decimal")
    );

    let maximum_hours = Quantity::new(Decimal::new(i128::MAX, 0).unwrap(), Unit::Hour);
    assert!(
        maximum_hours
            .convert_to(Unit::Millisecond)
            .unwrap_err()
            .message
            .contains("overflows exact decimal range")
    );
    let max_scale_milliseconds = Quantity::new(
        Decimal::new(1, Decimal::MAX_SCALE).unwrap(),
        Unit::Millisecond,
    );
    assert!(
        max_scale_milliseconds
            .convert_to(Unit::Hour)
            .unwrap_err()
            .message
            .contains("exceeds max precision")
    );
}

#[test]
fn exact_area_product_normalizes_before_precision_check() {
    let a = Quantity::new(Decimal::new(25, 7).unwrap(), Unit::Metre);
    let b = Quantity::new(Decimal::new(4, 7).unwrap(), Unit::Metre);
    let area = a.mul_length(b).unwrap();
    assert_eq!(area.unit, Unit::SquareMetre);
    assert_eq!(area.value.format_canonical(), "0.000000000001");
}
