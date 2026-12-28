#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyErrorKind {
    ExcessivePermissions,
    UnpinnedActionRef,
    PersistedCheckoutCredentials,
    SecretUsageInOrdinaryCheck,
    StepLimitExceeded,
    ByteLimitExceeded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyError {
    pub kind: PolicyErrorKind,
    pub message: String,
}

impl PolicyError {
    fn new(kind: PolicyErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn is_uncatchable(&self) -> bool {
        matches!(
            self.kind,
            PolicyErrorKind::StepLimitExceeded | PolicyErrorKind::ByteLimitExceeded
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolicyLimits {
    pub max_steps: usize,
    pub max_yaml_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntheticWorkflow {
    pub name: String,
    pub is_ordinary_check: bool,
    pub permissions: Vec<(String, String)>,
    pub steps: Vec<SyntheticStep>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntheticStep {
    pub uses: Option<String>,
    pub persist_credentials: Option<bool>,
    pub references_secret: bool,
}

fn is_pinned_sha(uses_ref: &str) -> bool {
    let Some((_, rev)) = uses_ref.rsplit_once('@') else {
        return false;
    };
    rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn audit_workflow(wf: &SyntheticWorkflow, limits: PolicyLimits) -> Result<(), PolicyError> {
    if wf.steps.len() > limits.max_steps {
        return Err(PolicyError::new(
            PolicyErrorKind::StepLimitExceeded,
            format!(
                "workflow '{}' step count {} exceeds limit {}",
                wf.name,
                wf.steps.len(),
                limits.max_steps
            ),
        ));
    }

    let approx_bytes = wf
        .name
        .len()
        .checked_add(
            wf.permissions
                .iter()
                .map(|(k, v)| k.len() + v.len())
                .sum::<usize>(),
        )
        .ok_or_else(|| {
            PolicyError::new(
                PolicyErrorKind::ByteLimitExceeded,
                "byte accounting overflow",
            )
        })?;

    if approx_bytes > limits.max_yaml_bytes {
        return Err(PolicyError::new(
            PolicyErrorKind::ByteLimitExceeded,
            format!(
                "workflow '{}' metadata size {} exceeds limit {}",
                wf.name, approx_bytes, limits.max_yaml_bytes
            ),
        ));
    }

    if wf.permissions.is_empty() {
        return Err(PolicyError::new(
            PolicyErrorKind::ExcessivePermissions,
            format!("workflow '{}' must explicitly declare permissions", wf.name),
        ));
    }

    for (scope, access) in &wf.permissions {
        let s = scope.as_str();
        let a = access.as_str();
        if s == "write-all" || a == "write-all" || (wf.is_ordinary_check && a == "write") {
            return Err(PolicyError::new(
                PolicyErrorKind::ExcessivePermissions,
                format!("excessive permission '{s}: {a}' in workflow '{}'", wf.name),
            ));
        }
    }

    for step in &wf.steps {
        if wf.is_ordinary_check && step.references_secret {
            return Err(PolicyError::new(
                PolicyErrorKind::SecretUsageInOrdinaryCheck,
                format!("ordinary check '{}' must not reference secrets.*", wf.name),
            ));
        }

        if let Some(uses_ref) = &step.uses {
            if !is_pinned_sha(uses_ref) {
                return Err(PolicyError::new(
                    PolicyErrorKind::UnpinnedActionRef,
                    format!("unpinned action ref '{uses_ref}' in workflow '{}'", wf.name),
                ));
            }
            if uses_ref.starts_with("actions/checkout@") && step.persist_credentials != Some(false)
            {
                return Err(PolicyError::new(
                    PolicyErrorKind::PersistedCheckoutCredentials,
                    format!(
                        "checkout step in '{}' must set persist-credentials: false",
                        wf.name
                    ),
                ));
            }
        }
    }

    Ok(())
}
