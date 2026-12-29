#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    Length,
    Area,
    Mass,
    Volume,
    Duration,
    Temperature,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Millimetre,
    Centimetre,
    Metre,
    Kilometre,
    SquareCentimetre,
    SquareMetre,
    SquareKilometre,
    Gram,
    Kilogram,
    Tonne,
    Millilitre,
    Litre,
    CubicCentimetre,
    CubicMetre,
    Millisecond,
    Second,
    Minute,
    Hour,
    Celsius,
    Fahrenheit,
    Kelvin,
}

impl Unit {
    pub fn dimension(self) -> Dimension {
        match self {
            Unit::Millimetre | Unit::Centimetre | Unit::Metre | Unit::Kilometre => {
                Dimension::Length
            }
            Unit::SquareCentimetre | Unit::SquareMetre | Unit::SquareKilometre => Dimension::Area,
            Unit::Gram | Unit::Kilogram | Unit::Tonne => Dimension::Mass,
            Unit::Millilitre | Unit::Litre | Unit::CubicCentimetre | Unit::CubicMetre => {
                Dimension::Volume
            }
            Unit::Millisecond | Unit::Second | Unit::Minute | Unit::Hour => Dimension::Duration,
            Unit::Celsius | Unit::Fahrenheit | Unit::Kelvin => Dimension::Temperature,
        }
    }

    fn decimal_power_to_base(self) -> Option<i32> {
        match self {
            Unit::Millimetre | Unit::Gram => Some(-3),
            Unit::Centimetre => Some(-2),
            Unit::Metre | Unit::SquareMetre | Unit::Kilogram | Unit::CubicMetre => Some(0),
            Unit::Kilometre | Unit::Tonne => Some(3),
            Unit::SquareCentimetre => Some(-4),
            Unit::SquareKilometre => Some(6),
            Unit::Millilitre | Unit::CubicCentimetre => Some(-6),
            Unit::Litre => Some(-3),
            Unit::Millisecond => Some(-3),
            Unit::Second
            | Unit::Minute
            | Unit::Hour
            | Unit::Celsius
            | Unit::Fahrenheit
            | Unit::Kelvin => None,
        }
    }

    pub fn parse(name: &str) -> Result<Self, UnitError> {
        match name.trim() {
            "millimetre" | "millimetres" | "mm" => Ok(Unit::Millimetre),
            "centimetre" | "centimetres" | "cm" => Ok(Unit::Centimetre),
            "metre" | "metres" | "m" => Ok(Unit::Metre),
            "kilometre" | "kilometres" | "km" => Ok(Unit::Kilometre),
            "square centimetre" | "square centimetres" | "cm2" => Ok(Unit::SquareCentimetre),
            "square metre" | "square metres" | "m2" => Ok(Unit::SquareMetre),
            "square kilometre" | "square kilometres" | "km2" => Ok(Unit::SquareKilometre),
            "gram" | "grams" | "g" => Ok(Unit::Gram),
            "kilogram" | "kilograms" | "kg" => Ok(Unit::Kilogram),
            "tonne" | "tonnes" | "t" => Ok(Unit::Tonne),
            "millilitre" | "millilitres" | "ml" => Ok(Unit::Millilitre),
            "litre" | "litres" | "l" => Ok(Unit::Litre),
            "cubic centimetre" | "cubic centimetres" | "cm3" => Ok(Unit::CubicCentimetre),
            "cubic metre" | "cubic metres" | "m3" => Ok(Unit::CubicMetre),
            "millisecond" | "milliseconds" | "ms" => Ok(Unit::Millisecond),
            "second" | "seconds" | "s" => Ok(Unit::Second),
            "minute" | "minutes" | "min" => Ok(Unit::Minute),
            "hour" | "hours" | "h" => Ok(Unit::Hour),
            "celsius" | "degree celsius" | "degrees celsius" => Ok(Unit::Celsius),
            "fahrenheit" | "degree fahrenheit" | "degrees fahrenheit" => Ok(Unit::Fahrenheit),
            "kelvin" => Ok(Unit::Kelvin),
            other => Err(UnitError::new(format!("Unknown unit '{other}'"))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitError {
    pub message: String,
}

impl UnitError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal {
    pub unscaled: i128,
    pub scale: u32,
}

impl Decimal {
    pub const MAX_SCALE: u32 = 12;

    pub fn new(unscaled: i128, scale: u32) -> Result<Self, UnitError> {
        if scale > Self::MAX_SCALE {
            return Err(UnitError::new(format!(
                "Decimal scale {scale} exceeds max precision {}",
                Self::MAX_SCALE
            )));
        }
        Ok(Self::normalize(Self { unscaled, scale }))
    }

    fn normalize(mut self) -> Self {
        while self.scale > 0 && self.unscaled % 10 == 0 {
            self.unscaled /= 10;
            self.scale -= 1;
        }
        self
    }

    pub fn shift_pow10(self, pow10: i32) -> Result<Self, UnitError> {
        if pow10 >= 0 {
            let shift = pow10 as u32;
            if self.scale >= shift {
                Ok(Self {
                    unscaled: self.unscaled,
                    scale: self.scale - shift,
                }
                .normalize())
            } else {
                let mul_pow = shift - self.scale;
                let factor = 10i128
                    .checked_pow(mul_pow)
                    .ok_or_else(|| UnitError::new("Conversion factor overflow"))?;
                let unscaled = self.unscaled.checked_mul(factor).ok_or_else(|| {
                    UnitError::new("Conversion result overflows exact decimal range")
                })?;
                Ok(Self { unscaled, scale: 0 }.normalize())
            }
        } else {
            let new_scale = self
                .scale
                .checked_add(-pow10 as u32)
                .ok_or_else(|| UnitError::new("Conversion precision overflow"))?;
            let nrm = Self {
                unscaled: self.unscaled,
                scale: new_scale,
            }
            .normalize();
            if nrm.scale > Self::MAX_SCALE {
                return Err(UnitError::new(
                    "Conversion exceeds max precision without silent rounding",
                ));
            }
            Ok(nrm)
        }
    }

    pub fn format_canonical(self) -> String {
        let d = self.normalize();
        if d.scale == 0 {
            return d.unscaled.to_string();
        }
        let neg = d.unscaled < 0;
        let abs = d.unscaled.unsigned_abs().to_string();
        let sc = d.scale as usize;
        let mut out = String::new();
        if neg {
            out.push('-');
        }
        if abs.len() <= sc {
            out.push_str("0.");
            for _ in 0..(sc - abs.len()) {
                out.push('0');
            }
            out.push_str(&abs);
        } else {
            let split = abs.len() - sc;
            out.push_str(&abs[..split]);
            out.push('.');
            out.push_str(&abs[split..]);
        }
        out
    }

    fn checked_add(self, other: Self) -> Result<Self, UnitError> {
        let target_scale = self.scale.max(other.scale);
        let a_factor = 10i128
            .checked_pow(target_scale - self.scale)
            .ok_or_else(|| UnitError::new("addition scale factor overflow"))?;
        let b_factor = 10i128
            .checked_pow(target_scale - other.scale)
            .ok_or_else(|| UnitError::new("addition scale factor overflow"))?;
        let a_unscaled = self
            .unscaled
            .checked_mul(a_factor)
            .ok_or_else(|| UnitError::new("addition overflows exact decimal range"))?;
        let b_unscaled = other
            .unscaled
            .checked_mul(b_factor)
            .ok_or_else(|| UnitError::new("addition overflows exact decimal range"))?;
        let sum = a_unscaled
            .checked_add(b_unscaled)
            .ok_or_else(|| UnitError::new("addition overflows exact decimal range"))?;
        Self::new(sum, target_scale)
    }

    fn checked_subtract(self, other: Self) -> Result<Self, UnitError> {
        let negative = other
            .unscaled
            .checked_neg()
            .ok_or_else(|| UnitError::new("subtraction overflows exact decimal range"))?;
        self.checked_add(Self::new(negative, other.scale)?)
    }

    fn checked_multiply_integer(self, factor: i128) -> Result<Self, UnitError> {
        let unscaled = self
            .unscaled
            .checked_mul(factor)
            .ok_or_else(|| UnitError::new("multiplication overflows exact decimal range"))?;
        Self::new(unscaled, self.scale)
    }

    fn checked_divide_integer_exact(self, divisor: i128) -> Result<Self, UnitError> {
        if divisor == 0 {
            return Err(UnitError::new("cannot divide by zero"));
        }
        let mut unscaled = self.unscaled;
        let mut scale = self.scale;
        while unscaled % divisor != 0 && scale < Self::MAX_SCALE {
            unscaled = unscaled
                .checked_mul(10)
                .ok_or_else(|| UnitError::new("division overflows exact decimal range"))?;
            scale += 1;
        }
        if unscaled % divisor != 0 {
            return Err(UnitError::new(
                "conversion has no exact decimal result within the precision limit",
            ));
        }
        Self::new(unscaled / divisor, scale)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantity {
    pub value: Decimal,
    pub unit: Unit,
}

impl Quantity {
    pub fn new(value: Decimal, unit: Unit) -> Self {
        Self { value, unit }
    }

    pub fn convert_to(self, target: Unit) -> Result<Self, UnitError> {
        if self.unit == target {
            return Ok(self);
        }
        if self.unit.dimension() != target.dimension() {
            return Err(UnitError::new("cross-dimension conversion is not allowed"));
        }
        let value = match self.unit.dimension() {
            Dimension::Length | Dimension::Area | Dimension::Mass | Dimension::Volume => {
                let source_power = self
                    .unit
                    .decimal_power_to_base()
                    .ok_or_else(|| UnitError::new("unsupported exact conversion"))?;
                let target_power = target
                    .decimal_power_to_base()
                    .ok_or_else(|| UnitError::new("unsupported exact conversion"))?;
                self.value.shift_pow10(source_power - target_power)?
            }
            Dimension::Duration => {
                let seconds = duration_in_seconds(self.value, self.unit)?;
                duration_from_seconds(seconds, target)?
            }
            Dimension::Temperature => {
                let celsius = temperature_in_celsius(self.value, self.unit)?;
                temperature_from_celsius(celsius, target)?
            }
        };
        Ok(Self {
            value,
            unit: target,
        })
    }

    pub fn add(self, other: Self) -> Result<Self, UnitError> {
        if self.unit.dimension() != other.unit.dimension() {
            return Err(UnitError::new("incompatible dimension addition"));
        }
        if self.unit.dimension() == Dimension::Temperature {
            return Err(UnitError::new(
                "adding absolute temperatures is not defined",
            ));
        }
        let other_in_self = other.convert_to(self.unit)?;
        let value = self.value.checked_add(other_in_self.value)?;
        Ok(Self {
            value,
            unit: self.unit,
        })
    }

    pub fn subtract(self, other: Self) -> Result<Self, UnitError> {
        if self.unit.dimension() != other.unit.dimension() {
            return Err(UnitError::new("incompatible dimension subtraction"));
        }
        if self.unit.dimension() == Dimension::Temperature {
            return Err(UnitError::new(
                "subtracting absolute temperatures is not defined",
            ));
        }
        let other_in_self = other.convert_to(self.unit)?;
        Ok(Self {
            value: self.value.checked_subtract(other_in_self.value)?,
            unit: self.unit,
        })
    }

    pub fn mul_length(self, other: Self) -> Result<Self, UnitError> {
        if self.unit.dimension() != Dimension::Length || other.unit.dimension() != Dimension::Length
        {
            return Err(UnitError::new("only length * length produces area"));
        }
        let a = self.convert_to(Unit::Metre)?;
        let b = other.convert_to(Unit::Metre)?;
        let prod = a
            .value
            .unscaled
            .checked_mul(b.value.unscaled)
            .ok_or_else(|| UnitError::new("area multiplication overflow"))?;
        // Both factors already obey MAX_SCALE, so this intermediate has at
        // most 24 places. Normalize trailing zeroes before the result limit.
        // Exact products with canonical scale <= MAX_SCALE must not be
        // rejected just because the intermediate coefficient has extra zeroes.
        let scale = a.value.scale + b.value.scale;
        let normalized = Decimal {
            unscaled: prod,
            scale,
        }
        .normalize();
        let value = Decimal::new(normalized.unscaled, normalized.scale)?;
        Ok(Self {
            value,
            unit: Unit::SquareMetre,
        })
    }
}

fn duration_in_seconds(value: Decimal, unit: Unit) -> Result<Decimal, UnitError> {
    match unit {
        Unit::Millisecond => value.shift_pow10(-3),
        Unit::Second => Ok(value),
        Unit::Minute => value.checked_multiply_integer(60),
        Unit::Hour => value.checked_multiply_integer(3_600),
        _ => Err(UnitError::new("unsupported duration unit")),
    }
}

fn duration_from_seconds(value: Decimal, unit: Unit) -> Result<Decimal, UnitError> {
    match unit {
        Unit::Millisecond => value.shift_pow10(3),
        Unit::Second => Ok(value),
        Unit::Minute => value.checked_divide_integer_exact(60),
        Unit::Hour => value.checked_divide_integer_exact(3_600),
        _ => Err(UnitError::new("unsupported duration unit")),
    }
}

fn temperature_in_celsius(value: Decimal, unit: Unit) -> Result<Decimal, UnitError> {
    match unit {
        Unit::Celsius => Ok(value),
        Unit::Fahrenheit => value
            .checked_subtract(Decimal::new(32, 0)?)?
            .checked_multiply_integer(5)?
            .checked_divide_integer_exact(9),
        Unit::Kelvin => value.checked_subtract(Decimal::new(27_315, 2)?),
        _ => Err(UnitError::new("unsupported temperature unit")),
    }
}

fn temperature_from_celsius(value: Decimal, unit: Unit) -> Result<Decimal, UnitError> {
    match unit {
        Unit::Celsius => Ok(value),
        Unit::Fahrenheit => value
            .checked_multiply_integer(9)?
            .checked_divide_integer_exact(5)?
            .checked_add(Decimal::new(32, 0)?),
        Unit::Kelvin => value.checked_add(Decimal::new(27_315, 2)?),
        _ => Err(UnitError::new("unsupported temperature unit")),
    }
}
