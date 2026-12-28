#![forbid(unsafe_code)]

#[path = "../src/range_prototype.rs"]
mod range_prototype;

use range_prototype::{BoundKind, BoundedRange, RangeErrorKind, RangeLimits};

fn lim() -> RangeLimits {
    RangeLimits {
        max_range_len: 1_000_000,
        max_steps: 16,
    }
}

#[test]
fn ascending_descending_empty_and_singleton_ranges() {
    let months = BoundedRange::new(1, 12, 1, BoundKind::Inclusive, lim()).unwrap();
    assert_eq!(months.len(), 12);
    assert_eq!(months.item(6, lim()).unwrap(), 6);
    let excl = BoundedRange::new(1, 10, 2, BoundKind::Exclusive, lim()).unwrap();
    assert_eq!(excl.len(), 5);
    assert_eq!(excl.item(5, lim()).unwrap(), 9);
    let desc = BoundedRange::new(10, 2, -2, BoundKind::Inclusive, lim()).unwrap();
    assert_eq!(desc.len(), 5);
    assert_eq!(desc.item(1, lim()).unwrap(), 10);
    assert_eq!(desc.item(5, lim()).unwrap(), 2);
    let empty = BoundedRange::new(5, 1, 1, BoundKind::Inclusive, lim()).unwrap();
    assert!(empty.is_empty());
    let single = BoundedRange::new(7, 7, 3, BoundKind::Inclusive, lim()).unwrap();
    assert_eq!(single.len(), 1);
    assert_eq!(single.item(1, lim()).unwrap(), 7);
}

#[test]
fn zero_step_and_invalid_indices_fail_clearly() {
    assert_eq!(
        BoundedRange::new(1, 5, 0, BoundKind::Inclusive, lim())
            .unwrap_err()
            .kind,
        RangeErrorKind::ZeroStep
    );
    let r = BoundedRange::new(1, 3, 1, BoundKind::Inclusive, lim()).unwrap();
    assert_eq!(
        r.item(0, lim()).unwrap_err().kind,
        RangeErrorKind::IndexOutOfBounds
    );
    assert_eq!(
        r.item(4, lim()).unwrap_err().kind,
        RangeErrorKind::IndexOutOfBounds
    );
}

#[test]
fn constant_space_slicing_preserves_descriptor_semantics() {
    let r = BoundedRange::new(10, 100, 10, BoundKind::Inclusive, lim()).unwrap();
    let s = r.slice(3, 4, lim()).unwrap();
    assert_eq!(s.len(), 4);
    assert_eq!(s.start(), 30);
    assert_eq!(s.stop(), 60);
    assert_eq!(s.step(), 10);
    assert_eq!(s.bound(), BoundKind::Inclusive);
    assert_eq!(s.item(1, lim()).unwrap(), 30);
    assert_eq!(s.item(4, lim()).unwrap(), 60);
    assert_eq!(
        r.slice(8, 5, lim()).unwrap_err().kind,
        RangeErrorKind::InvalidSlice
    );
}

#[test]
fn enforces_length_and_step_limits_atomically() {
    let e1 = BoundedRange::new(i128::MIN, i128::MAX, 1, BoundKind::Inclusive, lim()).unwrap_err();
    assert_eq!(e1.kind, RangeErrorKind::ArithmeticOverflow);
    assert!(e1.is_uncatchable());
    let e2 = BoundedRange::new(
        1,
        5,
        1,
        BoundKind::Inclusive,
        RangeLimits {
            max_range_len: 10,
            max_steps: 0,
        },
    )
    .unwrap_err();
    assert_eq!(e2.kind, RangeErrorKind::StepLimitExceeded);
    assert!(e2.is_uncatchable());
}
