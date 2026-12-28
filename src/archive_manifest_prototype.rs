#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestErrorKind {
    UnsupportedPlatform,
    DuplicatePath,
    ExtraEntry,
    MissingLicense,
    MismatchedLicense,
    MissingChecksum,
    MismatchedChecksum,
    EntryLimitExceeded,
    ByteLimitExceeded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestError {
    pub kind: ManifestErrorKind,
    pub message: String,
}

impl ManifestError {
    fn new(kind: ManifestErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn is_uncatchable(&self) -> bool {
        matches!(
            self.kind,
            ManifestErrorKind::EntryLimitExceeded | ManifestErrorKind::ByteLimitExceeded
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManifestLimits {
    pub max_entries: usize,
    pub max_total_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveEntry {
    pub path: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveManifest {
    pub platform: String,
    pub checksum_hex: Option<String>,
    pub entries: Vec<ArchiveEntry>,
}

/// Deterministic dependency-free 64-bit FNV-1a checksum over sorted (path, bytes).
pub fn compute_manifest_checksum(entries: &[ArchiveEntry]) -> String {
    let mut sorted: BTreeMap<&str, &[u8]> = BTreeMap::new();
    for entry in entries {
        sorted.insert(entry.path.as_str(), entry.bytes.as_slice());
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for (path, bytes) in sorted {
        for b in path.as_bytes() {
            hash ^= u64::from(*b);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        hash ^= 0u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
        for b in bytes {
            hash ^= u64::from(*b);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        hash ^= 0xffu64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

pub fn validate_manifest(
    manifest: &ArchiveManifest,
    allowlist: &[&str],
    expected_license: &[u8],
    limits: ManifestLimits,
) -> Result<(), ManifestError> {
    if !matches!(manifest.platform.as_str(), "windows" | "linux" | "macos") {
        return Err(ManifestError::new(
            ManifestErrorKind::UnsupportedPlatform,
            format!("unsupported platform '{}'", manifest.platform),
        ));
    }

    if manifest.entries.len() > limits.max_entries {
        return Err(ManifestError::new(
            ManifestErrorKind::EntryLimitExceeded,
            format!(
                "manifest entry count {} exceeds limit {}",
                manifest.entries.len(),
                limits.max_entries
            ),
        ));
    }

    let checksum = manifest.checksum_hex.as_deref().ok_or_else(|| {
        ManifestError::new(
            ManifestErrorKind::MissingChecksum,
            "missing manifest checksum",
        )
    })?;

    let allowed: BTreeSet<&str> = allowlist.iter().copied().collect();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut total_bytes: usize = 0;
    let mut license_bytes: Option<&[u8]> = None;

    for entry in &manifest.entries {
        total_bytes = total_bytes
            .checked_add(entry.path.len())
            .and_then(|n| n.checked_add(entry.bytes.len()))
            .ok_or_else(|| {
                ManifestError::new(
                    ManifestErrorKind::ByteLimitExceeded,
                    "manifest byte accounting overflow",
                )
            })?;
        if total_bytes > limits.max_total_bytes {
            return Err(ManifestError::new(
                ManifestErrorKind::ByteLimitExceeded,
                format!(
                    "manifest bytes {total_bytes} exceed limit {}",
                    limits.max_total_bytes
                ),
            ));
        }

        if !seen.insert(entry.path.as_str()) {
            return Err(ManifestError::new(
                ManifestErrorKind::DuplicatePath,
                format!("duplicate manifest path '{}'", entry.path),
            ));
        }

        if !allowed.contains(entry.path.as_str()) {
            return Err(ManifestError::new(
                ManifestErrorKind::ExtraEntry,
                format!("unexpected entry '{}'", entry.path),
            ));
        }

        if entry.path == "LICENSE" {
            license_bytes = Some(entry.bytes.as_slice());
        }
    }

    match license_bytes {
        None => {
            return Err(ManifestError::new(
                ManifestErrorKind::MissingLicense,
                "missing LICENSE entry in manifest",
            ));
        }
        Some(actual) if actual != expected_license => {
            return Err(ManifestError::new(
                ManifestErrorKind::MismatchedLicense,
                "LICENSE bytes do not match expected fixture",
            ));
        }
        Some(_) => {}
    }

    let computed = compute_manifest_checksum(&manifest.entries);
    if checksum != computed {
        return Err(ManifestError::new(
            ManifestErrorKind::MismatchedChecksum,
            format!("checksum mismatch: expected {computed}, got {checksum}"),
        ));
    }

    Ok(())
}
