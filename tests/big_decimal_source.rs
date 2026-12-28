#![forbid(unsafe_code)]
use vilok::engine;

const SAMPLE: &str = include_str!("../examples/candidates/big-decimal.vilok");

#[cfg(not(feature = "candidate-big-decimal"))]
#[test]
fn explicit_legacy_opt_out_rejects_big_decimal_syntax() {
    assert!(engine::check(SAMPLE).is_err());
    assert!(engine::check("set big to 1\nset divide to 2\nshow big + divide").is_ok());
}

#[cfg(feature = "candidate-big-decimal")]
mod candidate {
    use super::*;
    use vilok::{budget::Budgets, web::play};
    fn run(source: &str) -> Result<String, String> {
        let mut out = Vec::new();
        engine::check(source)?.run(&mut &b""[..], &mut out)?;
        Ok(String::from_utf8(out).unwrap())
    }
    #[test]
    fn checked_source_cli_and_playground_agree() {
        let expected = "123456789012345678901234567890.123456789012345678902\n0.3333333333333333333333333333333333333333\n";
        assert_eq!(run(SAMPLE).unwrap(), expected);
        let play = play::run(SAMPLE, "", 4096);
        assert!(play.ok, "{}", play.message);
        assert_eq!(play.output, expected.as_bytes());
        let cli = std::process::Command::new(env!("CARGO_BIN_EXE_vilok"))
            .args(["run", "examples/candidates/big-decimal.vilok"])
            .output()
            .unwrap();
        assert!(cli.status.success(), "{:?}", cli.stderr);
        assert_eq!(cli.stdout, expected.as_bytes());
    }
    #[test]
    fn arithmetic_comparison_and_explicit_conversion_preserve_decimal_values() {
        let program = r#"set a to big decimal "-0.025"
set b to big decimal "1.0"
set c to big decimal "0.0250"
show a + c
show b - c
show a * c
show divide a by b to 2 decimal places
show type of a
if a is less than b
show "ordered"
end if
if c is big decimal "0.025"
show "equal"
end if
if a is a big decimal
show number from text from a
end if
set big to 2
set divide to 3
show big * divide"#;
        assert_eq!(
            run(program).unwrap(),
            "0\n0.975\n-0.000625\n-0.03\nbig decimal\nordered\nequal\n-0.025\n6\n"
        );
    }
    #[test]
    fn conversion_and_division_words_remain_usable_as_identifiers() {
        assert_eq!(run("set big to 2\nset divide to big decimal (text from big)\nshow divide divide by divide to 8 decimal places").unwrap(),"1\n");
    }
    #[test]
    fn checker_rejects_mixed_types_unbounded_precision_and_implicit_division() {
        for expr in [
            "a + 2",
            "2 * a",
            "a / a",
            "divide a by a to 1025 decimal places",
            "divide a by a to -1 decimal places",
            "divide a by a to 1.5 decimal places",
            "big decimal 12",
            "divide a by 3 to 2 decimal places",
        ] {
            assert!(
                engine::check(&format!("set a to big decimal \"1\"\nshow {expr}")).is_err(),
                "{expr}"
            );
        }
        assert!(engine::check("show 9223372036854775808").is_err());
        assert_eq!(run("show 1 / 3").unwrap(), "0.3333333333\n");
    }
    #[test]
    fn data_failures_can_be_caught_but_limits_cannot() {
        for expr in [
            "big decimal \"1e3\"",
            "divide a by z to 3 decimal places",
            "number from text from big decimal \"9223372036854775808\"",
        ] {
            let source = format!(
                "set a to big decimal \"1\"\nset z to big decimal \"0\"\ntry\nshow {expr}\notherwise\nshow \"caught\"\nend try"
            );
            assert_eq!(run(&source).unwrap(), "caught\n");
        }
        let over = "1".repeat(1025);
        assert!(
            run(&format!(
                "try\nshow big decimal \"{over}\"\notherwise\nshow \"wrong\"\nend try"
            ))
            .unwrap_err()
            .contains("digit limit")
        );
    }
    #[test]
    fn work_is_cumulative_across_blocks_resets_between_runs_and_is_not_catchable() {
        let program = engine::check("set a to big decimal \"1\"\ntry\nrepeat 2 times\nshow a + a\nend repeat\notherwise\nshow \"caught\"\nend try").unwrap();
        // 1 input unit, then 12 aligned-add units and 1 output unit per iteration.
        for _ in 0..2 {
            let mut out = Vec::new();
            let error = program
                .run_with_big_decimal_work(&mut &b""[..], &mut out, &Budgets::default(), 26)
                .unwrap_err();
            assert!(error.contains("run exceeded"), "{error}");
            assert_eq!(out, b"2\n");
        }
        let mut out = Vec::new();
        program
            .run_with_big_decimal_work(&mut &b""[..], &mut out, &Budgets::default(), 27)
            .unwrap();
        assert_eq!(out, b"2\n2\n");
    }
}

#[cfg(all(
    feature = "candidate-big-decimal",
    feature = "candidate-fixed-collections"
))]
#[test]
fn approved_core_and_both_numeric_candidates_interoperate() {
    let source = include_str!("../examples/candidates/combined-numeric.vilok");
    let expected = b"3\n18.000000000000000000001\n";
    let mut output = Vec::new();
    engine::check(source)
        .unwrap()
        .run(&mut &b""[..], &mut output)
        .unwrap();
    assert_eq!(&output, expected);
    let play = vilok::web::play::run(source, "", 4096);
    assert!(play.ok, "{}", play.message);
    assert_eq!(&play.output, expected);
    let cli = std::process::Command::new(env!("CARGO_BIN_EXE_vilok"))
        .args(["run", "examples/candidates/combined-numeric.vilok"])
        .output()
        .unwrap();
    assert!(cli.status.success(), "{:?}", cli.stderr);
    assert_eq!(&cli.stdout, expected);
}
