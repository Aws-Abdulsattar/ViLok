#![forbid(unsafe_code)]
use std::process::Command;
const SAMPLE: &str = "docs/design/queue-preview.vilok";

#[test]
fn approved_default_and_explicit_legacy_opt_out_cli() {
    let invoke = |action| {
        Command::new(env!("CARGO_BIN_EXE_vilok"))
            .args([action, SAMPLE])
            .output()
            .unwrap()
    };
    let check = invoke("check");
    let run = invoke("run");
    if cfg!(feature = "candidate-queues") {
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
        assert_eq!(run.stdout, b"first\nsecond\nproof\ncover\ndraft\nempty\n");
        let play =
            vilok::web::play::run(include_str!("../docs/design/queue-preview.vilok"), "", 4096);
        assert!(play.ok, "{}", play.message);
        assert_eq!(play.output, run.stdout);
    } else {
        assert!(!check.status.success());
        assert!(!run.status.success());
        assert!(run.stdout.is_empty());
        let play =
            vilok::web::play::run(include_str!("../docs/design/queue-preview.vilok"), "", 4096);
        assert!(!play.ok);
        assert!(play.output.is_empty());
    }
}

#[cfg(feature = "candidate-queues")]
mod candidate {
    use vilok::engine::check;

    fn run(source: &str) -> Result<String, String> {
        let mut out = Vec::new();
        check(source)?.run(&mut &b""[..], &mut out)?;
        Ok(String::from_utf8(out).unwrap())
    }

    #[test]
    fn typed_fifo_duplicates_and_priority_decimal_ties() {
        let src = r#"set numbers to an empty queue of number
enqueue 1.20 into numbers
enqueue 1.2 into numbers
set one to dequeue from numbers
set two to dequeue from numbers
show one + two
set jobs to an empty priority queue of boolean
enqueue no into jobs with priority -2
enqueue yes into jobs with priority 0.5
enqueue no into jobs with priority 0.50
set a to dequeue from jobs
set b to dequeue from jobs
set c to dequeue from jobs
show a
show b
show c"#;
        assert_eq!(run(src).unwrap(), "2.4\nyes\nno\nno\n");
    }

    #[test]
    fn checker_rejects_aliases_wrong_modes_kinds_and_target_before_any_execution() {
        let base = "set pending to an empty queue of text\n";
        for invalid in [
            "enqueue 1 into pending",
            "enqueue \"text\" into pending with priority 2",
            "set alias to pending",
            "show pending",
            "add \"text\" to pending",
            "set pending to an empty queue of text",
            "set taken to 0\nset taken to dequeue from pending",
            "keep held to \"text\"\nset held to dequeue from pending",
        ] {
            assert!(check(&format!("{base}{invalid}")).is_err(), "{invalid}");
        }
        assert!(
            check("set jobs to an empty priority queue of number\nenqueue 2 into jobs").is_err()
        );
        assert!(check("set jobs to an empty priority queue of number\nenqueue 2 into jobs with priority yes").is_err());
        assert!(check("set jobs to an empty queue of collection").is_err());
    }

    #[test]
    fn empty_dequeue_is_catchable_and_does_not_change_queue_kind() {
        let src = "set jobs to an empty queue of text\ntry\nset absent to dequeue from jobs\notherwise\nshow \"caught\"\nend try\nenqueue \"later\" into jobs\nset result to dequeue from jobs\nshow result";
        assert_eq!(run(src).unwrap(), "caught\nlater\n");
    }

    #[test]
    fn full_queue_and_cumulative_work_limits_cannot_be_caught() {
        let source = "set jobs to an empty queue of number\ntry\nrepeat 100000 times\nenqueue 1 into jobs\nend repeat\notherwise\nshow \"wrong\"\nend try";
        assert!(run(source).unwrap_err().contains("limit"));
        let source = "set jobs to an empty priority queue of number\ntry\nrepeat 4000 times\nenqueue 1 into jobs with priority 2\nend repeat\notherwise\nshow \"wrong\"\nend try";
        assert!(run(source).unwrap_err().contains("limit"));
    }
}
