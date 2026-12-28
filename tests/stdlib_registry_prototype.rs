#![forbid(unsafe_code)]

#[path = "../src/stdlib_registry_prototype.rs"]
mod stdlib_registry_prototype;

use stdlib_registry_prototype::{
    ApprovedRegistry, CapabilityClass, ExactVersion, LibraryEntry, RegistryErrorKind,
    RegistryLimits, Signature, ValueKind,
};

const V1: ExactVersion = ExactVersion {
    major: 1,
    minor: 0,
    patch: 0,
};

fn default_limits() -> RegistryLimits {
    RegistryLimits {
        max_entries: 4,
        max_work_per_entry: 100,
        max_total_work: 200,
    }
}

fn valid_entry(name: &str, work: u64) -> LibraryEntry {
    LibraryEntry {
        name: name.to_string(),
        version: Some(V1),
        signature: Some(Signature {
            params: vec![ValueKind::Int],
            ret: ValueKind::Int,
        }),
        capability: Some(CapabilityClass::Pure),
        work_budget: Some(work),
    }
}

#[test]
fn registers_and_looks_up_approved_pure_entry() {
    let mut reg = ApprovedRegistry::new(&["math.abs", "text.len"], V1, default_limits());
    assert!(reg.is_empty());
    reg.register(valid_entry("math.abs", 20)).unwrap();
    let mut text_entry = valid_entry("text.len", 15);
    text_entry.signature = Some(Signature {
        params: vec![ValueKind::Text],
        ret: ValueKind::Bool,
    });
    reg.register(text_entry).unwrap();
    assert_eq!(reg.len(), 2);
    assert!(reg.get("math.abs").is_some());
    assert!(reg.get("text.len").is_some());
}

#[test]
fn rejects_unknown_duplicate_and_invalid_metadata_preserving_state() {
    let mut reg = ApprovedRegistry::new(&["math.abs"], V1, default_limits());
    reg.register(valid_entry("math.abs", 20)).unwrap();
    let before = reg.clone();

    assert_eq!(
        reg.register(valid_entry("evil.load", 10)).unwrap_err().kind,
        RegistryErrorKind::UnknownEntry
    );
    assert_eq!(
        reg.register(valid_entry("math.abs", 10)).unwrap_err().kind,
        RegistryErrorKind::DuplicateName
    );

    let mut bad_name = valid_entry("math.abs", 10);
    bad_name.name = "".to_string();
    assert_eq!(
        reg.register(bad_name).unwrap_err().kind,
        RegistryErrorKind::InvalidMetadata
    );

    let mut bad_sig = valid_entry("math.abs", 10);
    bad_sig.signature = None;
    let mut reg2 = ApprovedRegistry::new(&["math.abs"], V1, default_limits());
    assert_eq!(
        reg2.register(bad_sig).unwrap_err().kind,
        RegistryErrorKind::InvalidMetadata
    );

    assert_eq!(reg, before);
}

#[test]
fn rejects_version_mismatch_missing_or_impure_capability_and_budget_errors() {
    let mut reg = ApprovedRegistry::new(&["a", "b", "c"], V1, default_limits());

    let mut wrong_ver = valid_entry("a", 10);
    wrong_ver.version = Some(ExactVersion {
        major: 1,
        minor: 0,
        patch: 1,
    });
    assert_eq!(
        reg.register(wrong_ver).unwrap_err().kind,
        RegistryErrorKind::VersionMismatch
    );

    let mut missing_cap = valid_entry("a", 10);
    missing_cap.capability = None;
    assert_eq!(
        reg.register(missing_cap).unwrap_err().kind,
        RegistryErrorKind::MissingCapability
    );

    let mut impure_cap = valid_entry("a", 10);
    impure_cap.capability = Some(CapabilityClass::Impure);
    assert_eq!(
        reg.register(impure_cap).unwrap_err().kind,
        RegistryErrorKind::ImpureCapability
    );

    let mut missing_budget = valid_entry("a", 10);
    missing_budget.work_budget = None;
    assert_eq!(
        reg.register(missing_budget).unwrap_err().kind,
        RegistryErrorKind::MissingWorkBudget
    );

    let err_over = reg.register(valid_entry("a", 150)).unwrap_err();
    assert_eq!(err_over.kind, RegistryErrorKind::WorkBudgetExceeded);
    assert!(err_over.is_uncatchable());

    assert!(reg.is_empty());
}
