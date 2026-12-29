#![forbid(unsafe_code)]
use std::process::Command;

const SOURCE: &str = include_str!("../docs/design/combined-collection-source.vilok");
#[test]
fn approved_collection_families_interoperate_in_native_and_playground() {
    let actual = Command::new(env!("CARGO_BIN_EXE_vilok"))
        .args(["run", "docs/design/combined-collection-source.vilok"])
        .output()
        .unwrap();
    let play = vilok::web::play::run(SOURCE, "", 4096);
    if cfg!(all(
        feature = "candidate-fixed-collections",
        feature = "candidate-nested-collections",
        feature = "candidate-big-decimal",
        feature = "candidate-dictionaries",
        feature = "candidate-tables",
        feature = "candidate-tuples",
        feature = "candidate-sets",
        feature = "candidate-queues",
    )) {
        assert!(
            actual.status.success(),
            "{}",
            String::from_utf8_lossy(&actual.stderr)
        );
        assert!(play.ok, "{}", play.message);
        let expected = b"6.5\nBDT\n1\n6.5\n7\n6.500000000000000000001\n";
        assert_eq!(actual.stdout, expected);
        assert_eq!(play.output, expected);
    } else {
        assert!(!actual.status.success());
        assert!(actual.stdout.is_empty());
        assert!(!play.ok);
        assert!(play.output.is_empty());
    }
}
