#![forbid(unsafe_code)]
use std::process::Command;
const SOURCE: &str = include_str!("../docs/design/tuple-source.vilok");

#[test]
fn default_tuple_cli_playground_or_legacy_opt_out() {
    let invoke = |action| {
        Command::new(env!("CARGO_BIN_EXE_vilok"))
            .args([action, "docs/design/tuple-source.vilok"])
            .output()
            .unwrap()
    };
    let check = invoke("check");
    let run = invoke("run");
    let play = vilok::web::play::run(SOURCE, "", 4096);
    if cfg!(feature = "candidate-tuples") {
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
        assert!(play.ok, "{}", play.message);
        assert_eq!(run.stdout, b"8\n12\n8\ncm\n12.5\nkg\n");
        assert_eq!(play.output, run.stdout);
    } else {
        assert!(!check.status.success());
        assert!(!run.status.success());
        assert!(!play.ok);
        assert!(run.stdout.is_empty());
    }
}

#[cfg(feature = "candidate-tuples")]
mod source {
    use vilok::engine::check;
    fn run(src: &str) -> Result<String, String> {
        let mut out = Vec::new();
        check(src)?.run(&mut &b""[..], &mut out)?;
        Ok(String::from_utf8(out).unwrap())
    }
    #[test]
    fn exact_values_and_immutable_snapshot() {
        let src = r#"set x to 12.500
set group to tuple of x, "café, tea", yes
set copy to group
set x to 99
set group to tuple of 10, "other", no
show position 1 of copy
show position 2 of copy
show position 3 of copy
set same to tuple of 12.5, "café, tea", yes
if copy is same
    show "equal"
end if"#;
        assert_eq!(run(src).unwrap(), "12.5\ncafé, tea\nyes\nequal\n");
    }
    #[test]
    fn invalid_shapes_positions_and_unpack_targets_fail_before_run() {
        let base = "set group to tuple of 1, \"x\"\nset a to 0\nset b to \"\"\n";
        for statement in [
            "show position 0 of group",
            "show position 3 of group",
            "show position 1.2 of group",
            "show position a of group",
            "set a, a from group",
            "set a, absent from group",
            "set b, a from group",
            "set group to tuple of 1, 2",
            "set bad to tuple of group, 2",
            "set bad to tuple of 1",
            "set bad to tuple of 1,",
            "set bad to tuple of 1, 2, 3, 4, 5, 6, 7, 8, 9",
        ] {
            assert!(check(&format!("{base}{statement}")).is_err(), "{statement}");
        }
        assert!(
            check(
                "set group to tuple of 1, \"x\"\nkeep a to 0\nset b to \"\"\nset a, b from group"
            )
            .is_err()
        );
    }
    #[test]
    fn task_returns_have_identical_static_shape_including_forward_calls() {
        let src = r#"set answer to outer using 4
show position 1 of answer
show position 2 of answer
task outer using n as number
    set result to inner using n
    give back result
end task
task inner using n as number
    if n is 4
        give back tuple of n, "four"
    end if
    give back tuple of n, "other"
end task"#;
        assert_eq!(run(src).unwrap(), "4\nfour\n");
        assert!(check(&src.replace("tuple of n, \"four\"", "tuple of \"four\", n")).is_err());
        assert!(check(&src.replace("tuple of n, \"other\"", "n")).is_err());
    }
    #[test]
    fn resource_limits_never_catch_and_failed_tuple_not_published() {
        let text = "x".repeat(1025);
        let src = format!(
            "try\nset result to tuple of \"{text}\", 1\notherwise\nshow \"wrong\"\nend try"
        );
        assert!(run(&src).unwrap_err().contains("limit"));
    }
    #[test]
    fn unpack_replaces_all_existing_slots() {
        let src = "set group to tuple of 5, \"new\", no\nset a to 0\nset b to \"old\"\nset c to yes\nset a, b, c from group\nshow a\nshow b\nshow c";
        assert_eq!(run(src).unwrap(), "5\nnew\nno\n");
    }
}
