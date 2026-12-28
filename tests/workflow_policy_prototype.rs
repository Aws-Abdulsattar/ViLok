#![forbid(unsafe_code)]

#[path = "../src/workflow_policy_prototype.rs"]
mod workflow_policy_prototype;

use workflow_policy_prototype::{
    PolicyErrorKind, PolicyLimits, SyntheticStep, SyntheticWorkflow, audit_workflow,
};

const PINNED_CHECKOUT: &str = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683";

fn default_limits() -> PolicyLimits {
    PolicyLimits {
        max_steps: 16,
        max_yaml_bytes: 1024,
    }
}

fn valid_ordinary_workflow() -> SyntheticWorkflow {
    SyntheticWorkflow {
        name: "ci-ordinary".to_string(),
        is_ordinary_check: true,
        permissions: vec![("contents".to_string(), "read".to_string())],
        steps: vec![SyntheticStep {
            uses: Some(PINNED_CHECKOUT.to_string()),
            persist_credentials: Some(false),
            references_secret: false,
        }],
    }
}

#[test]
fn accepts_minimal_pinned_workflow() {
    let wf = valid_ordinary_workflow();
    audit_workflow(&wf, default_limits()).unwrap();
}

#[test]
fn rejects_excessive_permissions() {
    let mut write_all = valid_ordinary_workflow();
    write_all.permissions = vec![("write-all".to_string(), "write-all".to_string())];
    assert_eq!(
        audit_workflow(&write_all, default_limits())
            .unwrap_err()
            .kind,
        PolicyErrorKind::ExcessivePermissions
    );

    let mut contents_write = valid_ordinary_workflow();
    contents_write.permissions = vec![("contents".to_string(), "write".to_string())];
    assert_eq!(
        audit_workflow(&contents_write, default_limits())
            .unwrap_err()
            .kind,
        PolicyErrorKind::ExcessivePermissions
    );
}

#[test]
fn rejects_unpinned_action_refs() {
    let mut tag_ref = valid_ordinary_workflow();
    tag_ref.steps[0].uses = Some("actions/checkout@v4".to_string());
    assert_eq!(
        audit_workflow(&tag_ref, default_limits()).unwrap_err().kind,
        PolicyErrorKind::UnpinnedActionRef
    );
}

#[test]
fn rejects_persisted_checkout_credentials() {
    let mut missing = valid_ordinary_workflow();
    missing.steps[0].persist_credentials = None;
    assert_eq!(
        audit_workflow(&missing, default_limits()).unwrap_err().kind,
        PolicyErrorKind::PersistedCheckoutCredentials
    );

    let mut enabled = valid_ordinary_workflow();
    enabled.steps[0].persist_credentials = Some(true);
    assert_eq!(
        audit_workflow(&enabled, default_limits()).unwrap_err().kind,
        PolicyErrorKind::PersistedCheckoutCredentials
    );
}

#[test]
fn rejects_secrets_in_ordinary_checks() {
    let mut wf = valid_ordinary_workflow();
    wf.steps[0].references_secret = true;
    assert_eq!(
        audit_workflow(&wf, default_limits()).unwrap_err().kind,
        PolicyErrorKind::SecretUsageInOrdinaryCheck
    );
}

#[test]
fn enforces_uncatchable_host_selected_limits() {
    let wf = valid_ordinary_workflow();
    let tight_steps = PolicyLimits {
        max_steps: 0,
        max_yaml_bytes: 1024,
    };
    let err_s = audit_workflow(&wf, tight_steps).unwrap_err();
    assert_eq!(err_s.kind, PolicyErrorKind::StepLimitExceeded);
    assert!(err_s.is_uncatchable());

    let tight_bytes = PolicyLimits {
        max_steps: 16,
        max_yaml_bytes: 4,
    };
    let err_b = audit_workflow(&wf, tight_bytes).unwrap_err();
    assert_eq!(err_b.kind, PolicyErrorKind::ByteLimitExceeded);
    assert!(err_b.is_uncatchable());
}
