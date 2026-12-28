#![forbid(unsafe_code)]

#[path = "../src/duration_prototype.rs"]
mod duration_prototype;

use duration_prototype::{DayDuration, PureDate};

#[test]
fn positive_negative_zero_and_round_trips() {
    let due = PureDate::from_epoch_day(20_000).unwrap();
    let pos = DayDuration::from_whole_unit(14, "days").unwrap();
    let zero = DayDuration::from_whole_unit(0, "days").unwrap();
    let neg = DayDuration::from_whole_unit(-3, "days").unwrap();

    let deadline = due.plus_duration(pos).unwrap();
    assert_eq!(deadline.minus_duration(pos).unwrap(), due);
    assert_eq!(due.duration_between(deadline).unwrap(), pos);
    assert_eq!(
        deadline.duration_between(due).unwrap(),
        DayDuration::from_days(-14).unwrap()
    );
    assert_eq!(due.duration_between(due).unwrap(), zero);
    assert_eq!(zero.format_english(), "0 days");
    assert_eq!(neg.format_english(), "-3 days");
}

#[test]
fn week_equivalence_and_ordering() {
    let two_weeks = DayDuration::from_whole_unit(2, "weeks").unwrap();
    let fourteen_days = DayDuration::from_whole_unit(14, "days").unwrap();
    assert_eq!(two_weeks, fourteen_days);
    assert!(DayDuration::from_days(-5).unwrap() < DayDuration::from_days(0).unwrap());
    assert!(DayDuration::from_days(0).unwrap() < fourteen_days);
}

#[test]
fn rejects_incompatible_units_and_boundary_overflow() {
    assert!(DayDuration::from_whole_unit(2, "months").is_err());
    assert!(DayDuration::from_whole_unit(1, "hours").is_err());
    assert!(DayDuration::from_days(DayDuration::MAX_DAYS + 1).is_err());

    let start = PureDate::from_epoch_day(PureDate::MIN_EPOCH_DAY).unwrap();
    assert!(
        start
            .minus_duration(DayDuration::from_days(1).unwrap())
            .is_err()
    );
}
