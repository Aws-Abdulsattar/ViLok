#![forbid(unsafe_code)]

#[path = "../src/archive_manifest_prototype.rs"]
mod archive_manifest_prototype;

use archive_manifest_prototype::{
    ArchiveEntry, ArchiveManifest, ManifestErrorKind, ManifestLimits, compute_manifest_checksum,
    validate_manifest,
};

const SYNTHETIC_LICENSE: &[u8] = b"SYNTHETIC-LICENSE-TEXT-v1\n";
const ALLOWLIST: &[&str] = &["LICENSE", "bin/vilok", "README.md"];

fn valid_entries() -> Vec<ArchiveEntry> {
    vec![
        ArchiveEntry {
            path: "LICENSE".to_string(),
            bytes: SYNTHETIC_LICENSE.to_vec(),
        },
        ArchiveEntry {
            path: "bin/vilok".to_string(),
            bytes: b"synthetic-binary".to_vec(),
        },
        ArchiveEntry {
            path: "README.md".to_string(),
            bytes: b"# Synthetic Archive\n".to_vec(),
        },
    ]
}

fn default_limits() -> ManifestLimits {
    ManifestLimits {
        max_entries: 16,
        max_total_bytes: 4096,
    }
}

fn valid_manifest(platform: &str) -> ArchiveManifest {
    let entries = valid_entries();
    let checksum = compute_manifest_checksum(&entries);
    ArchiveManifest {
        platform: platform.to_string(),
        checksum_hex: Some(checksum),
        entries,
    }
}

#[test]
fn accepts_valid_manifests_for_supported_platforms() {
    for platform in ["windows", "linux", "macos"] {
        let m = valid_manifest(platform);
        validate_manifest(&m, ALLOWLIST, SYNTHETIC_LICENSE, default_limits()).unwrap();
    }
}

#[test]
fn rejects_missing_and_mismatched_license() {
    let mut missing = valid_manifest("linux");
    missing.entries.retain(|e| e.path != "LICENSE");
    missing.checksum_hex = Some(compute_manifest_checksum(&missing.entries));
    let err =
        validate_manifest(&missing, ALLOWLIST, SYNTHETIC_LICENSE, default_limits()).unwrap_err();
    assert_eq!(err.kind, ManifestErrorKind::MissingLicense);

    let mut mismatched = valid_manifest("linux");
    mismatched.entries[0].bytes = b"MODIFIED-LICENSE\n".to_vec();
    mismatched.checksum_hex = Some(compute_manifest_checksum(&mismatched.entries));
    let err =
        validate_manifest(&mismatched, ALLOWLIST, SYNTHETIC_LICENSE, default_limits()).unwrap_err();
    assert_eq!(err.kind, ManifestErrorKind::MismatchedLicense);
}

#[test]
fn rejects_missing_and_mismatched_checksum() {
    let mut missing = valid_manifest("macos");
    missing.checksum_hex = None;
    let err =
        validate_manifest(&missing, ALLOWLIST, SYNTHETIC_LICENSE, default_limits()).unwrap_err();
    assert_eq!(err.kind, ManifestErrorKind::MissingChecksum);

    let mut mismatched = valid_manifest("macos");
    mismatched.checksum_hex = Some("0000000000000000".to_string());
    let err =
        validate_manifest(&mismatched, ALLOWLIST, SYNTHETIC_LICENSE, default_limits()).unwrap_err();
    assert_eq!(err.kind, ManifestErrorKind::MismatchedChecksum);
}

#[test]
fn rejects_extra_entries_duplicates_and_bad_platforms() {
    let mut extra = valid_manifest("windows");
    extra.entries.push(ArchiveEntry {
        path: ".DS_Store".to_string(),
        bytes: b"junk".to_vec(),
    });
    extra.checksum_hex = Some(compute_manifest_checksum(&extra.entries));
    let err =
        validate_manifest(&extra, ALLOWLIST, SYNTHETIC_LICENSE, default_limits()).unwrap_err();
    assert_eq!(err.kind, ManifestErrorKind::ExtraEntry);

    let mut dup = valid_manifest("linux");
    dup.entries.push(dup.entries[2].clone());
    dup.checksum_hex = Some(compute_manifest_checksum(&dup.entries));
    let err = validate_manifest(&dup, ALLOWLIST, SYNTHETIC_LICENSE, default_limits()).unwrap_err();
    assert_eq!(err.kind, ManifestErrorKind::DuplicatePath);

    let bad_plat = valid_manifest("freebsd");
    let err =
        validate_manifest(&bad_plat, ALLOWLIST, SYNTHETIC_LICENSE, default_limits()).unwrap_err();
    assert_eq!(err.kind, ManifestErrorKind::UnsupportedPlatform);
}

#[test]
fn enforces_uncatchable_host_selected_limits() {
    let m = valid_manifest("linux");
    let tight_entries = ManifestLimits {
        max_entries: 2,
        max_total_bytes: 4096,
    };
    let err_e = validate_manifest(&m, ALLOWLIST, SYNTHETIC_LICENSE, tight_entries).unwrap_err();
    assert_eq!(err_e.kind, ManifestErrorKind::EntryLimitExceeded);
    assert!(err_e.is_uncatchable());

    let tight_bytes = ManifestLimits {
        max_entries: 16,
        max_total_bytes: 10,
    };
    let err_b = validate_manifest(&m, ALLOWLIST, SYNTHETIC_LICENSE, tight_bytes).unwrap_err();
    assert_eq!(err_b.kind, ManifestErrorKind::ByteLimitExceeded);
    assert!(err_b.is_uncatchable());
}
