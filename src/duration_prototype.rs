#![forbid(unsafe_code)]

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DayDuration {
    days: i64,
}

impl DayDuration {
    pub const MIN_DAYS: i64 = -365_000;
    pub const MAX_DAYS: i64 = 365_000;

    pub fn from_whole_unit(value: i64, unit: &str) -> Result<Self, DurationError> {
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
        Self::from_days(days)
    }

    pub fn from_days(days: i64) -> Result<Self, DurationError> {
        if !(Self::MIN_DAYS..=Self::MAX_DAYS).contains(&days) {
            return Err(DurationError::new(format!(
                "duration {days} days is out of bounds ({}..={})",
                Self::MIN_DAYS,
                Self::MAX_DAYS
            )));
        }
        Ok(Self { days })
    }

    pub fn days(self) -> i64 {
        self.days
    }

    #[allow(dead_code)]
    pub fn add(self, other: Self) -> Result<Self, DurationError> {
        let sum = self
            .days
            .checked_add(other.days)
            .ok_or_else(|| DurationError::new("duration addition overflow"))?;
        Self::from_days(sum)
    }

    #[allow(dead_code)]
    pub fn sub(self, other: Self) -> Result<Self, DurationError> {
        let diff = self
            .days
            .checked_sub(other.days)
            .ok_or_else(|| DurationError::new("duration subtraction overflow"))?;
        Self::from_days(diff)
    }

    pub fn format_english(self) -> String {
        if self.days == 1 || self.days == -1 {
            format!("{} day", self.days)
        } else {
            format!("{} days", self.days)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PureDate {
    epoch_day: i64,
}

impl PureDate {
    pub const MIN_EPOCH_DAY: i64 = 0;
    pub const MAX_EPOCH_DAY: i64 = 3_652_424;

    pub fn from_epoch_day(epoch_day: i64) -> Result<Self, DurationError> {
        if !(Self::MIN_EPOCH_DAY..=Self::MAX_EPOCH_DAY).contains(&epoch_day) {
            return Err(DurationError::new("date is out of calendar bounds"));
        }
        Ok(Self { epoch_day })
    }

    pub fn plus_duration(self, dur: DayDuration) -> Result<Self, DurationError> {
        let next = self
            .epoch_day
            .checked_add(dur.days())
            .ok_or_else(|| DurationError::new("date addition overflow"))?;
        Self::from_epoch_day(next)
    }

    pub fn minus_duration(self, dur: DayDuration) -> Result<Self, DurationError> {
        let prev = self
            .epoch_day
            .checked_sub(dur.days())
            .ok_or_else(|| DurationError::new("date subtraction overflow"))?;
        Self::from_epoch_day(prev)
    }

    pub fn duration_between(self, object: Self) -> Result<DayDuration, DurationError> {
        let diff = object
            .epoch_day
            .checked_sub(self.epoch_day)
            .ok_or_else(|| DurationError::new("date difference overflow"))?;
        DayDuration::from_days(diff)
    }
}
