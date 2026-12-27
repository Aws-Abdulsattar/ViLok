#![forbid(unsafe_code)]

use std::{fs, path::Path, process::Command};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn tracked_paths() -> Option<Vec<String>> {
    // Source archives have no tracked-file index; Git checkout CI always does.
    if !root().join(".git").exists() {
        return None;
    }
    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root())
        .output()
        .expect("Git must be available in a repository checkout");
    assert!(output.status.success(), "git ls-files failed");
    Some(
        String::from_utf8(output.stdout)
            .expect("tracked paths must be UTF-8")
            .split('\0')
            .filter(|path| !path.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

#[test]
fn tracked_source_has_no_javascript_or_typescript() {
    let Some(paths) = tracked_paths() else {
        return;
    };
    let forbidden = paths
        .iter()
        .filter(|path| {
            Path::new(path)
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| {
                    matches!(
                        extension.to_ascii_lowercase().as_str(),
                        "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" | "mts" | "cts"
                    )
                })
        })
        .collect::<Vec<_>>();
    assert!(
        forbidden.is_empty(),
        "JavaScript/TypeScript is not tracked: {forbidden:?}"
    );
}

#[test]
fn isolated_prototypes_have_cargo_test_harnesses() {
    let Some(paths) = tracked_paths() else {
        return;
    };
    for path in paths
        .iter()
        .filter(|path| path.starts_with("src/") && path.ends_with("_prototype.rs"))
    {
        let stem = Path::new(path).file_stem().unwrap().to_str().unwrap();
        let wrapper = format!("tests/{stem}.rs");
        assert!(
            paths.contains(&wrapper),
            "{path} needs a tracked {wrapper} Cargo test target"
        );
        let harness = fs::read_to_string(root().join(&wrapper)).unwrap();
        let module_path = format!("#[path = \"../{path}\"]");
        let module = format!("mod {stem};");
        assert!(
            harness.lines().any(|line| line.trim() == module_path),
            "{wrapper} must import {path}"
        );
        assert!(
            harness.lines().any(|line| line.trim() == module),
            "{wrapper} must declare the prototype module"
        );
        assert!(
            harness.contains("#![forbid(unsafe_code)]"),
            "{wrapper} must forbid unsafe Rust"
        );

        let source = fs::read_to_string(root().join(path)).unwrap();
        assert!(
            source.contains("#[test]") || harness.contains("#[test]"),
            "{path} needs at least one test"
        );
    }
}

#[test]
fn core_has_no_external_cargo_packages() {
    let lock = fs::read_to_string(root().join("Cargo.lock")).unwrap();
    let packages = lock
        .lines()
        .filter(|line| line.trim() == "[[package]]")
        .count();
    assert_eq!(
        packages, 1,
        "Core ViLok is dependency-free; approved dependency changes need an explicit update to this policy. The separately pinned proof and web-ui crates have their own lockfiles."
    );
}
