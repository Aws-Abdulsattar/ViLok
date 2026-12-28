#![forbid(unsafe_code)]

#[path = "../src/stats_prototype.rs"]
mod stats_prototype;

use stats_prototype::{Decimal, StatsErrorKind, StatsLimits, median, mode, percentile, range};

fn d(unscaled: i128, scale: u32) -> Decimal {
    Decimal { unscaled, scale }
}
fn lim() -> StatsLimits {
    StatsLimits {
        max_items: 128,
        max_steps: 2048,
    }
}

#[test]
fn median_odd_even_and_negatives_match_hand_calculation() {
    assert_eq!(
        median(&[d(30, 0), d(10, 0), d(20, 0)], lim()).unwrap(),
        d(20, 0)
    );
    assert_eq!(
        median(&[d(1, 0), d(2, 0), d(3, 0), d(4, 0)], lim()).unwrap(),
        d(25, 1)
    );
    assert_eq!(
        median(&[d(-10, 0), d(-2, 0), d(-6, 0), d(-4, 0)], lim()).unwrap(),
        d(-5, 0)
    );
}

#[test]
fn mode_handles_single_multiple_and_normalized_duplicates() {
    assert_eq!(
        mode(&[d(10, 1), d(100, 2), d(2, 0), d(2, 0), d(3, 0)], lim()).unwrap(),
        vec![d(1, 0), d(2, 0)]
    );
    assert_eq!(
        mode(&[d(5, 0), d(1, 0), d(3, 0)], lim()).unwrap(),
        vec![d(1, 0), d(3, 0), d(5, 0)]
    );
}

#[test]
fn range_and_percentile_match_hand_calculation() {
    let xs = [d(10, 0), d(20, 0), d(30, 0), d(40, 0), d(50, 0)];
    assert_eq!(range(&xs, lim()).unwrap(), d(40, 0));
    assert_eq!(percentile(&xs, 0, lim()).unwrap(), d(10, 0));
    assert_eq!(percentile(&xs, 90, lim()).unwrap(), d(50, 0));
    assert_eq!(percentile(&xs, 50, lim()).unwrap(), d(30, 0));
    assert_eq!(
        percentile(&xs, 101, lim()).unwrap_err().kind,
        StatsErrorKind::InvalidPercentile
    );
}

#[test]
fn enforces_empty_input_overflow_and_host_limits_atomically() {
    assert_eq!(
        median(&[], lim()).unwrap_err().kind,
        StatsErrorKind::EmptyInput
    );
    let ov = range(&[d(i128::MIN, 0), d(i128::MAX, 0)], lim()).unwrap_err();
    assert_eq!(ov.kind, StatsErrorKind::ArithmeticOverflow);
    assert!(ov.is_uncatchable());
    let li = median(
        &[d(1, 0), d(2, 0), d(3, 0)],
        StatsLimits {
            max_items: 2,
            max_steps: 100,
        },
    )
    .unwrap_err();
    assert_eq!(li.kind, StatsErrorKind::ItemLimitExceeded);
    assert!(li.is_uncatchable());
    let ls = median(
        &[d(3, 0), d(2, 0), d(1, 0)],
        StatsLimits {
            max_items: 10,
            max_steps: 1,
        },
    )
    .unwrap_err();
    assert_eq!(ls.kind, StatsErrorKind::StepLimitExceeded);
    assert!(ls.is_uncatchable());
}
