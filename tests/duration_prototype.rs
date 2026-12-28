#![forbid(unsafe_code)]

#[path = "../src/date_prototype.rs"]
mod date_prototype;

#[path = "../src/duration_prototype.rs"]
mod duration_prototype;

use date_prototype::CalendarDate;
use duration_prototype::{
    DayDuration, DurationLimits, duration_between, minus_duration, plus_duration,
};

fn default_limits() -> DurationLimits {
    DurationLimits::new(-365_000, 365_000).unwrap()
}

#[test]
fn positive_negative_zero_and_round_trips() {
    let limits = default_limits();
    let due = CalendarDate::parse_iso("2027-01-15").unwrap();
    let pos = DayDuration::from_whole_unit(14, "days", limits).unwrap();
    let zero = DayDuration::from_whole_unit(0, "days", limits).unwrap();
    let neg = DayDuration::from_whole_unit(-3, "days", limits).unwrap();

    let deadline = plus_duration(due, pos).unwrap();
    assert_eq!(deadline.format_iso(), "2027-01-29");
    assert_eq!(minus_duration(deadline, pos).unwrap(), due);
    assert_eq!(duration_between(due, deadline, limits).unwrap(), pos);
    assert_eq!(
        duration_between(deadline, due, limits).unwrap(),
        DayDuration::from_days(-14, limits).unwrap()
    );
    assert_eq!(duration_between(due, due, limits).unwrap(), zero);
    assert_eq!(zero.format_english(), "0 days");
    assert_eq!(neg.format_english(), "-3 days");
}

#[test]
fn duration_add_sub_and_host_selected_bounds() {
    let limits = DurationLimits::new(-30, 30).unwrap();
    let a = DayDuration::from_days(20, limits).unwrap();
    let b = DayDuration::from_days(10, limits).unwrap();
    let c = DayDuration::from_days(15, limits).unwrap();

    assert_eq!(a.add(b, limits).unwrap().days(), 30);
    assert!(a.add(c, limits).is_err());

    let neg = b.sub(a, limits).unwrap();
    assert_eq!(neg.days(), -10);
    assert!(
        neg.sub(DayDuration::from_days(25, limits).unwrap(), limits)
            .is_err()
    );

    assert!(DurationLimits::new(10, -10).is_err());
}

#[test]
fn week_equivalence_and_ordering() {
    let limits = default_limits();
    let two_weeks = DayDuration::from_whole_unit(2, "weeks", limits).unwrap();
    let fourteen_days = DayDuration::from_whole_unit(14, "days", limits).unwrap();
    assert_eq!(two_weeks, fourteen_days);
    assert!(
        DayDuration::from_days(-5, limits).unwrap() < DayDuration::from_days(0, limits).unwrap()
    );
    assert!(DayDuration::from_days(0, limits).unwrap() < fourteen_days);
}

#[test]
fn rejects_incompatible_units_and_checks_both_calendar_endpoints() {
    let limits = default_limits();
    assert!(DayDuration::from_whole_unit(2, "months", limits).is_err());
    assert!(DayDuration::from_whole_unit(1, "hours", limits).is_err());
    assert!(DayDuration::from_days(365_001, limits).is_err());

    let one_day = DayDuration::from_days(1, limits).unwrap();
    let min_date = CalendarDate::parse_iso("0001-01-01").unwrap();
    assert!(minus_duration(min_date, one_day).is_err());
    assert_eq!(
        plus_duration(min_date, one_day).unwrap().format_iso(),
        "0001-01-02"
    );

    let max_date = CalendarDate::parse_iso("9999-12-31").unwrap();
    assert!(plus_duration(max_date, one_day).is_err());
    assert_eq!(
        minus_duration(max_date, one_day).unwrap().format_iso(),
        "9999-12-30"
    );
}
