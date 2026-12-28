#![forbid(unsafe_code)]

#[path = "../src/time_prototype.rs"]
mod time_prototype;

use time_prototype::{
    OffsetDateTime, TimeErrorKind, TimeLimits, TimeOfDay, UtcOffset, hours_to_seconds,
};

fn default_limits() -> TimeLimits {
    TimeLimits {
        min_epoch_day: -10_000,
        max_epoch_day: 100_000,
    }
}

#[test]
fn forward_and_backward_midnight_rollover_match_hand_calculation() {
    let utc = UtcOffset::from_minutes(0).unwrap();
    let start = OffsetDateTime::new(
        20_000,
        TimeOfDay::from_hms(23, 45, 0).unwrap(),
        utc,
        default_limits(),
    )
    .unwrap();
    let finish = start.add_minutes(30, default_limits()).unwrap();
    assert_eq!(finish.epoch_day, 20_001);
    assert_eq!(finish.time.format_hhmmss(), "00:15:00");
    let back = finish.add_minutes(-30, default_limits()).unwrap();
    assert_eq!(back, start);
    let (t, carry) = start
        .time
        .add_seconds(hours_to_seconds(2).unwrap())
        .unwrap();
    assert_eq!(carry, 1);
    assert_eq!(t.format_hhmmss(), "01:45:00");
}

#[test]
fn converts_explicit_offsets_with_date_rollover() {
    let utc = UtcOffset::from_minutes(0).unwrap();
    let ist = UtcOffset::from_minutes(5 * 60 + 30).unwrap();
    let est = UtcOffset::from_minutes(-5 * 60).unwrap();
    let dt_utc = OffsetDateTime::new(
        20_000,
        TimeOfDay::from_hms(20, 0, 0).unwrap(),
        utc,
        default_limits(),
    )
    .unwrap();
    let dt_ist = dt_utc.convert_offset(ist, default_limits()).unwrap();
    assert_eq!(dt_ist.epoch_day, 20_001);
    assert_eq!(dt_ist.time.format_hhmmss(), "01:30:00");
    let dt_est = dt_ist.convert_offset(est, default_limits()).unwrap();
    assert_eq!(dt_est.epoch_day, 20_000);
    assert_eq!(dt_est.time.format_hhmmss(), "15:00:00");
}

#[test]
fn rejects_invalid_hms_and_offsets() {
    assert_eq!(
        TimeOfDay::from_hms(24, 0, 0).unwrap_err().kind,
        TimeErrorKind::InvalidHour
    );
    assert_eq!(
        TimeOfDay::from_hms(12, 60, 0).unwrap_err().kind,
        TimeErrorKind::InvalidMinute
    );
    assert_eq!(
        TimeOfDay::from_hms(12, 0, 60).unwrap_err().kind,
        TimeErrorKind::InvalidSecond
    );
    assert_eq!(
        UtcOffset::from_minutes(14 * 60 + 1).unwrap_err().kind,
        TimeErrorKind::InvalidOffset
    );
    assert_eq!(
        UtcOffset::from_minutes(-14 * 60 - 1).unwrap_err().kind,
        TimeErrorKind::InvalidOffset
    );
}

#[test]
fn enforces_date_bounds_and_overflow_atomically() {
    let utc = UtcOffset::from_minutes(0).unwrap();
    let tight = TimeLimits {
        min_epoch_day: 10,
        max_epoch_day: 10,
    };
    let dt = OffsetDateTime::new(10, TimeOfDay::from_hms(23, 50, 0).unwrap(), utc, tight).unwrap();
    let err_bounds = dt.add_minutes(20, tight).unwrap_err();
    assert_eq!(err_bounds.kind, TimeErrorKind::DateOutOfBounds);
    assert!(err_bounds.is_uncatchable());
    let err_overflow = dt.add_minutes(i64::MAX, default_limits()).unwrap_err();
    assert_eq!(err_overflow.kind, TimeErrorKind::ArithmeticOverflow);
    assert!(err_overflow.is_uncatchable());
}
