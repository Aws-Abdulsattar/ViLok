#![forbid(unsafe_code)]

#[path = "../src/redacted_trace_prototype.rs"]
mod redacted_trace_prototype;

use redacted_trace_prototype::{
    BoundedTrace, DiagnosticCode, TraceConfig, TraceLimits, run_synthetic_sum,
};

const SYNTHETIC_SECRET: &str = "SYNTH_PRIVATE_TOKEN_EXAMPLE_0001";
const SYNTHETIC_NOTE: &str = "SYNTH_NON_SENSITIVE_LONG_NOTE";

#[test]
fn sensitive_values_stay_redacted_and_field_limit_includes_marker() {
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
    assert_eq!(res_default, res_opt_in);
    assert!(trace_default.total_bytes() > 0);

    // Default trace omits both sensitive and non-sensitive values.
    for ev in trace_default.events() {
        assert!(!ev.value_repr.contains(SYNTHETIC_SECRET));
        assert!(!ev.value_repr.contains(SYNTHETIC_NOTE));
        assert!(!ev.message.contains(SYNTHETIC_SECRET));
    }
    assert_eq!(
        trace_default.events()[0].value_repr,
        format!("[redacted:sensitive:len={}]", SYNTHETIC_SECRET.len())
    );
    assert_eq!(
        trace_default.events()[1].value_repr,
        format!("[redacted:text:len={}]", SYNTHETIC_NOTE.len())
    );
    assert_eq!(trace_default.events()[2].value_repr, "[redacted:input]");

    // Opt-in trace STILL redacts sensitive values.
    assert_eq!(
        trace_opt_in.events()[0].code,
        DiagnosticCode::TrcValueRedacted
    );
    assert_eq!(
        trace_opt_in.events()[0].value_repr,
        format!("[redacted:sensitive:len={}]", SYNTHETIC_SECRET.len())
    );
    assert!(
        !trace_opt_in.events()[0]
            .value_repr
            .contains(SYNTHETIC_SECRET)
    );

    // Non-sensitive opt-in payload truncates strictly within max_field_bytes INCLUDING "...".
    let note_ev = &trace_opt_in.events()[1];
    assert_eq!(note_ev.code, DiagnosticCode::TrcPayloadTruncated);
    assert!(note_ev.value_repr.ends_with("..."));
    assert!(note_ev.value_repr.len() <= limits.max_field_bytes);
    assert_eq!(note_ev.value_repr, "SYNTH_NON_SEN...");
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
fn trace_limits_fail_atomically_in_both_modes() {
    let tight_events = TraceLimits {
        max_events: 2,
        max_field_bytes: 32,
        max_total_bytes: 512,
    };

    for config in [
        TraceConfig::default(),
        TraceConfig {
            include_redacted_values: true,
        },
    ] {
        let mut trace = BoundedTrace::new(tight_events, config);
        let err = run_synthetic_sum(&[10, 20, 12], SYNTHETIC_SECRET, &mut trace).unwrap_err();
        assert_eq!(err.code, DiagnosticCode::TrcEventLimit);
        assert!(err.is_uncatchable());
        assert_eq!(trace.events().len(), 2);

        let tight_bytes = TraceLimits {
            max_events: 4,
            max_field_bytes: 32,
            max_total_bytes: 10,
        };
        let mut byte_trace = BoundedTrace::new(tight_bytes, config);
        let err_b =
            run_synthetic_sum(&[10, 20, 12], SYNTHETIC_SECRET, &mut byte_trace).unwrap_err();
        assert_eq!(err_b.code, DiagnosticCode::TrcByteLimit);
        assert!(err_b.is_uncatchable());
        assert!(byte_trace.events().is_empty());
    }
}
