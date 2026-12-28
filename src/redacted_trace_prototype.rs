#![forbid(unsafe_code)]

#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticCode {
    TrcOk,
    TrcValueRedacted,
    TrcPayloadTruncated,
    TrcEventLimit,
    TrcByteLimit,
}

impl DiagnosticCode {
    pub fn as_str(self) -> &'static str {
        match self {
            DiagnosticCode::TrcOk => "TRC_OK",
            DiagnosticCode::TrcValueRedacted => "TRC_VALUE_REDACTED",
            DiagnosticCode::TrcPayloadTruncated => "TRC_PAYLOAD_TRUNCATED",
            DiagnosticCode::TrcEventLimit => "TRC_EVENT_LIMIT",
            DiagnosticCode::TrcByteLimit => "TRC_BYTE_LIMIT",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceError {
    pub code: DiagnosticCode,
    pub message: String,
}

impl TraceError {
    fn new(code: DiagnosticCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn is_uncatchable(&self) -> bool {
        matches!(
            self.code,
            DiagnosticCode::TrcEventLimit | DiagnosticCode::TrcByteLimit
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceLimits {
    pub max_events: usize,
    pub max_field_bytes: usize,
    pub max_total_bytes: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TraceConfig {
    pub include_redacted_values: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEvent {
    pub step: u64,
    pub code: DiagnosticCode,
    pub field: String,
    pub value_repr: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedTrace {
    limits: TraceLimits,
    config: TraceConfig,
    events: Vec<TraceEvent>,
    total_bytes: usize,
}

impl BoundedTrace {
    pub fn new(limits: TraceLimits, config: TraceConfig) -> Self {
        Self {
            limits,
            config,
            events: Vec::new(),
            total_bytes: 0,
        }
    }

    pub fn events(&self) -> &[TraceEvent] {
        &self.events
    }

    pub fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    pub fn record_input(
        &mut self,
        step: u64,
        field: &str,
        raw_value: &str,
        is_sensitive: bool,
    ) -> Result<(), TraceError> {
        let (code, value_repr, message) = if is_sensitive {
            (
                DiagnosticCode::TrcValueRedacted,
                format!("[redacted:sensitive:len={}]", raw_value.len()),
                "sensitive value always redacted".to_string(),
            )
        } else if self.config.include_redacted_values {
            if raw_value.len() > self.limits.max_field_bytes {
                let marker = "...";
                let truncated = if self.limits.max_field_bytes <= marker.len() {
                    marker[..self.limits.max_field_bytes].to_string()
                } else {
                    let mut end = self.limits.max_field_bytes - marker.len();
                    while end > 0 && !raw_value.is_char_boundary(end) {
                        end -= 1;
                    }
                    format!("{}{}", &raw_value[..end], marker)
                };
                (
                    DiagnosticCode::TrcPayloadTruncated,
                    truncated,
                    format!(
                        "opt-in payload truncated to fit within {} bytes",
                        self.limits.max_field_bytes
                    ),
                )
            } else {
                (
                    DiagnosticCode::TrcOk,
                    raw_value.to_string(),
                    "recorded opt-in non-sensitive payload".to_string(),
                )
            }
        } else {
            (
                DiagnosticCode::TrcValueRedacted,
                format!("[redacted:text:len={}]", raw_value.len()),
                "value redacted under safe-by-default policy".to_string(),
            )
        };

        self.push_event(step, code, field, value_repr, message)
    }

    pub fn record_marker(&mut self, step: u64, field: &str) -> Result<(), TraceError> {
        self.push_event(
            step,
            DiagnosticCode::TrcValueRedacted,
            field,
            "[redacted:input]".to_string(),
            "input marker redacted by default".to_string(),
        )
    }

    fn push_event(
        &mut self,
        step: u64,
        code: DiagnosticCode,
        field: &str,
        value_repr: String,
        message: String,
    ) -> Result<(), TraceError> {
        if self.events.len() >= self.limits.max_events {
            return Err(TraceError::new(
                DiagnosticCode::TrcEventLimit,
                format!("trace event limit reached ({})", self.limits.max_events),
            ));
        }

        let event_bytes = field
            .len()
            .checked_add(value_repr.len())
            .and_then(|n| n.checked_add(message.len()))
            .and_then(|n| n.checked_add(code.as_str().len()))
            .ok_or_else(|| {
                TraceError::new(
                    DiagnosticCode::TrcByteLimit,
                    "trace byte accounting overflow",
                )
            })?;

        let next_total = self.total_bytes.checked_add(event_bytes).ok_or_else(|| {
            TraceError::new(
                DiagnosticCode::TrcByteLimit,
                "trace byte accounting overflow",
            )
        })?;

        if next_total > self.limits.max_total_bytes {
            return Err(TraceError::new(
                DiagnosticCode::TrcByteLimit,
                format!(
                    "trace byte limit exceeded ({next_total} > {})",
                    self.limits.max_total_bytes
                ),
            ));
        }

        // Commit atomically after all checks pass.
        self.total_bytes = next_total;
        self.events.push(TraceEvent {
            step,
            code,
            field: field.to_string(),
            value_repr,
            message,
        });
        Ok(())
    }
}

pub fn run_synthetic_sum(
    values: &[i64],
    secret_label: &str,
    trace: &mut BoundedTrace,
) -> Result<i64, TraceError> {
    trace.record_input(1, "secret_label", secret_label, true)?;
    trace.record_input(2, "note", "SYNTH_NON_SENSITIVE_LONG_NOTE", false)?;
    trace.record_marker(3, "items")?;
    let sum = values.iter().copied().fold(0i64, i64::saturating_add);
    Ok(sum)
}
