#![forbid(unsafe_code)]

const SECONDS_PER_MINUTE: i64 = 60;
const SECONDS_PER_HOUR: i64 = 3_600;
const SECONDS_PER_DAY: i64 = 86_400;
const MIN_OFFSET_MINUTES: i32 = -14 * 60;
const MAX_OFFSET_MINUTES: i32 = 14 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeErrorKind {
    InvalidHour,
    InvalidMinute,
    InvalidSecond,
    InvalidOffset,
    DateOutOfBounds,
    ArithmeticOverflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeError {
    pub kind: TimeErrorKind,
    pub message: String,
}

impl TimeError {
    fn new(kind: TimeErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
    pub fn is_uncatchable(&self) -> bool {
        matches!(
            self.kind,
            TimeErrorKind::DateOutOfBounds | TimeErrorKind::ArithmeticOverflow
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeLimits {
    pub min_epoch_day: i64,
    pub max_epoch_day: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeOfDay {
    seconds_since_midnight: u32,
}

impl TimeOfDay {
    pub fn from_hms(hour: u32, minute: u32, second: u32) -> Result<Self, TimeError> {
        if hour > 23 {
            return Err(TimeError::new(
                TimeErrorKind::InvalidHour,
                format!("invalid hour {hour}: expected 0..=23"),
            ));
        }
        if minute > 59 {
            return Err(TimeError::new(
                TimeErrorKind::InvalidMinute,
                format!("invalid minute {minute}: expected 0..=59"),
            ));
        }
        if second > 59 {
            return Err(TimeError::new(
                TimeErrorKind::InvalidSecond,
                format!("invalid second {second}: expected 0..=59"),
            ));
        }
        Ok(Self {
            seconds_since_midnight: hour * 3_600 + minute * 60 + second,
        })
    }
    pub fn to_hms(self) -> (u32, u32, u32) {
        let h = self.seconds_since_midnight / 3_600;
        let rem = self.seconds_since_midnight % 3_600;
        (h, rem / 60, rem % 60)
    }
    pub fn format_hhmmss(self) -> String {
        let (h, m, s) = self.to_hms();
        format!("{h:02}:{m:02}:{s:02}")
    }
    pub fn add_seconds(self, delta_seconds: i64) -> Result<(Self, i64), TimeError> {
        let total = i64::from(self.seconds_since_midnight)
            .checked_add(delta_seconds)
            .ok_or_else(|| {
                TimeError::new(
                    TimeErrorKind::ArithmeticOverflow,
                    "time-of-day arithmetic overflow",
                )
            })?;
        let day_carry = total.div_euclid(SECONDS_PER_DAY);
        let wrapped = total.rem_euclid(SECONDS_PER_DAY) as u32;
        Ok((
            Self {
                seconds_since_midnight: wrapped,
            },
            day_carry,
        ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UtcOffset {
    minutes: i32,
}

impl UtcOffset {
    pub fn from_minutes(minutes: i32) -> Result<Self, TimeError> {
        if !(MIN_OFFSET_MINUTES..=MAX_OFFSET_MINUTES).contains(&minutes) {
            return Err(TimeError::new(
                TimeErrorKind::InvalidOffset,
                format!("invalid UTC offset {minutes}m: expected -840..=840"),
            ));
        }
        Ok(Self { minutes })
    }
    pub fn to_seconds(self) -> i64 {
        i64::from(self.minutes) * SECONDS_PER_MINUTE
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetDateTime {
    pub epoch_day: i64,
    pub time: TimeOfDay,
    pub offset: UtcOffset,
}

impl OffsetDateTime {
    pub fn new(
        epoch_day: i64,
        time: TimeOfDay,
        offset: UtcOffset,
        limits: TimeLimits,
    ) -> Result<Self, TimeError> {
        if epoch_day < limits.min_epoch_day || epoch_day > limits.max_epoch_day {
            return Err(TimeError::new(
                TimeErrorKind::DateOutOfBounds,
                format!(
                    "epoch day {epoch_day} out of bounds ({}..={})",
                    limits.min_epoch_day, limits.max_epoch_day
                ),
            ));
        }
        Ok(Self {
            epoch_day,
            time,
            offset,
        })
    }
    pub fn add_minutes(self, delta_minutes: i64, limits: TimeLimits) -> Result<Self, TimeError> {
        let delta_seconds = delta_minutes
            .checked_mul(SECONDS_PER_MINUTE)
            .ok_or_else(|| {
                TimeError::new(
                    TimeErrorKind::ArithmeticOverflow,
                    "duration minute-to-second overflow",
                )
            })?;
        let (new_time, day_carry) = self.time.add_seconds(delta_seconds)?;
        let new_day = self.epoch_day.checked_add(day_carry).ok_or_else(|| {
            TimeError::new(TimeErrorKind::ArithmeticOverflow, "date rollover overflow")
        })?;
        Self::new(new_day, new_time, self.offset, limits)
    }
    pub fn convert_offset(
        self,
        target_offset: UtcOffset,
        limits: TimeLimits,
    ) -> Result<Self, TimeError> {
        let delta_seconds = target_offset
            .to_seconds()
            .checked_sub(self.offset.to_seconds())
            .ok_or_else(|| {
                TimeError::new(
                    TimeErrorKind::ArithmeticOverflow,
                    "offset conversion overflow",
                )
            })?;
        let (new_time, day_carry) = self.time.add_seconds(delta_seconds)?;
        let new_day = self.epoch_day.checked_add(day_carry).ok_or_else(|| {
            TimeError::new(
                TimeErrorKind::ArithmeticOverflow,
                "offset conversion date rollover overflow",
            )
        })?;
        Self::new(new_day, new_time, target_offset, limits)
    }
}

pub fn hours_to_seconds(hours: i64) -> Result<i64, TimeError> {
    hours
        .checked_mul(SECONDS_PER_HOUR)
        .ok_or_else(|| TimeError::new(TimeErrorKind::ArithmeticOverflow, "hour-to-second overflow"))
}
