#![forbid(unsafe_code)]

#[path = "../src/template_prototype.rs"]
mod template_prototype;

use std::io::Write;
use std::process::{Command, Stdio};
use template_prototype::{VALID_TEMPLATES, handle_args, list_templates, render_template};

#[test]
fn renders_all_fixed_templates_deterministically() {
    for name in VALID_TEMPLATES {
        let first = render_template(name).unwrap();
        let second = handle_args(&[name]).unwrap();
        assert_eq!(first, second);
        assert!(!first.is_empty());
    }
}

#[test]
fn help_and_list_are_predictable_and_noninteractive() {
    let expected = list_templates();
    assert_eq!(handle_args(&[]).unwrap(), expected);
    assert_eq!(handle_args(&["--list"]).unwrap(), expected);
    assert_eq!(handle_args(&["--help"]).unwrap(), expected);
    assert_eq!(handle_args(&["-h"]).unwrap(), expected);
}

#[test]
fn rejects_unknown_names_and_extra_args_with_clear_message() {
    let err = render_template("missing").unwrap_err();
    assert!(err.message.contains("unknown template 'missing'"));
    assert!(err.message.contains("greeting, calculator, choice"));
    assert!(handle_args(&["greeting", "extra"]).is_err());
}

#[test]
fn all_templates_pass_vilok_check_and_run() {
    let bin = env!("CARGO_BIN_EXE_vilok");
    for (name, input, expected_out) in [
        ("greeting", "Soham\n", "Hello, Soham"),
        ("calculator", "", "13"),
        ("choice", "", "Pass"),
    ] {
        let src = render_template(name).unwrap();
        let tmp =
            std::env::temp_dir().join(format!("vilok_tpl_{name}_{}.vilok", std::process::id()));
        std::fs::write(&tmp, src).unwrap();
        let chk = Command::new(bin)
            .args(["check"])
            .arg(&tmp)
            .output()
            .unwrap();
        assert!(
            chk.status.success(),
            "{name} failed check: {}",
            String::from_utf8_lossy(&chk.stderr)
        );
        let mut child = Command::new(bin)
            .args(["run"])
            .arg(&tmp)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if !input.is_empty() {
            child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(input.as_bytes())
                .unwrap();
        }
        let out = child.wait_with_output().unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert!(
            out.status.success(),
            "{name} failed run: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains(expected_out),
            "{name} stdout {stdout:?} missing {expected_out:?}"
        );
    }
}
