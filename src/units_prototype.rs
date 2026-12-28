#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    Length,
    Area,
    Mass,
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
}

impl Unit {
    pub fn dimension(self) -> Dimension {
        match self {
            Unit::Millimetre | Unit::Centimetre | Unit::Metre | Unit::Kilometre => {
                Dimension::Length
            }
            Unit::SquareCentimetre | Unit::SquareMetre | Unit::SquareKilometre => Dimension::Area,
            Unit::Gram | Unit::Kilogram | Unit::Tonne => Dimension::Mass,
        }
    }

    pub fn to_base_pow10(self) -> i32 {
        match self {
            Unit::Millimetre => -3,
            Unit::Centimetre => -2,
            Unit::Metre => 0,
            Unit::Kilometre => 3,
            Unit::SquareCentimetre => -4,
            Unit::SquareMetre => 0,
            Unit::SquareKilometre => 6,
            Unit::Gram => -3,
            Unit::Kilogram => 0,
            Unit::Tonne => 3,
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
        if self.unit.dimension() != target.dimension() {
            return Err(UnitError::new("cross-dimension conversion is not allowed"));
        }
        let delta = self.unit.to_base_pow10() - target.to_base_pow10();
        let value = self.value.shift_pow10(delta)?;
        Ok(Self {
            value,
            unit: target,
        })
    }

    pub fn add(self, other: Self) -> Result<Self, UnitError> {
        if self.unit.dimension() != other.unit.dimension() {
            return Err(UnitError::new("incompatible dimension addition"));
        }
        let other_in_self = other.convert_to(self.unit)?;
        let target_scale = self.value.scale.max(other_in_self.value.scale);
        let a_factor = 10i128
            .checked_pow(target_scale - self.value.scale)
            .ok_or_else(|| UnitError::new("addition scale factor overflow"))?;
        let b_factor = 10i128
            .checked_pow(target_scale - other_in_self.value.scale)
            .ok_or_else(|| UnitError::new("addition scale factor overflow"))?;
        let a_unscaled = self
            .value
            .unscaled
            .checked_mul(a_factor)
            .ok_or_else(|| UnitError::new("addition overflows exact decimal range"))?;
        let b_unscaled = other_in_self
            .value
            .unscaled
            .checked_mul(b_factor)
            .ok_or_else(|| UnitError::new("addition overflows exact decimal range"))?;
        let sum = a_unscaled
            .checked_add(b_unscaled)
            .ok_or_else(|| UnitError::new("addition overflows exact decimal range"))?;
        let value = Decimal::new(sum, target_scale)?;
        Ok(Self {
            value,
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
        let scale = a.value.scale + b.value.scale;
        let value = Decimal::new(prod, scale)?;
        Ok(Self {
            value,
            unit: Unit::SquareMetre,
        })
    }
}
