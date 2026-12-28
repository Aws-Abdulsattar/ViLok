#![forbid(unsafe_code)]

use crate::date_prototype::CalendarDate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurationError {
    pub message: String,
}

impl DurationError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurationLimits {
    pub min_days: i64,
    pub max_days: i64,
}

impl DurationLimits {
    pub fn new(min_days: i64, max_days: i64) -> Result<Self, DurationError> {
        if min_days > max_days {
            return Err(DurationError::new(format!(
                "invalid duration limits: min_days ({min_days}) > max_days ({max_days})"
            )));
        }
        Ok(Self { min_days, max_days })
    }

    pub fn validate(self, days: i64) -> Result<(), DurationError> {
        if days < self.min_days || days > self.max_days {
            return Err(DurationError::new(format!(
                "duration {days} days is out of host-selected bounds ({}..={})",
                self.min_days, self.max_days
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DayDuration {
    days: i64,
}

impl DayDuration {
    pub fn from_whole_unit(
        value: i64,
        unit: &str,
        limits: DurationLimits,
    ) -> Result<Self, DurationError> {
        let days = match unit.trim() {
            "day" | "days" => value,
            "week" | "weeks" => value
                .checked_mul(7)
                .ok_or_else(|| DurationError::new("duration overflows day range"))?,
            other => {
                return Err(DurationError::new(format!(
                    "unsupported duration unit '{other}'; expected day/days or week/weeks"
                )));
            }
        };
        Self::from_days(days, limits)
    }

    pub fn from_days(days: i64, limits: DurationLimits) -> Result<Self, DurationError> {
        limits.validate(days)?;
        Ok(Self { days })
    }

    pub fn days(self) -> i64 {
        self.days
    }

    pub fn add(self, other: Self, limits: DurationLimits) -> Result<Self, DurationError> {
        let sum = self
            .days
            .checked_add(other.days)
            .ok_or_else(|| DurationError::new("duration addition overflow"))?;
        Self::from_days(sum, limits)
    }

    pub fn sub(self, other: Self, limits: DurationLimits) -> Result<Self, DurationError> {
        let diff = self
            .days
            .checked_sub(other.days)
            .ok_or_else(|| DurationError::new("duration subtraction overflow"))?;
        Self::from_days(diff, limits)
    }

    pub fn format_english(self) -> String {
        if self.days == 1 || self.days == -1 {
            format!("{} day", self.days)
        } else {
            format!("{} days", self.days)
        }
    }
}

pub fn plus_duration(date: CalendarDate, dur: DayDuration) -> Result<CalendarDate, DurationError> {
    date.add_days(dur.days()).map_err(DurationError::new)
}

pub fn minus_duration(date: CalendarDate, dur: DayDuration) -> Result<CalendarDate, DurationError> {
    date.sub_days(dur.days()).map_err(DurationError::new)
}

pub fn duration_between(
    start: CalendarDate,
    end: CalendarDate,
    limits: DurationLimits,
) -> Result<DayDuration, DurationError> {
    let diff = start.days_between(end).map_err(DurationError::new)?;
    DayDuration::from_days(diff, limits)
}
