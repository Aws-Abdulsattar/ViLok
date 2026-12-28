#![forbid(unsafe_code)]

#[path = "../src/integer_math_prototype.rs"]
mod integer_math_prototype;

use integer_math_prototype::{ExactNumber, MathErrorKind, MathLimits, gcd, is_divisible, lcm};

fn int(n: i128) -> ExactNumber {
    ExactNumber {
        unscaled: n,
        scale: 0,
    }
}
fn lim() -> MathLimits {
    MathLimits { max_steps: 256 }
}

#[test]
fn positive_negative_and_zero_cases_match_hand_calculation() {
    assert_eq!(gcd(int(24), int(36), lim()).unwrap(), 12);
    assert_eq!(gcd(int(-24), int(36), lim()).unwrap(), 12);
    assert_eq!(gcd(int(0), int(0), lim()).unwrap(), 0);
    assert_eq!(gcd(int(0), int(-9), lim()).unwrap(), 9);
    assert_eq!(lcm(int(6), int(8), lim()).unwrap(), 24);
    assert_eq!(lcm(int(-6), int(8), lim()).unwrap(), 24);
    assert_eq!(lcm(int(0), int(8), lim()).unwrap(), 0);
    assert!(is_divisible(int(-24), int(6)).unwrap());
    assert!(!is_divisible(int(25), int(6)).unwrap());
}

#[test]
fn preserves_gcd_lcm_invariant_and_normalizes_trailing_zero_decimals() {
    let a = ExactNumber {
        unscaled: 240,
        scale: 1,
    };
    let b = ExactNumber {
        unscaled: 3600,
        scale: 2,
    };
    let g = gcd(a, b, lim()).unwrap();
    let l = lcm(a, b, lim()).unwrap();
    assert_eq!(g * l, 24 * 36);
}

#[test]
fn rejects_fractional_values_and_zero_divisor() {
    assert_eq!(
        gcd(
            ExactNumber {
                unscaled: 25,
                scale: 1
            },
            int(10),
            lim()
        )
        .unwrap_err()
        .kind,
        MathErrorKind::FractionalValue
    );
    assert_eq!(
        is_divisible(int(10), int(0)).unwrap_err().kind,
        MathErrorKind::DivisionByZero
    );
}

#[test]
fn min_int_lcm_overflow_and_step_limit_fail_atomically() {
    let e1 = gcd(int(i128::MIN), int(2), lim()).unwrap_err();
    assert_eq!(e1.kind, MathErrorKind::ArithmeticOverflow);
    assert!(e1.is_uncatchable());
    let e2 = lcm(int(i128::MAX), int(2), lim()).unwrap_err();
    assert_eq!(e2.kind, MathErrorKind::ArithmeticOverflow);
    assert!(e2.is_uncatchable());
    let e3 = gcd(int(144), int(89), MathLimits { max_steps: 2 }).unwrap_err();
    assert_eq!(e3.kind, MathErrorKind::StepLimitExceeded);
    assert!(e3.is_uncatchable());
}
