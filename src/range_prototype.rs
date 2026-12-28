#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundKind {
    Inclusive,
    Exclusive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeErrorKind {
    ZeroStep,
    IndexOutOfBounds,
    InvalidSlice,
    ArithmeticOverflow,
    LengthLimitExceeded,
    StepLimitExceeded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RangeError {
    pub kind: RangeErrorKind,
    pub message: String,
}

impl RangeError {
    fn new(kind: RangeErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
    pub fn is_uncatchable(&self) -> bool {
        matches!(
            self.kind,
            RangeErrorKind::ArithmeticOverflow
                | RangeErrorKind::LengthLimitExceeded
                | RangeErrorKind::StepLimitExceeded
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeLimits {
    pub max_range_len: u128,
    pub max_steps: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundedRange {
    start: i128,
    stop: i128,
    step: i128,
    bound: BoundKind,
    len: u128,
}

fn compute_len(start: i128, stop: i128, step: i128, bound: BoundKind) -> Result<u128, RangeError> {
    if step > 0 {
        if start > stop || (bound == BoundKind::Exclusive && start == stop) {
            return Ok(0);
        }
        let dist = stop.wrapping_sub(start) as u128;
        let abs_step = step as u128;
        let raw = match bound {
            BoundKind::Inclusive => (dist / abs_step).checked_add(1).ok_or_else(|| {
                RangeError::new(RangeErrorKind::ArithmeticOverflow, "range length overflow")
            })?,
            BoundKind::Exclusive => (dist - 1) / abs_step + 1,
        };
        Ok(raw)
    } else {
        if start < stop || (bound == BoundKind::Exclusive && start == stop) {
            return Ok(0);
        }
        let dist = start.wrapping_sub(stop) as u128;
        let abs_step = step.unsigned_abs();
        let raw = match bound {
            BoundKind::Inclusive => (dist / abs_step).checked_add(1).ok_or_else(|| {
                RangeError::new(RangeErrorKind::ArithmeticOverflow, "range length overflow")
            })?,
            BoundKind::Exclusive => (dist - 1) / abs_step + 1,
        };
        Ok(raw)
    }
}

impl BoundedRange {
    pub fn new(
        start: i128,
        stop: i128,
        step: i128,
        bound: BoundKind,
        limits: RangeLimits,
    ) -> Result<Self, RangeError> {
        if step == 0 {
            return Err(RangeError::new(
                RangeErrorKind::ZeroStep,
                "range step cannot be zero",
            ));
        }
        if limits.max_steps == 0 {
            return Err(RangeError::new(
                RangeErrorKind::StepLimitExceeded,
                "range operation exceeded max_steps (0)",
            ));
        }
        let len = compute_len(start, stop, step, bound)?;
        if len > limits.max_range_len {
            return Err(RangeError::new(
                RangeErrorKind::LengthLimitExceeded,
                format!(
                    "range length {len} exceeds max_range_len ({})",
                    limits.max_range_len
                ),
            ));
        }
        Ok(Self {
            start,
            stop,
            step,
            bound,
            len,
        })
    }
    pub fn start(&self) -> i128 {
        self.start
    }
    pub fn stop(&self) -> i128 {
        self.stop
    }
    pub fn step(&self) -> i128 {
        self.step
    }
    pub fn bound(&self) -> BoundKind {
        self.bound
    }
    pub fn len(&self) -> u128 {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn item(&self, index_1based: i128, limits: RangeLimits) -> Result<i128, RangeError> {
        if limits.max_steps == 0 {
            return Err(RangeError::new(
                RangeErrorKind::StepLimitExceeded,
                "index operation exceeded max_steps (0)",
            ));
        }
        if index_1based < 1 {
            return Err(RangeError::new(
                RangeErrorKind::IndexOutOfBounds,
                format!("index {index_1based} must be at least 1"),
            ));
        }
        let offset = (index_1based - 1) as u128;
        if offset >= self.len {
            return Err(RangeError::new(
                RangeErrorKind::IndexOutOfBounds,
                format!(
                    "index {index_1based} out of bounds for range length {}",
                    self.len
                ),
            ));
        }
        let off_i128 = i128::try_from(offset).map_err(|_| {
            RangeError::new(RangeErrorKind::ArithmeticOverflow, "index offset overflow")
        })?;
        let delta = off_i128.checked_mul(self.step).ok_or_else(|| {
            RangeError::new(
                RangeErrorKind::ArithmeticOverflow,
                "range step multiplication overflow",
            )
        })?;
        self.start.checked_add(delta).ok_or_else(|| {
            RangeError::new(
                RangeErrorKind::ArithmeticOverflow,
                "range item addition overflow",
            )
        })
    }
    pub fn slice(
        &self,
        start_1based: i128,
        count: u128,
        limits: RangeLimits,
    ) -> Result<Self, RangeError> {
        if limits.max_steps == 0 {
            return Err(RangeError::new(
                RangeErrorKind::StepLimitExceeded,
                "slice operation exceeded max_steps (0)",
            ));
        }
        if count == 0 {
            return Self::new(
                self.start,
                self.start,
                self.step,
                BoundKind::Exclusive,
                limits,
            );
        }
        if start_1based < 1 {
            return Err(RangeError::new(
                RangeErrorKind::InvalidSlice,
                format!("slice start {start_1based} must be at least 1"),
            ));
        }
        let first_off = (start_1based - 1) as u128;
        if first_off >= self.len || count > self.len - first_off {
            return Err(RangeError::new(
                RangeErrorKind::InvalidSlice,
                "slice exceeds range bounds",
            ));
        }
        let new_start = self.item(start_1based, limits)?;
        let last_idx = start_1based
            .checked_add(i128::try_from(count - 1).map_err(|_| {
                RangeError::new(RangeErrorKind::ArithmeticOverflow, "slice count overflow")
            })?)
            .ok_or_else(|| {
                RangeError::new(
                    RangeErrorKind::ArithmeticOverflow,
                    "slice end index overflow",
                )
            })?;
        let new_stop = self.item(last_idx, limits)?;
        Self::new(new_start, new_stop, self.step, BoundKind::Inclusive, limits)
    }
}
