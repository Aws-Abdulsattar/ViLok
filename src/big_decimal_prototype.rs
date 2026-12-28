//! Bounded exact base-ten arithmetic for a candidate BigDecimal type.
//! No dependencies, I/O or unsafe code. Shared by the opt-in source candidate.

use std::{cmp::Ordering, fmt};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub digits: usize,
    pub places: usize,
    pub work: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            digits: 1024,
            places: 1024,
            work: 32_000_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidNumber,
    DigitLimit,
    PrecisionLimit,
    WorkLimit,
    DivisionByZero,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidNumber => "Write a full decimal with digits on both sides of the point.",
            Self::DigitLimit => "This big decimal exceeds the host's digit limit.",
            Self::PrecisionLimit => "This big decimal exceeds the host's decimal place limit.",
            Self::WorkLimit => "This calculation exceeds the host's work limit.",
            Self::DivisionByZero => "You cannot divide by zero.",
        })
    }
}

impl std::error::Error for Error {}

/// Canonical coefficient digits, most significant first; zero is never negative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BigDecimal {
    negative: bool,
    digits: Vec<u8>,
    scale: usize,
}

fn charge(limits: Limits, amount: Option<usize>) -> Result<(), Error> {
    if amount.is_some_and(|n| n <= limits.work) {
        Ok(())
    } else {
        Err(Error::WorkLimit)
    }
}

fn trim_leading(digits: &mut Vec<u8>) {
    let start = digits.iter().position(|&v| v != 0).unwrap_or(digits.len());
    if start == digits.len() {
        digits.clear();
        digits.push(0);
    } else if start > 0 {
        digits.drain(..start);
    }
}

fn cmp_digits(a: &[u8], b: &[u8]) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

fn add_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    let (mut i, mut j) = (a.iter().rev(), b.iter().rev());
    let mut out = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0;
    loop {
        match (i.next(), j.next()) {
            (None, None) => break,
            (x, y) => {
                let sum = x.copied().unwrap_or(0) + y.copied().unwrap_or(0) + carry;
                out.push(sum % 10);
                carry = sum / 10;
            }
        }
    }
    if carry != 0 {
        out.push(carry);
    }
    out.reverse();
    out
}

/// Subtract magnitude b from a; caller must establish a >= b.
fn sub_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0i16;
    let mut right = b.iter().rev();
    for &digit in a.iter().rev() {
        let mut value = i16::from(digit) - i16::from(right.next().copied().unwrap_or(0)) - borrow;
        borrow = if value < 0 {
            value += 10;
            1
        } else {
            0
        };
        out.push(value as u8);
    }
    debug_assert_eq!(borrow, 0);
    out.reverse();
    trim_leading(&mut out);
    out
}

fn mul_digits(a: &[u8], b: &[u8], len: usize) -> Vec<u8> {
    let mut out = vec![0u8; len];
    for i in (0..a.len()).rev() {
        let mut carry = 0u16;
        for j in (0..b.len()).rev() {
            let k = i + j + 1;
            let total = u16::from(a[i]) * u16::from(b[j]) + u16::from(out[k]) + carry;
            out[k] = (total % 10) as u8;
            carry = total / 10;
        }
        out[i] = carry as u8;
    }
    trim_leading(&mut out);
    out
}

fn padded(digits: &[u8], zeros: usize, limits: Limits) -> Result<Vec<u8>, Error> {
    if digits == [0] {
        return Ok(vec![0]);
    }
    let len = digits.len().checked_add(zeros).ok_or(Error::WorkLimit)?;
    charge(limits, Some(len))?;
    let mut out = digits.to_vec();
    out.resize(len, 0);
    Ok(out)
}

impl BigDecimal {
    fn make(
        negative: bool,
        mut digits: Vec<u8>,
        mut scale: usize,
        limits: Limits,
    ) -> Result<Self, Error> {
        trim_leading(&mut digits);
        if digits == [0] {
            scale = 0;
        } else {
            while scale > 0 && digits.last() == Some(&0) {
                digits.pop();
                scale -= 1;
            }
        }
        let value = Self {
            negative: negative && digits != [0],
            digits,
            scale,
        };
        value.check(limits)?;
        Ok(value)
    }

    fn check(&self, limits: Limits) -> Result<(), Error> {
        if self.scale > limits.places {
            return Err(Error::PrecisionLimit);
        }
        // Leading fractional zeros count against the digit budget too.
        if self.digits.len().max(self.scale) > limits.digits || limits.digits == 0 {
            return Err(Error::DigitLimit);
        }
        Ok(())
    }

    /// The existing Number grammar is preserved: -?digits(.digits)? only.
    pub fn parse(raw: &str, limits: Limits) -> Result<Self, Error> {
        charge(limits, Some(raw.len()))?;
        let (negative, raw) = raw.strip_prefix('-').map_or((false, raw), |s| (true, s));
        let (whole, fraction) = match raw.split_once('.') {
            Some((a, b)) if !b.is_empty() => (a, b),
            Some(_) => return Err(Error::InvalidNumber),
            None => (raw, ""),
        };
        if whole.is_empty()
            || !whole
                .bytes()
                .chain(fraction.bytes())
                .all(|b| b.is_ascii_digit())
        {
            return Err(Error::InvalidNumber);
        }
        // Limit input allocation before collecting. Ignore no input silently.
        let count = whole
            .len()
            .checked_add(fraction.len())
            .ok_or(Error::DigitLimit)?;
        if count > limits.digits {
            return Err(Error::DigitLimit);
        }
        if fraction.len() > limits.places {
            return Err(Error::PrecisionLimit);
        }
        let digits = whole
            .bytes()
            .chain(fraction.bytes())
            .map(|b| b - b'0')
            .collect();
        Self::make(negative, digits, fraction.len(), limits)
    }

    /// Length of canonical ASCII display, without formatting or allocating.
    pub fn rendered_bytes(&self) -> usize {
        let unsigned = if self.scale == 0 {
            self.digits.len()
        } else if self.scale >= self.digits.len() {
            self.scale + 2
        } else {
            self.digits.len() + 1
        };
        unsigned + usize::from(self.negative)
    }

    /// Conservative checked work estimates used both for individual operations
    /// and by the interpreter's cumulative budget. Computing a quote allocates nothing.
    pub fn aligned_work(&self, other: &Self) -> Option<usize> {
        let scale = self.scale.max(other.scale);
        let a = self.digits.len().checked_add(scale - self.scale)?;
        let b = other.digits.len().checked_add(scale - other.scale)?;
        a.checked_add(b)?.checked_mul(4)?.checked_add(4)
    }
    pub fn multiplication_work(&self, other: &Self) -> Option<usize> {
        let a = self.digits.len();
        let b = other.digits.len();
        a.checked_mul(b)?.checked_add(a)?.checked_add(b)
    }
    pub fn division_work(&self, other: &Self, places: usize) -> Option<usize> {
        let target = other.scale.checked_add(places)?;
        let a = self
            .digits
            .len()
            .checked_add(target.saturating_sub(self.scale))?;
        let b = other
            .digits
            .len()
            .checked_add(self.scale.saturating_sub(target))?;
        a.checked_add(1)?
            .checked_mul(b.checked_add(1)?)?
            .checked_mul(32)
    }

    fn aligned(&self, other: &Self, limits: Limits) -> Result<(Vec<u8>, Vec<u8>, usize), Error> {
        self.check(limits)?;
        other.check(limits)?;
        let scale = self.scale.max(other.scale);
        charge(limits, self.aligned_work(other))?;
        Ok((
            padded(&self.digits, scale - self.scale, limits)?,
            padded(&other.digits, scale - other.scale, limits)?,
            scale,
        ))
    }

    pub fn checked_cmp(&self, other: &Self, limits: Limits) -> Result<Ordering, Error> {
        let (a, b, _) = self.aligned(other, limits)?;
        Ok(match (self.negative, other.negative) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (true, true) => cmp_digits(&b, &a),
            (false, false) => cmp_digits(&a, &b),
        })
    }

    fn add_with_sign(&self, other: &Self, subtract: bool, limits: Limits) -> Result<Self, Error> {
        let (a, b, scale) = self.aligned(other, limits)?;
        let rhs_negative = other.negative ^ subtract;
        let (negative, digits) = if self.negative == rhs_negative {
            (self.negative, add_digits(&a, &b))
        } else {
            match cmp_digits(&a, &b) {
                Ordering::Less => (rhs_negative, sub_digits(&b, &a)),
                _ => (self.negative, sub_digits(&a, &b)),
            }
        };
        Self::make(negative, digits, scale, limits)
    }

    pub fn checked_add(&self, other: &Self, limits: Limits) -> Result<Self, Error> {
        self.add_with_sign(other, false, limits)
    }

    pub fn checked_sub(&self, other: &Self, limits: Limits) -> Result<Self, Error> {
        self.add_with_sign(other, true, limits)
    }

    pub fn checked_mul(&self, other: &Self, limits: Limits) -> Result<Self, Error> {
        self.check(limits)?;
        other.check(limits)?;
        let len = self
            .digits
            .len()
            .checked_add(other.digits.len())
            .ok_or(Error::WorkLimit)?;
        charge(limits, self.multiplication_work(other))?;
        let scale = self
            .scale
            .checked_add(other.scale)
            .ok_or(Error::PrecisionLimit)?;
        Self::make(
            self.negative ^ other.negative,
            mul_digits(&self.digits, &other.digits, len),
            scale,
            limits,
        )
    }

    /// Division with explicit requested decimal places, rounded to nearest;
    /// ties round away from zero. Never rounds silently in add/sub/multiply.
    pub fn checked_div(&self, other: &Self, places: usize, limits: Limits) -> Result<Self, Error> {
        self.check(limits)?;
        other.check(limits)?;
        if places > limits.places {
            return Err(Error::PrecisionLimit);
        }
        if places > limits.digits {
            return Err(Error::DigitLimit);
        }
        if other.digits == [0] {
            return Err(Error::DivisionByZero);
        }
        let target = other.scale.checked_add(places).ok_or(Error::WorkLimit)?;
        let nz = target.saturating_sub(self.scale);
        let dz = self.scale.saturating_sub(target);
        // Long division subtracts at most nine times for each quotient digit.
        // Charge a conservative bound before creating padded operands.
        charge(limits, self.division_work(other, places))?;
        let numerator = padded(&self.digits, nz, limits)?;
        let denominator = padded(&other.digits, dz, limits)?;
        let mut remainder = vec![0];
        let mut quotient = Vec::with_capacity(numerator.len());
        for digit in numerator {
            if remainder == [0] {
                remainder[0] = digit;
            } else {
                remainder.push(digit);
            }
            trim_leading(&mut remainder);
            let mut q = 0u8;
            while cmp_digits(&remainder, &denominator) != Ordering::Less {
                remainder = sub_digits(&remainder, &denominator);
                q += 1;
            }
            debug_assert!(q <= 9);
            quotient.push(q);
        }
        trim_leading(&mut quotient);
        if cmp_digits(&add_digits(&remainder, &remainder), &denominator) != Ordering::Less {
            quotient = add_digits(&quotient, &[1]);
        }
        Self::make(self.negative ^ other.negative, quotient, places, limits)
    }
}

impl fmt::Display for BigDecimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.negative {
            f.write_str("-")?;
        }
        if self.scale >= self.digits.len() {
            f.write_str("0.")?;
            for _ in 0..(self.scale - self.digits.len()) {
                f.write_str("0")?;
            }
        }
        for (i, &digit) in self.digits.iter().enumerate() {
            if self.scale != 0
                && self.scale < self.digits.len()
                && i == self.digits.len() - self.scale
            {
                f.write_str(".")?;
            }
            write!(f, "{digit}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn n(s: &str) -> BigDecimal {
        BigDecimal::parse(s, Limits::default()).unwrap()
    }

    #[test]
    fn canonical_and_exact() {
        assert_eq!(n("0001.5000"), n("1.5"));
        assert_eq!(n("-0.000"), n("0"));
        assert_eq!(
            n("-0.0000000000000000000001").to_string(),
            "-0.0000000000000000000001"
        );
        for invalid in ["", "-", "+1", "1e3", ".5", "5.", "1.2.3", "1 2", " 1"] {
            assert_eq!(
                BigDecimal::parse(invalid, Limits::default()),
                Err(Error::InvalidNumber)
            );
        }
    }

    #[test]
    fn large_exact_add_sub_and_compare() {
        let l = Limits::default();
        let a =
            n("99999999999999999999999999999999999999999999999999.999999999999999999999999999999");
        let b = n("0.000000000000000000000000000001");
        let c = a.checked_add(&b, l).unwrap();
        assert_eq!(
            c.to_string(),
            "100000000000000000000000000000000000000000000000000"
        );
        assert_eq!(c.checked_sub(&b, l).unwrap(), a);
        assert_eq!(n("-3.25").checked_add(&n("1.5"), l).unwrap(), n("-1.75"));
        assert_eq!(n("1.5").checked_sub(&n("-3.25"), l).unwrap(), n("4.75"));
        assert_eq!(n("1.5").checked_sub(&n("1.5"), l).unwrap(), n("0"));
        assert_eq!(
            n("-0.02").checked_cmp(&n("-0.2"), l).unwrap(),
            Ordering::Greater
        );
        assert_eq!(n("0").checked_cmp(&n("0.0001"), l).unwrap(), Ordering::Less);
    }

    #[test]
    fn exact_multiplication() {
        let l = Limits::default();
        assert_eq!(
            n("99999999999999999999")
                .checked_mul(&n("99999999999999999999"), l)
                .unwrap(),
            n("9999999999999999999800000000000000000001")
        );
        assert_eq!(n("-1.25").checked_mul(&n("0.04"), l).unwrap(), n("-0.05"));
        assert_eq!(n("0").checked_mul(&n("-1.25"), l).unwrap(), n("0"));
    }

    #[test]
    fn division_to_chosen_precision() {
        let l = Limits::default();
        assert_eq!(
            n("1").checked_div(&n("3"), 40, l).unwrap().to_string(),
            "0.3333333333333333333333333333333333333333"
        );
        assert_eq!(n("2").checked_div(&n("3"), 4, l).unwrap(), n("0.6667"));
        assert_eq!(n("-1").checked_div(&n("8"), 2, l).unwrap(), n("-0.13"));
        assert_eq!(n("1").checked_div(&n("8"), 2, l).unwrap(), n("0.13"));
        assert_eq!(n("999.5").checked_div(&n("1"), 0, l).unwrap(), n("1000"));
        assert_eq!(
            n("0.003").checked_div(&n("0.06"), 12, l).unwrap(),
            n("0.05")
        );
        assert_eq!(n("0").checked_div(&n("1"), 5, l).unwrap(), n("0"));
        assert_eq!(
            n("5").checked_div(&n("0"), 20, l),
            Err(Error::DivisionByZero)
        );
    }

    #[test]
    fn host_limits_and_atomicity() {
        let tiny = Limits {
            digits: 4,
            places: 3,
            work: 10_000,
        };
        assert_eq!(BigDecimal::parse("10000", tiny), Err(Error::DigitLimit));
        assert_eq!(
            BigDecimal::parse("0.0001", Limits { digits: 9, ..tiny }),
            Err(Error::PrecisionLimit)
        );
        let a = n("9999");
        assert_eq!(a.checked_add(&n("1"), tiny), Err(Error::DigitLimit));
        assert_eq!(a, n("9999"));
        assert_eq!(
            n("1234").checked_mul(&n("5678"), tiny),
            Err(Error::DigitLimit)
        );
        assert_eq!(
            n("1").checked_div(&n("3"), 4, tiny),
            Err(Error::PrecisionLimit)
        );
        assert_eq!(
            n("1234").checked_mul(&n("5678"), Limits { work: 3, ..tiny }),
            Err(Error::WorkLimit)
        );
        assert_eq!(
            n("1").checked_div(&n("3"), 3, Limits { work: 5, ..tiny }),
            Err(Error::WorkLimit)
        );
    }

    #[test]
    fn arithmetic_matches_small_signed_integer_grid() {
        let l = Limits::default();
        for a in -30i64..=30 {
            for b in -30i64..=30 {
                let x = n(&a.to_string());
                let y = n(&b.to_string());
                assert_eq!(x.checked_add(&y, l).unwrap(), n(&(a + b).to_string()));
                assert_eq!(x.checked_sub(&y, l).unwrap(), n(&(a - b).to_string()));
                assert_eq!(x.checked_mul(&y, l).unwrap(), n(&(a * b).to_string()));
                assert_eq!(x.checked_cmp(&y, l).unwrap(), a.cmp(&b));
            }
        }
    }

    #[test]
    fn configurable_precision_is_not_a_language_wide_limit() {
        let l = Limits {
            digits: 2048,
            places: 2048,
            work: 32_000_000,
        };
        let text = format!("0.{}1", "0".repeat(1499));
        let value = BigDecimal::parse(&text, l).unwrap();
        assert_eq!(value.to_string(), text);
        assert_eq!(
            BigDecimal::parse(&text, Limits::default()),
            Err(Error::DigitLimit)
        );
    }
}
