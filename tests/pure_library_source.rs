#![forbid(unsafe_code)]
use std::process::Command;

const SOURCE: &str = include_str!("../docs/design/pure-library-source.vilok");

#[test]
fn approved_library_complete_native_and_playground() {
    let native = Command::new(env!("CARGO_BIN_EXE_vilok"))
        .args(["run", "docs/design/pure-library-source.vilok"])
        .output()
        .unwrap();
    let web = vilok::web::play::run(SOURCE, "", 4096);
    if cfg!(feature = "candidate-library") {
        assert!(
            native.status.success(),
            "{}",
            String::from_utf8_lossy(&native.stderr)
        );
        assert!(web.ok, "{}", web.message);
        let expected =
            b"4\nyes\n3\n1\n{\"coffee\":250,\"tea\":12.5}\n12.5\nTea, Masala\n12.5\n12.5\n";
        assert_eq!(native.stdout, expected);
        assert_eq!(web.output, expected);
    } else {
        assert!(!native.status.success());
        assert!(native.stdout.is_empty());
        assert!(!web.ok);
        assert!(web.output.is_empty());
    }
}

#[test]
#[cfg(feature = "candidate-library")]
fn source_checks_unknown_calls_versions_wrong_types_and_no_side_effects() {
    for source in [
        "show \"before\"\nset result to library text.no_such_function using \"a\"",
        "show \"before\"\nset result to library text.length version 2.0.0 using \"a\"",
        "show \"before\"\nset result to library text.find using \"a\"",
        "show \"before\"\nset result to library units.convert using 1, \"m\"",
        "show \"before\"\nset result to library text.length using 2",
        "show \"before\"\nset result to library system.read_file using \"x\"",
        "set amount to library units.quantity using 1, \"m\"\nshow amount + 1",
        "set amount to library units.quantity using 1, \"m\"\nif amount is amount\nshow \"wrong\"\nend if",
    ] {
        let result = vilok::web::play::run(source, "", 4096);
        assert!(!result.ok, "{source}");
        assert!(result.output.is_empty(), "{source}");
    }
}

#[test]
#[cfg(feature = "candidate-library")]
fn json_nested_list_and_dictionary_shapes_recover_without_mutation() {
    let source = r#"set tree to nested numbers depth 2 from ((1, 2.5), ())
set encoded to library json.format_number_nested_2 using tree
show encoded
set decoded to library json.parse_number_nested_2 using encoded
show leaf at 1, 2 of decoded
set flags to list of yes, no
set json_text to library json.format_boolean_list using flags
show json_text
set flags_again to library json.parse_boolean_list using json_text
show item 2 of flags_again
try
    set wrong to library json.parse_number_list using json_text
otherwise
    show "wrong shape"
end try
show item 1 of flags"#;
    let result = vilok::web::play::run(source, "", 4096);
    assert!(result.ok, "{}", result.message);
    assert_eq!(
        result.output,
        b"[[1,2.5],[]]\n2.5\n[true,false]\nno\nwrong shape\nyes\n"
    );
}

#[test]
#[cfg(feature = "candidate-library")]
fn shared_work_exhaustion_cannot_be_caught() {
    let source = r#"set value to "abcdefghijklmnopqrstuvwxyz"
try
    repeat 1000000 times
        set result to library text.matches using value, "*?"
    end repeat
otherwise
    show "caught"
end try
show "finished""#;
    let result = vilok::web::play::run(source, "", 4096);
    assert!(!result.ok, "{}", result.message);
    assert!(
        result.output.is_empty(),
        "{}",
        String::from_utf8_lossy(&result.output)
    );
}
