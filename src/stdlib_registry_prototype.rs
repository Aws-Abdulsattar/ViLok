#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    Int,
    Text,
    Bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityClass {
    Pure,
    Impure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub params: Vec<ValueKind>,
    pub ret: ValueKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryEntry {
    pub name: String,
    pub version: Option<ExactVersion>,
    pub signature: Option<Signature>,
    pub capability: Option<CapabilityClass>,
    pub work_budget: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegistryLimits {
    pub max_entries: usize,
    pub max_work_per_entry: u64,
    pub max_total_work: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistryErrorKind {
    UnknownEntry,
    DuplicateName,
    InvalidMetadata,
    MissingCapability,
    ImpureCapability,
    MissingWorkBudget,
    VersionMismatch,
    EntryLimitExceeded,
    WorkBudgetExceeded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryError {
    pub kind: RegistryErrorKind,
    pub message: String,
}

impl RegistryError {
    fn new(kind: RegistryErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn is_uncatchable(&self) -> bool {
        matches!(
            self.kind,
            RegistryErrorKind::EntryLimitExceeded | RegistryErrorKind::WorkBudgetExceeded
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovedRegistry {
    allowlist: BTreeSet<String>,
    expected_version: ExactVersion,
    limits: RegistryLimits,
    entries: BTreeMap<String, LibraryEntry>,
    total_declared_work: u64,
}

impl ApprovedRegistry {
    pub fn new(allowlist: &[&str], expected_version: ExactVersion, limits: RegistryLimits) -> Self {
        Self {
            allowlist: allowlist.iter().map(|s| (*s).to_string()).collect(),
            expected_version,
            limits,
            entries: BTreeMap::new(),
            total_declared_work: 0,
        }
    }

    pub fn get(&self, name: &str) -> Option<&LibraryEntry> {
        self.entries.get(name)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn register(&mut self, entry: LibraryEntry) -> Result<(), RegistryError> {
        if !is_valid_name(&entry.name) {
            return Err(RegistryError::new(
                RegistryErrorKind::InvalidMetadata,
                format!("invalid entry name '{}'", entry.name),
            ));
        }

        if !self.allowlist.contains(&entry.name) {
            return Err(RegistryError::new(
                RegistryErrorKind::UnknownEntry,
                format!(
                    "unknown entry '{}' is not in the closed allowlist",
                    entry.name
                ),
            ));
        }

        if self.entries.contains_key(&entry.name) {
            return Err(RegistryError::new(
                RegistryErrorKind::DuplicateName,
                format!("duplicate entry '{}'", entry.name),
            ));
        }

        let version = entry.version.ok_or_else(|| {
            RegistryError::new(
                RegistryErrorKind::InvalidMetadata,
                format!("missing version for '{}'", entry.name),
            )
        })?;
        if version != self.expected_version {
            return Err(RegistryError::new(
                RegistryErrorKind::VersionMismatch,
                format!(
                    "version mismatch for '{}': expected {}.{}.{}, got {}.{}.{}",
                    entry.name,
                    self.expected_version.major,
                    self.expected_version.minor,
                    self.expected_version.patch,
                    version.major,
                    version.minor,
                    version.patch
                ),
            ));
        }

        let signature = entry.signature.as_ref().ok_or_else(|| {
            RegistryError::new(
                RegistryErrorKind::InvalidMetadata,
                format!("missing signature for '{}'", entry.name),
            )
        })?;
        if signature.params.is_empty() {
            return Err(RegistryError::new(
                RegistryErrorKind::InvalidMetadata,
                format!(
                    "signature for '{}' must declare at least one parameter",
                    entry.name
                ),
            ));
        }

        match entry.capability {
            None => {
                return Err(RegistryError::new(
                    RegistryErrorKind::MissingCapability,
                    format!("missing capability class for '{}'", entry.name),
                ));
            }
            Some(CapabilityClass::Impure) => {
                return Err(RegistryError::new(
                    RegistryErrorKind::ImpureCapability,
                    format!("impure capability rejected for '{}'", entry.name),
                ));
            }
            Some(CapabilityClass::Pure) => {}
        }

        let work = entry.work_budget.ok_or_else(|| {
            RegistryError::new(
                RegistryErrorKind::MissingWorkBudget,
                format!("missing work budget for '{}'", entry.name),
            )
        })?;
        if work == 0 || work > self.limits.max_work_per_entry {
            return Err(RegistryError::new(
                RegistryErrorKind::WorkBudgetExceeded,
                format!(
                    "work budget {work} for '{}' out of range (1..={})",
                    entry.name, self.limits.max_work_per_entry
                ),
            ));
        }

        if self.entries.len() >= self.limits.max_entries {
            return Err(RegistryError::new(
                RegistryErrorKind::EntryLimitExceeded,
                format!("registry entry limit {} reached", self.limits.max_entries),
            ));
        }

        let next_total_work = self.total_declared_work.checked_add(work).ok_or_else(|| {
            RegistryError::new(
                RegistryErrorKind::WorkBudgetExceeded,
                "total declared work overflow",
            )
        })?;
        if next_total_work > self.limits.max_total_work {
            return Err(RegistryError::new(
                RegistryErrorKind::WorkBudgetExceeded,
                format!(
                    "total declared work {next_total_work} exceeds limit {}",
                    self.limits.max_total_work
                ),
            ));
        }

        // Commit atomically only after every check succeeds.
        self.total_declared_work = next_total_work;
        self.entries.insert(entry.name.clone(), entry);
        Ok(())
    }
}

fn is_valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphabetic() {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
}
