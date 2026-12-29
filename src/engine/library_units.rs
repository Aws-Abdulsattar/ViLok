//! Approved source adapter for the exact units prototype (#219, PR #239).
//! Quantities are immutable typed values; no host access or floating point.
use super::*;
use crate::units_prototype as model;

const MAX_UNIT_NAME_BYTES: usize = 64;
const OP_WORK: usize = 128;

#[derive(Debug)]
pub(super) struct QuantityValue {
    value: model::Quantity,
    _claim: crate::list::StorageClaim,
}

impl QuantityValue {
    pub(super) fn display(&self, limit: usize, budget: &RunBudget) -> Result<String, Fault> {
        let number = self.value.value.format_canonical();
        let unit = canonical_unit(self.value.unit);
        let bytes = number.len().saturating_add(1).saturating_add(unit.len());
        budget.charge_steps(bytes).map_err(|e| e.to_string())?;
        if bytes > limit {
            return Err("The quantity text exceeds the host's value size limit.".into());
        }
        let mut result = String::new();
        result
            .try_reserve_exact(bytes)
            .map_err(|_| Fault::from("Could not reserve quantity text."))?;
        result.push_str(&number);
        result.push(' ');
        result.push_str(unit);
        Ok(result)
    }
}

fn canonical_unit(unit: model::Unit) -> &'static str {
    use model::Unit::*;
    match unit {
        Millimetre => "mm",
        Centimetre => "cm",
        Metre => "m",
        Kilometre => "km",
        SquareCentimetre => "cm2",
        SquareMetre => "m2",
        SquareKilometre => "km2",
        Gram => "g",
        Kilogram => "kg",
        Tonne => "t",
        Millilitre => "ml",
        Litre => "l",
        CubicCentimetre => "cm3",
        CubicMetre => "m3",
        Millisecond => "ms",
        Second => "s",
        Minute => "min",
        Hour => "h",
        Celsius => "celsius",
        Fahrenheit => "fahrenheit",
        Kelvin => "kelvin",
    }
}

fn dimension_name(dimension: model::Dimension) -> &'static str {
    use model::Dimension::*;
    match dimension {
        Length => "length",
        Area => "area",
        Mass => "mass",
        Volume => "volume",
        Duration => "duration",
        Temperature => "temperature",
    }
}

// Source Numbers are canonical fixed-scale decimals, not floating point. The
// prototype has a narrower 12-place scale but a wider coefficient magnitude.
// Check both boundaries in each direction rather than silently round.
fn into_model(value: Decimal) -> Result<model::Decimal, Fault> {
    if u32::from(value.scale()) > model::Decimal::MAX_SCALE {
        return Err(Fault::skippable(
            "An exact quantity supports at most 12 decimal places.",
        ));
    }
    let source = value.to_string();
    let mut coefficient = 0i128;
    for byte in source.bytes() {
        if byte.is_ascii_digit() {
            coefficient = coefficient
                .checked_mul(10)
                .and_then(|n| n.checked_add(i128::from(byte - b'0')))
                .ok_or_else(|| {
                    Fault::skippable("The quantity magnitude is outside the supported exact range.")
                })?;
        }
    }
    if value.is_negative() {
        coefficient = -coefficient;
    }
    model::Decimal::new(coefficient, u32::from(value.scale())).map_err(model_fault)
}

fn source_number(value: model::Decimal) -> Result<Decimal, Fault> {
    Decimal::parse(&value.format_canonical()).map_err(|_| {
        Fault::skippable("The quantity magnitude is outside the supported exact Number range.")
    })
}

fn model_fault(error: model::UnitError) -> Fault {
    // Model failures are invalid dimensions, non-terminating precision,
    // checked arithmetic overflow or undefined absolute-temperature arithmetic.
    // Work and storage failures are handled separately as noncatchable faults.
    Fault::skippable(error.message)
}

fn parse_unit(text: &str, budget: &RunBudget) -> Result<model::Unit, Fault> {
    budget.charge_steps(text.len()).map_err(|e| e.to_string())?;
    if text.len() > MAX_UNIT_NAME_BYTES {
        return Err("The unit name exceeds its 64-byte limit.".into());
    }
    // Do not echo arbitrary user text in a diagnostic.
    model::Unit::parse(text).map_err(|_| {
        Fault::skippable("Unknown unit. Choose a supported lowercase unit name or abbreviation.")
    })
}

fn retained(value: model::Quantity, budget: &RunBudget) -> Result<Value, Fault> {
    source_number(value.value)?;
    let claim = budget.claim_storage(1, 0).map_err(|e| e.to_string())?;
    Ok(Value::Quantity(Rc::new(QuantityValue {
        value,
        _claim: claim,
    })))
}

fn checked_text(text: &'static str, limit: usize, budget: &RunBudget) -> Result<Value, Fault> {
    budget.charge_steps(text.len()).map_err(|e| e.to_string())?;
    if text.len() > limit {
        return Err("The unit text exceeds the host's value size limit.".into());
    }
    Ok(Value::Text(Rc::from(text)))
}

pub(super) fn signature(name: &str) -> Option<(Vec<Kind>, Kind)> {
    use Kind::{Number, Quantity, Text};
    Some(match name {
        "units.quantity" => (vec![Number, Text], Quantity),
        "units.convert" => (vec![Quantity, Text], Quantity),
        "units.add" | "units.subtract" | "units.area" => (vec![Quantity, Quantity], Quantity),
        "units.scale" => (vec![Quantity, Number], Quantity),
        "units.magnitude" => (vec![Quantity], Number),
        "units.unit" | "units.dimension" => (vec![Quantity], Text),
        _ => return None,
    })
}

pub(super) fn call(
    name: &str,
    args: Vec<Value>,
    value_limit: usize,
    budget: &EvalBudget,
) -> Result<Value, Fault> {
    let Some((expected, _)) = signature(name) else {
        return Err("Unknown units operation.".into());
    };
    if args.len() != expected.len()
        || args
            .iter()
            .zip(expected)
            .any(|(value, kind)| value.kind() != kind)
    {
        return Err("The units operation received the wrong number or kinds of inputs.".into());
    }
    // All model conversions and products have fixed i128 work and at most 12
    // exact decimal expansion steps. Charge a conservative fixed bound before
    // execution, plus UTF-8 bytes scanned by a supplied unit name.
    budget
        .lists
        .charge_steps(OP_WORK)
        .map_err(|e| e.to_string())?;
    match (name, args.as_slice()) {
        ("units.quantity", [Value::Number(value), Value::Text(unit)]) => {
            let unit = parse_unit(unit, &budget.lists)?;
            retained(
                model::Quantity::new(into_model(*value)?, unit),
                &budget.lists,
            )
        }
        ("units.convert", [Value::Quantity(value), Value::Text(unit)]) => {
            let target = parse_unit(unit, &budget.lists)?;
            retained(
                value.value.convert_to(target).map_err(model_fault)?,
                &budget.lists,
            )
        }
        ("units.add", [Value::Quantity(a), Value::Quantity(b)]) => {
            retained(a.value.add(b.value).map_err(model_fault)?, &budget.lists)
        }
        ("units.subtract", [Value::Quantity(a), Value::Quantity(b)]) => retained(
            a.value.subtract(b.value).map_err(model_fault)?,
            &budget.lists,
        ),
        ("units.area", [Value::Quantity(a), Value::Quantity(b)]) => retained(
            a.value.mul_length(b.value).map_err(model_fault)?,
            &budget.lists,
        ),
        ("units.scale", [Value::Quantity(value), Value::Number(scale)]) => {
            if value.value.unit.dimension() == model::Dimension::Temperature {
                return Err(Fault::skippable(
                    "Scaling absolute temperatures is not defined.",
                ));
            }
            let magnitude = source_number(value.value.value)?
                .checked_mul(*scale)
                .map_err(|e| Fault::skippable(e.to_string()))?;
            retained(
                model::Quantity::new(into_model(magnitude)?, value.value.unit),
                &budget.lists,
            )
        }
        ("units.magnitude", [Value::Quantity(value)]) => {
            Ok(Value::Number(source_number(value.value.value)?))
        }
        ("units.unit", [Value::Quantity(value)]) => {
            checked_text(canonical_unit(value.value.unit), value_limit, &budget.lists)
        }
        ("units.dimension", [Value::Quantity(value)]) => checked_text(
            dimension_name(value.value.unit.dimension()),
            value_limit,
            &budget.lists,
        ),
        _ => Err("The checked units call is invalid.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn number(text: &str) -> Value {
        Value::Number(Decimal::parse(text).unwrap())
    }
    fn text(text: &str) -> Value {
        Value::Text(Rc::from(text))
    }
    fn q(value: &str, unit: &str, budget: &EvalBudget) -> Value {
        call(
            "units.quantity",
            vec![number(value), text(unit)],
            4096,
            budget,
        )
        .unwrap()
    }
    fn magnitude(value: Value, budget: &EvalBudget) -> Value {
        call("units.magnitude", vec![value], 4096, budget).unwrap()
    }
    #[test]
    fn exact_units_types_and_canonical_names() {
        let budget = EvalBudget::new(1000);
        let flour = q("500.00", "grams", &budget);
        let converted = call("units.convert", vec![flour, text("kg")], 4096, &budget).unwrap();
        assert_eq!(converted.kind(), Kind::Quantity);
        assert_eq!(magnitude(converted.clone(), &budget), number("0.5"));
        assert_eq!(
            call("units.unit", vec![converted.clone()], 4096, &budget).unwrap(),
            text("kg")
        );
        assert_eq!(
            call("units.dimension", vec![converted], 4096, &budget).unwrap(),
            text("mass")
        );
        let volume = call(
            "units.add",
            vec![q("2", "l", &budget), q("500", "ml", &budget)],
            4096,
            &budget,
        )
        .unwrap();
        assert_eq!(magnitude(volume, &budget), number("2.5"));
        let distance = call(
            "units.subtract",
            vec![q("3", "m", &budget), q("25", "cm", &budget)],
            4096,
            &budget,
        )
        .unwrap();
        assert_eq!(magnitude(distance, &budget), number("2.75"));
        let area = call(
            "units.area",
            vec![q("200", "cm", &budget), q("3", "m", &budget)],
            4096,
            &budget,
        )
        .unwrap();
        assert_eq!(magnitude(area.clone(), &budget), number("6"));
        assert_eq!(
            call("units.unit", vec![area], 4096, &budget).unwrap(),
            text("m2")
        );
    }
    #[test]
    fn affine_temperature_duration_precision_and_range() {
        let budget = EvalBudget::new(1000);
        for (source, from, to, expected) in [
            ("33", "fahrenheit", "fahrenheit", "33"),
            ("32", "fahrenheit", "kelvin", "273.15"),
            ("20", "celsius", "fahrenheit", "68"),
            ("90", "min", "h", "1.5"),
            ("250", "ms", "s", "0.25"),
        ] {
            let converted = call(
                "units.convert",
                vec![q(source, from, &budget), text(to)],
                4096,
                &budget,
            )
            .unwrap();
            assert_eq!(magnitude(converted, &budget), number(expected));
        }
        for (src, from, to) in [
            ("1", "s", "min"),
            ("33", "fahrenheit", "celsius"),
            ("1", "m", "kg"),
            ("9223372036854775807", "km", "m"),
        ] {
            assert!(
                call(
                    "units.convert",
                    vec![q(src, from, &budget), text(to)],
                    4096,
                    &budget
                )
                .unwrap_err()
                .skippable
            );
        }
        assert!(
            call(
                "units.quantity",
                vec![number("0.0000000000001"), text("m")],
                4096,
                &budget
            )
            .unwrap_err()
            .skippable
        );
        assert!(
            call(
                "units.quantity",
                vec![number("2"), text("not a unit")],
                4096,
                &budget
            )
            .unwrap_err()
            .skippable
        );
        for op in ["units.add", "units.subtract", "units.area"] {
            assert!(
                call(
                    op,
                    vec![q("20", "celsius", &budget), q("25", "celsius", &budget)],
                    4096,
                    &budget
                )
                .unwrap_err()
                .skippable
            );
        }
        assert!(
            call(
                "units.scale",
                vec![q("20", "celsius", &budget), number("2")],
                4096,
                &budget
            )
            .unwrap_err()
            .skippable
        );
        let scaled = call(
            "units.scale",
            vec![q("-2.5", "m", &budget), number("0.4")],
            4096,
            &budget,
        )
        .unwrap();
        assert_eq!(magnitude(scaled, &budget), number("-1"));
    }
    #[test]
    fn budget_claim_lifetime_and_output_bounds() {
        let budget = EvalBudget::new(1000);
        let value = q("2.5", "m", &budget);
        assert_eq!(budget.lists.live_elements(), 1);
        let alias = value.clone();
        drop(value);
        assert_eq!(budget.lists.live_elements(), 1);
        let Value::Quantity(quantity) = &alias else {
            panic!("expected quantity");
        };
        assert_eq!(quantity.display(5, &budget.lists).unwrap(), "2.5 m");
        assert!(!quantity.display(4, &budget.lists).unwrap_err().skippable);
        drop(alias);
        assert_eq!(budget.lists.live_elements(), 0);
        assert!(
            !call("units.unit", vec![q("12", "km", &budget)], 1, &budget)
                .unwrap_err()
                .skippable
        );
        assert!(
            !call(
                "units.quantity",
                vec![number("2"), text(&"x".repeat(65))],
                4096,
                &budget
            )
            .unwrap_err()
            .skippable
        );
        assert_eq!(budget.lists.live_elements(), 0);
    }
}
