#![forbid(unsafe_code)]

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceErrorKind {
    LiveBytesExhausted,
    AllocationsExhausted,
    WorkExhausted,
    ArithmeticOverflow,
    MissingFrame,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceError {
    pub kind: ResourceErrorKind,
    pub message: String,
}

impl ResourceError {
    fn new(kind: ResourceErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn is_uncatchable(self: &Self) -> bool {
        matches!(
            self.kind,
            ResourceErrorKind::LiveBytesExhausted
                | ResourceErrorKind::AllocationsExhausted
                | ResourceErrorKind::WorkExhausted
                | ResourceErrorKind::ArithmeticOverflow
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceLimits {
    pub max_live_bytes: u64,
    pub max_allocations: u64,
    pub max_work: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResourceUsage {
    pub live_bytes: u64,
    pub allocations: u64,
    pub work: u64,
}

#[derive(Debug, Clone, Default)]
struct Frame {
    live_bytes: u64,
    allocations: u64,
    entries: BTreeMap<String, u64>,
}

#[derive(Debug, Clone)]
pub struct ResourceAccountant {
    limits: ResourceLimits,
    usage: ResourceUsage,
    frames: Vec<Frame>,
}

impl ResourceAccountant {
    pub fn new(limits: ResourceLimits) -> Self {
        Self {
            limits,
            usage: ResourceUsage::default(),
            frames: vec![Frame::default()],
        }
    }

    pub fn usage(&self) -> ResourceUsage {
        self.usage
    }

    pub fn charge_work(&mut self, steps: u64) -> Result<(), ResourceError> {
        let next = self.usage.work.checked_add(steps).ok_or_else(|| {
            ResourceError::new(
                ResourceErrorKind::ArithmeticOverflow,
                "cumulative work counter overflow",
            )
        })?;
        if next > self.limits.max_work {
            return Err(ResourceError::new(
                ResourceErrorKind::WorkExhausted,
                format!("work budget exhausted ({next} > {})", self.limits.max_work),
            ));
        }
        self.usage.work = next;
        Ok(())
    }

    pub fn push_frame(&mut self, frame_work: u64) -> Result<(), ResourceError> {
        self.charge_work(frame_work)?;
        self.frames.push(Frame::default());
        Ok(())
    }

    pub fn pop_frame(&mut self) -> Result<(), ResourceError> {
        if self.frames.len() <= 1 {
            return Err(ResourceError::new(
                ResourceErrorKind::MissingFrame,
                "cannot pop the root task frame",
            ));
        }
        let frame = self.frames.pop().expect("checked frame count");
        self.usage.live_bytes = self.usage.live_bytes.sub_saturating(frame.live_bytes);
        self.usage.allocations = self.usage.allocations.sub_saturating(frame.allocations);
        Ok(())
    }

    pub fn insert_or_replace(
        &mut self,
        key: &&str,
        bytes: u64,
        work: u64,
    ) -> Result<(), ResourceError> {
        let next_work = self.usage.work.checked_add(work).ok_or_else(|| {
            ResourceError::new(
                ResourceErrorKind::ArithmeticOverflow,
                "cumulative work counter overflow",
            )
        })?;
        if next_work > self.limits.max_work {
            return Err(ResourceError::new(
                ResourceErrorKind::WorkExhausted,
                format!(
                    "work budget exhausted ({next_work} > {})",
                    self.limits.max_work
                ),
            ));
        }

        let frame = self.frames.last_mut().ok_or_else(|| {
            ResourceError::new(ResourceErrorKind::MissingFrame, "no active task frame")
        })?;

        let old_bytes = frame.entries.get(key).copied();
        let (inc_bytes, inc_allocs) = match old_bytes {
            Some(prev) if bytes >= prev => (bytes - prev, 0),
            Some(_) => (0, 0),
            None => (bytes, 1),
        };

        let next_live = if let Some(prev) = old_bytes {
            if bytes < prev {
                self.usage
                    .live_bytes
                    .checked_sub(prev - bytes)
                    .ok_or_else(|| {
                        ResourceError::new(
                            ResourceErrorKind::ArithmeticOverflow,
                            "live bytes underflow",
                        )
                    })?
            } else {
                self.usage
                    .live_bytes
                    .checked_add(inc_bytes)
                    .ok_or_else(|| {
                        ResourceError::new(
                            ResourceErrorKind::ArithmeticOverflow,
                            "live bytes overflow",
                        )
                    })?
            }
        } else {
            self.usage
                .live_bytes
                .checked_add(inc_bytes)
                .ok_or_else(|| {
                    ResourceError::new(ResourceErrorKind::ArithmeticOverflow, "live bytes overflow")
                })?
        };

        if next_live > self.limits.max_live_bytes {
            return Err(ResourceError::new(
                ResourceErrorKind::LiveBytesExhausted,
                format!(
                    "live byte budget exhausted ({next_live} > {})",
                    self.limits.max_live_bytes
                ),
            ));
        }

        let next_allocs = self
            .usage
            .allocations
            .checked_add(inc_allocs)
            .ok_or_else(|| {
                ResourceError::new(
                    ResourceErrorKind::ArithmeticOverflow,
                    "allocation counter overflow",
                )
            })?;
        if next_allocs > self.limits.max_allocations {
            return Err(ResourceError::new(
                ResourceErrorKind::AllocationsExhausted,
                format!(
                    "allocation budget exhausted ({next_allocs} > {})",
                    self.limits.max_allocations
                ),
            ));
        }

        // Commit atomically after all checks pass.
        self.usage.work = next_work;
        self.usage.live_bytes = next_live;
        self.usage.allocations = next_allocs;
        if let Some(prev) = old_bytes {
            if bytes >= prev {
                frame.live_bytes += bytes - prev;
            } else {
                frame.live_bytes -= prev - bytes;
            }
        } else {
            frame.live_bytes += bytes;
            frame.allocations += 1;
        }
        frame.entries.insert(key.to_owned(), bytes);
        Ok(())
    }

    pub fn clear_current_frame(&mut self) {
        if let Some(frame) = self.frames.last_mut() {
            self.usage.live_bytes = self.usage.live_bytes.sub_saturating(frame.live_bytes);
            self.usage.allocations = self.usage.allocations.sub_saturating(frame.allocations);
            frame.live_bytes = 0;
            frame.allocations = 0;
            frame.entries.clear();
        }
    }
}
