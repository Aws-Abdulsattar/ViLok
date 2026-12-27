//! Isolated, opt-in execution trace prototype.
//! Zero external dependencies, zero unsafe, no I/O, no unapproved grammar.

pub const MAX_TRACE_EVENTS: usize = 500;
pub const MAX_TRACE_BYTES: usize = 16_384;
const MAX_TRUNCATION_MARKER_BYTES: usize = "truncated=true reason=max_events".len() + 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceKind {
    Line,
    Branch {
        outcome: String,
    },
    Loop {
        outcome: String,
    },
    Assign {
        target: String,
        value: Option<String>,
    },
    Error {
        reason: String,
    },
    Recover {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEvent {
    pub step: usize,
    pub line: usize,
    pub kind: TraceKind,
}

impl TraceEvent {
    pub fn format_line(&self) -> String {
        match &self.kind {
            TraceKind::Line => format!("step={} line={} kind=line", self.step, self.line),
            TraceKind::Branch { outcome } => {
                format!(
                    "step={} line={} kind=branch outcome={}",
                    self.step, self.line, outcome
                )
            }
            TraceKind::Loop { outcome } => {
                format!(
                    "step={} line={} kind=loop outcome={}",
                    self.step, self.line, outcome
                )
            }
            TraceKind::Assign { target, value } => match value {
                Some(v) => format!(
                    "step={} line={} kind=assign target={} value={}",
                    self.step, self.line, target, v
                ),
                None => format!(
                    "step={} line={} kind=assign target={}",
                    self.step, self.line, target
                ),
            },
            TraceKind::Error { reason } => {
                format!(
                    "step={} line={} kind=error reason={}",
                    self.step, self.line, reason
                )
            }
            TraceKind::Recover { reason } => {
                format!(
                    "step={} line={} kind=recover reason={}",
                    self.step, self.line, reason
                )
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceBuffer {
    pub events: Vec<TraceEvent>,
    pub bytes_used: usize,
    pub max_events: usize,
    pub max_bytes: usize,
    pub include_values: bool,
    pub truncated: bool,
    pub truncation_reason: Option<String>,
}

impl TraceBuffer {
    pub fn new(include_values: bool) -> Self {
        Self::with_limits(MAX_TRACE_EVENTS, MAX_TRACE_BYTES, include_values)
    }

    pub fn with_limits(max_events: usize, max_bytes: usize, include_values: bool) -> Self {
        Self {
            events: Vec::new(),
            bytes_used: 0,
            max_events,
            max_bytes,
            include_values,
            truncated: false,
            truncation_reason: None,
        }
    }

    pub fn record(&mut self, step: usize, line: usize, kind: TraceKind) {
        if self.truncated {
            return;
        }
        if self.events.len() >= self.max_events {
            self.truncated = true;
            self.truncation_reason = Some("max_events".to_string());
            return;
        }
        let sanitized = match kind {
            TraceKind::Assign { target, value } => TraceKind::Assign {
                target,
                value: if self.include_values { value } else { None },
            },
            other => other,
        };
        let event = TraceEvent {
            step,
            line,
            kind: sanitized,
        };
        let line_len = event.format_line().len() + 1;
        let reserved = self.max_bytes.min(MAX_TRUNCATION_MARKER_BYTES);
        if self.bytes_used + line_len + reserved > self.max_bytes {
            self.truncated = true;
            self.truncation_reason = Some("max_bytes".to_string());
            return;
        }
        self.bytes_used += line_len;
        self.events.push(event);
    }

    pub fn render(&self) -> String {
        let mut out = self
            .events
            .iter()
            .map(TraceEvent::format_line)
            .collect::<Vec<_>>()
            .join("\n");
        if self.truncated {
            let reason = self.truncation_reason.as_deref().unwrap_or("unknown");
            let marker = format!("truncated=true reason={}", reason);
            if out.is_empty() {
                if marker.len() <= self.max_bytes {
                    out = marker;
                }
            } else if out.len() + 1 + marker.len() <= self.max_bytes {
                out.push('\n');
                out.push_str(&marker);
            }
        }
        out
    }
}

pub fn run_sample_program(step_budget: usize, mut trace: Option<&mut TraceBuffer>) -> (i64, bool) {
    let mut step = 0usize;
    let mut total = 0i64;
    macro_rules! tick {
        ($line:expr, $kind:expr) => {{
            step += 1;
            if step > step_budget {
                return (total, false);
            }
            if let Some(buf) = trace.as_deref_mut() {
                buf.record(step, $line, $kind);
            }
        }};
    }
    tick!(1, TraceKind::Line);
    tick!(
        1,
        TraceKind::Assign {
            target: "total".into(),
            value: Some("0".into()),
        }
    );
    for i in 1..=3 {
        tick!(
            2,
            TraceKind::Loop {
                outcome: "continue".into()
            }
        );
        if i % 2 == 1 {
            tick!(
                3,
                TraceKind::Branch {
                    outcome: "then".into()
                }
            );
            total += i;
            tick!(
                4,
                TraceKind::Assign {
                    target: "total".into(),
                    value: Some(total.to_string()),
                }
            );
        } else {
            tick!(
                3,
                TraceKind::Branch {
                    outcome: "else".into()
                }
            );
            tick!(
                5,
                TraceKind::Error {
                    reason: "skipped_even".into()
                }
            );
            tick!(
                5,
                TraceKind::Recover {
                    reason: "try_otherwise".into()
                }
            );
        }
    }
    tick!(
        2,
        TraceKind::Loop {
            outcome: "exit".into()
        }
    );
    (total, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_and_traced_outputs_match_with_deterministic_order() {
        let normal = run_sample_program(100, None);
        let mut trace = TraceBuffer::new(false);
        let traced = run_sample_program(100, Some(&mut trace));
        assert_eq!(normal, traced);
        assert_eq!(traced, (4, true));
        assert!(!trace.truncated);
        let steps: Vec<usize> = trace.events.iter().map(|e| e.step).collect();
        let mut sorted = steps.clone();
        sorted.sort();
        assert_eq!(steps, sorted);
        let rendered = trace.render();
        assert!(rendered.contains("kind=branch outcome=then"));
        assert!(rendered.contains("kind=branch outcome=else"));
        assert!(rendered.contains("kind=loop outcome=continue"));
        assert!(rendered.contains("kind=loop outcome=exit"));
        assert!(rendered.contains("kind=error reason=skipped_even"));
        assert!(rendered.contains("kind=recover reason=try_otherwise"));
        assert!(!rendered.contains("value="));
    }

    #[test]
    fn enforces_event_and_byte_limits_including_marker() {
        let mut ev_buf = TraceBuffer::with_limits(3, MAX_TRACE_BYTES, false);
        let _ = run_sample_program(100, Some(&mut ev_buf));
        assert!(ev_buf.truncated);
        assert_eq!(ev_buf.truncation_reason.as_deref(), Some("max_events"));
        assert_eq!(ev_buf.events.len(), 3);

        let limit = 100;
        let mut byte_buf = TraceBuffer::with_limits(MAX_TRACE_EVENTS, limit, false);
        let _ = run_sample_program(100, Some(&mut byte_buf));
        assert!(byte_buf.truncated);
        assert_eq!(byte_buf.truncation_reason.as_deref(), Some("max_bytes"));
        assert!(byte_buf.render().len() <= limit);
    }

    #[test]
    fn very_small_and_zero_budgets_never_exceed_limit() {
        for limit in [
            0usize,
            1,
            10,
            20,
            "truncated=true reason=max_bytes".len() - 1,
        ] {
            let mut buf = TraceBuffer::with_limits(MAX_TRACE_EVENTS, limit, false);
            let _ = run_sample_program(100, Some(&mut buf));
            assert!(buf.truncated);
            assert_eq!(buf.truncation_reason.as_deref(), Some("max_bytes"));
            assert!(buf.events.is_empty());
            assert!(buf.render().len() <= limit);
        }
    }

    #[test]
    fn terminates_cleanly_at_step_budget() {
        let mut trace = TraceBuffer::new(false);
        let (val, completed) = run_sample_program(4, Some(&mut trace));
        assert!(!completed);
        assert_eq!(val, 1);
        assert_eq!(trace.events.len(), 4);
    }
}
