#![forbid(unsafe_code)]

#[path = "../src/resource_accounting_prototype.rs"]
mod resource_accounting_prototype;

use resource_accounting_prototype::{ResourceAccountant, ResourceErrorKind, ResourceLimits};

#[test]
fn tracks_live_bytes_allocations_and_cumulative_work() {
    let mut acc = ResourceAccountant::new(ResourceLimits {
        max_live_bytes: 100,
        max_allocations: 4,
        max_work: 50,
    });

    acc.insert_or_replace("a", 40, 10).unwrap();
    acc.insert_or_replace("b", 30, 5).unwrap();
    assert_eq!(acc.usage().live_bytes, 70);
    assert_eq!(acc.usage().allocations, 2);
    assert_eq!(acc.usage().work, 15);

    // Replacing streams only charges the delta
    acc.insert_or_replace("a", 20, 5).unwrap();
    assert_eq!(acc.usage().live_bytes, 50);
    assert_eq!(acc.usage().allocations, 2);
    assert_eq!(acc.usage().work, 20);
}

#[test]
fn nested_frames_release_live_bytes_and_retain_work() {
    let mut acc = ResourceAccountant::new(ResourceLimits {
        max_live_bytes: 100,
        max_allocations: 4,
        max_work: 50,
    });

    acc.insert_or_replace("root", 30, 5).unwrap();
    acc.push_frame(2).unwrap();
    acc.insert_or_replace("temp", 50, 3).unwrap();
    assert_eq!(acc.usage().live_bytes, 80);
    assert_eq!(acc.usage().allocations, 2);
    assert_eq!(acc.usage().work, 10);

    acc.pop_frame().unwrap();
    assert_eq!(acc.usage().live_bytes, 30);
    assert_eq!(acc.usage().allocations, 1);
    assert_eq!(acc.usage().work, 10);
}

#[test]
fn atomic_rejection_and_uncatchable_exhaustion() {
    let mut acc = ResourceAccountant::new(ResourceLimits {
        max_live_bytes: 50,
        max_allocations: 2,
        max_work: 20,
    });

    acc.insert_or_replace("a", 40, 5).unwrap();
    let before = acc.usage();

    let err_bytes = acc.insert_or_replace("b", 20, 1).unwrap_err();
    assert_eq!(err_bytes.kind, ResourceErrorKind::LiveBytesExhausted);
    assert!(err_bytes.is_uncatchable());
    assert_eq!(acc.usage(), before);

    acc.insert_or_replace("b", 10, 1).unwrap();
    let err_alloc = acc.insert_or_replace("c", 1, 1).unwrap_err();
    assert_eq!(err_alloc.kind, ResourceErrorKind::AllocationsExhausted);
    assert!(err_alloc.is_uncatchable());

    let err_work = acc.charge_work(100).unwrap_err();
    assert_eq!(err_work.kind, ResourceErrorKind::WorkExhausted);
    assert!(err_work.is_uncatchable());

    let err_ov = acc.charge_work(u64::MAX).unwrap_err();
    assert_eq!(err_ov.kind, ResourceErrorKind::ArithmeticOverflow);
    assert!(err_ov.is_uncatchable());

    acc.clear_current_frame();
    assert_eq!(acc.usage().live_bytes, 0);
    assert_eq!(acc.usage().allocations, 0);
}
