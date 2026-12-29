#![forbid(unsafe_code)]
use std::process::Command;
const SOURCE: &str = include_str!("../docs/design/sets-source.vilok");
#[test]
fn default_and_legacy_cli_playground_gate() {
    let command = |action| {
        Command::new(env!("CARGO_BIN_EXE_vilok"))
            .args([action, "docs/design/sets-source.vilok"])
            .output()
            .unwrap()
    };
    let checked = command("check");
    let run = command("run");
    let play = vilok::web::play::run(SOURCE, "", 4096);
    if cfg!(feature = "candidate-sets") {
        assert!(
            checked.status.success(),
            "{}",
            String::from_utf8_lossy(&checked.stderr)
        );
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(play.ok, "{}", play.message);
        assert_eq!(
            run.stdout,
            b"2\nfound\nset of text [\"Chittagong\", \"Dhaka\"]\n"
        );
        assert_eq!(run.stdout, play.output);
    } else {
        assert!(!checked.status.success());
        assert!(!run.status.success());
        assert!(!play.ok);
        assert!(run.stdout.is_empty());
    }
}
#[cfg(feature = "candidate-sets")]
mod enabled {
    use vilok::engine::check;
    fn run(source: &str) -> Result<String, String> {
        let mut out = Vec::new();
        check(source)?.run(&mut &b""[..], &mut out)?;
        Ok(String::from_utf8(out).unwrap())
    }
    #[test]
    fn decimals_booleans_and_unicode_distinct() {
        let source = r#"set numbers to an empty set of number
add 1.50 to numbers
add 1.5 to numbers
add -0.00 to numbers
add 0 to numbers
show numbers
set flags to an empty set of boolean
add yes to flags
add no to flags
add yes to flags
show flags
set words to an empty set of text
add "café" to words
add "café" to words
add "Dhaka" to words
add "dhaka" to words
show size of words
remove "café" from words
if "café" is in words
show "found"
end if
show size of words"#;
        assert_eq!(
            run(source).unwrap(),
            "set of number [1.5, 0]\nset of boolean [yes, no]\n4\nfound\n3\n"
        );
    }
    #[test]
    fn types_and_aliases_rejected() {
        let base = "set visited to an empty set of text\n";
        for invalid in [
            "set copy to visited",
            "keep copy to visited",
            "add 1 to visited",
            "remove 1 from visited",
            "if 1 is in visited\nshow 1\nend if",
            "set visited to an empty set of text",
            "show visited with visited",
        ] {
            assert!(check(&format!("{base}{invalid}")).is_err(), "{invalid}");
        }
    }
    #[test]
    fn list_and_record_grammar_remains_contextual() {
        let src = r#"set items to list of "a", "a"
show items
set notes to record
size: 7
end record
show size of notes"#;
        assert_eq!(run(src).unwrap(), "a, a\n7\n");
    }
    #[test]
    fn resource_failure_cannot_be_caught() {
        let long = "x".repeat(1025);
        let src = format!(
            "set words to an empty set of text\ntry\nadd \"{long}\" to words\notherwise\nshow \"wrong\"\nend try"
        );
        assert!(run(&src).unwrap_err().contains("limit"));
    }
}
