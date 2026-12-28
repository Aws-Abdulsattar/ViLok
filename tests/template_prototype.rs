#![forbid(unsafe_code)]

#[path = "../src/template_prototype.rs"]
mod template_prototype;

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
