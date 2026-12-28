#![forbid(unsafe_code)]
use std::process::Command;
const SAMPLE: &str = "docs/design/nested-values-preview.vilok";

#[test]
fn default_or_explicit_opt_out_in_cli() {
    let invoke = |action| {
        Command::new(env!("CARGO_BIN_EXE_vilok"))
            .args([action, SAMPLE])
            .output()
            .unwrap()
    };
    let check = invoke("check");
    let run = invoke("run");
    if cfg!(feature = "candidate-nested-collections") {
        assert!(
            check.status.success(),
            "{}",
            String::from_utf8_lossy(&check.stderr)
        );
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(run.stdout, b"3\n2.5\n7\n0\n");
    } else {
        assert!(!check.status.success());
        assert!(!run.status.success());
        assert!(run.stdout.is_empty());
    }
}

#[cfg(feature = "candidate-nested-collections")]
mod candidate {
    use vilok::engine::check;
    fn run(source: &str) -> Result<String, String> {
        let script = check(source)?;
        let mut out = Vec::new();
        script.run(&mut "".as_bytes(), &mut out)?;
        Ok(String::from_utf8(out).unwrap())
    }
    #[test]
    fn text_and_boolean_snapshots_can_be_read_without_mutable_aliases() {
        let src = "set t to \"original\"\nset words_group to nested text depth 2 from ((t), (), (\"other\", \"last\"))\nset t to \"changed\"\nshow leaf at 1, 1 of words_group\nshow leaf at 3, 2 of words_group\nset choices to nested booleans depth 2 from ((yes, no))\nshow leaf at 1, 2 of choices";
        assert_eq!(run(src).unwrap(), "original\nlast\nno\n");
    }
    #[test]
    fn shape_and_types_rejected_at_check_time() {
        for src in [
            "set tree to nested numbers depth 1 from (1)",
            "set tree to nested numbers depth 17 from ()",
            "set tree to nested numbers depth 2 from (1)",
            "set tree to nested numbers depth 2 from (((1)))",
            "set tree to nested numbers depth 2 from ((1, \"two\"))",
            "set tree to nested numbers depth 2 from ((1),)",
            "set tree to nested numbers depth 2 from ((1)) extra",
        ] {
            assert!(check(src).is_err(), "{src}");
        }
        let base = "set tree to nested numbers depth 2 from ((1))";
        for stmt in [
            "show leaf at 1 of tree",
            "show leaf at 1, 1, 1 of tree",
            "show leaf at yes, 1 of tree",
            "set alias to tree",
            "set alias to copy of tree",
            "add 2 to tree",
            "set tree to nested numbers depth 2 from ()",
            "show tree",
        ] {
            assert!(check(&format!("{base}\n{stmt}")).is_err(), "{stmt}");
        }
    }
    #[test]
    fn positions_checked_at_each_level_and_ragged_rows_are_kept() {
        let base = "set tree to nested numbers depth 2 from ((1), (), (2, 3))";
        for (pos, level) in [
            ("0, 1", 1),
            ("1.5, 1", 1),
            ("4, 1", 1),
            ("2, 1", 2),
            ("1, 2", 2),
            ("3, -1", 2),
        ] {
            let err = run(&format!("{base}\nshow leaf at {pos} of tree")).unwrap_err();
            assert!(err.contains(&format!("position {level}")), "{pos}: {err}");
        }
        assert_eq!(
            run(&format!("{base}\nshow leaf at 3, 2 of tree")).unwrap(),
            "3\n"
        );
    }
    #[test]
    fn maximum_depth_counts_empty_type_and_nonempty_leaf() {
        let n = 16;
        let tree = format!("{}9{}", "(".repeat(n), ")".repeat(n));
        let path = vec!["1"; n].join(", ");
        assert_eq!(
            run(&format!(
                "set tree to nested numbers depth 16 from {tree}\nshow leaf at {path} of tree"
            ))
            .unwrap(),
            "9\n"
        );
        assert_eq!(
            run("set tree to nested text depth 16 from ()\nshow length of tree").unwrap(),
            "0\n"
        );
    }
    #[test]
    fn captured_text_and_rebuilding_trees_consume_shared_work() {
        // A small source expands to a substantial amount of copied UTF-8 across repeated runs.
        let source = format!(
            "set txt to \"{}\"\nrepeat 1000 times\nset tree to nested text depth 2 from ((txt, txt, txt, txt))\nend repeat",
            "x".repeat(400)
        );
        assert!(run(&source).unwrap_err().contains("steps"));
    }
}

#[cfg(all(
    feature = "candidate-nested-collections",
    feature = "candidate-fixed-collections",
    feature = "candidate-big-decimal"
))]
#[test]
fn approved_core_and_all_three_source_candidates_interoperate() {
    let source = include_str!("../examples/candidates/combined-source-preview.vilok");
    let expected = b"3\n3\n7\n18.000000000000000000001\n";
    let mut output = Vec::new();
    vilok::engine::check(source)
        .unwrap()
        .run(&mut &b""[..], &mut output)
        .unwrap();
    assert_eq!(output, expected);
    let play = vilok::web::play::run(source, "", 4096);
    assert!(play.ok, "{}", play.message);
    assert_eq!(&play.output, expected);
    let cli = Command::new(env!("CARGO_BIN_EXE_vilok"))
        .args(["run", "examples/candidates/combined-source-preview.vilok"])
        .output()
        .unwrap();
    assert!(cli.status.success(), "{:?}", cli.stderr);
    assert_eq!(&cli.stdout, expected);
}
