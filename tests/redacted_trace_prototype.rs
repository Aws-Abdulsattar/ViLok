#![forbid(unsafe_code)]

#[path = "../src/redacted_trace_prototype.rs"]
mod redacted_trace_prototype;

use redacted_trace_prototype::{
    BoundedTrace, DiagnosticCode, TraceConfig, TraceLimits, run_synthetic_sum,
};

const SYNTHETIC_SECRET: &str = "SYNTH_PRIVATE_TOKEN_EXAMPLE_0001";

#[test]
fn default_trace_omits_sensitive_text_and_preserves_result() {
    let limits = TraceLimits {
        max_events: 8,
        max_field_bytes: 16,
        max_total_bytes: 512,
    };
    let mut trace_default = BoundedTrace::new(limits, TraceConfig::default());
    let res_default =
        run_synthetic_sum(&[10, 20, 12], SYNTHETIC_SECRET, &mut trace_default).unwrap();

    let mut trace_opt_in = BoundedTrace::new(
        limits,
        TraceConfig {
            include_redacted_values: true,
        },
    );
    let res_opt_in = run_synthetic_sum(&[10, 20, 12], SYNTHETIC_SECRET, &mut trace_opt_in).unwrap();

    assert_eq!(res_default, 42);
    assert!(trace_default.total_bytes() > 0);
    assert_eq!(res_default, res_opt_in);

    for ev in trace_default.events() {
        assert!(!ev.value_repr.contains(SYNTHETIC_SECRET));
        assert!(!ev.message.contains(SYNTHETIC_SECRET));
    }
    assert_eq!(
        trace_default.events()[0].code,
        DiagnosticCode::TrcValueRedacted
    );
    assert_eq!(
        trace_default.events()[0].value_repr,
        format!("[redacted:text:len={}]", SYNTHETIC_SECRET.len())
    );
    assert_eq!(trace_default.events()[1].value_repr, "[redacted:input]");

    // Opt-in truncates cleanly at max_field_bytes with deterministic code.
    assert_eq!(
        trace_opt_in.events()[0].code,
        DiagnosticCode::TrcPayloadTruncated
    );
    assert_eq!(trace_opt_in.events()[0].value_repr, "SYNTH_PRIVATE_TO...");
}

#[test]
fn deterministic_across_repeated_runs() {
    let limits = TraceLimits {
        max_events: 4,
        max_field_bytes: 32,
        max_total_bytes: 512,
    };
    let mut a = BoundedTrace::new(limits, TraceConfig::default());
    let mut b = BoundedTrace::new(limits, TraceConfig::default());
    run_synthetic_sum(&[1, 2, 3], SYNTHETIC_SECRET, &mut a).unwrap();
    run_synthetic_sum(&[1, 2, 3], SYNTHETIC_SECRET, &mut b).unwrap();
    assert_eq!(a, b);
}

#[test]
fn enforces_limits_atomically_with_uncatchable_errors() {
    let limits = TraceLimits {
        max_events: 1,
        max_field_bytes: 32,
        max_total_bytes: 128,
    };
    let mut trace = BoundedTrace::new(limits, TraceConfig::default());
    trace.record_input(1, "label", SYNTHETIC_SECRET).unwrap();
    let before = trace.clone();

    let err = trace.record_marker(2, "items").unwrap_err();
    assert_eq!(err.code, DiagnosticCode::TrcEventLimit);
    assert!(err.is_uncatchable());
    assert_eq!(trace, before);

    let tight_bytes = TraceLimits {
        max_events: 4,
        max_field_bytes: 32,
        max_total_bytes: 10,
    };
    let mut byte_trace = BoundedTrace::new(tight_bytes, TraceConfig::default());
    let err_b = byte_trace
        .record_input(1, "label", SYNTHETIC_SECRET)
        .unwrap_err();
    assert_eq!(err_b.code, DiagnosticCode::TrcByteLimit);
    assert!(err_b.is_uncatchable());
    assert!(byte_trace.events().is_empty());
}
