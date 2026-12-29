#![forbid(unsafe_code)]
use std::process::Command;

#[test]
fn approved_matrix_arithmetic_runs_in_cli_or_rejects_legacy_build() {
    let source = include_str!("../docs/design/matrix-arithmetic.vilok");
    let path = "docs/design/matrix-arithmetic.vilok";
    let check = Command::new(env!("CARGO_BIN_EXE_vilok"))
        .args(["check", path])
        .output()
        .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_vilok"))
        .args(["run", path])
        .output()
        .unwrap();
    let play = vilok::web::play::run(source, "", 4096);
    if cfg!(feature = "candidate-fixed-collections") {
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
        assert_eq!(run.stdout, b"7.5\n1\n3\n2\n-2\n3.75\n-6\n1.25\n");
        assert_eq!(play.output, run.stdout);
    } else {
        assert!(!check.status.success());
        assert!(!run.status.success());
        assert!(run.stdout.is_empty());
        assert!(!play.ok);
    }
}

#[cfg(feature = "candidate-fixed-collections")]
mod matrix {
    use vilok::engine::check;
    fn run(source: &str) -> (Result<(), String>, String) {
        let mut out = Vec::new();
        let result = check(source).and_then(|program| program.run(&mut &b""[..], &mut out));
        (result, String::from_utf8(out).unwrap())
    }

    #[test]
    fn transpose_twice_and_same_matrix_operands() {
        let source = "
set grid to matrix of 2 rows and 2 columns filled with 0
set cell 1, 2 of grid to 0.1
set cell 2, 1 of grid to 0.2
set rotated to transpose of grid
set restored to transpose of rotated
set square to grid matrix multiplied by grid matrix
set totals to grid matrix added to grid matrix
set scalar to -3.5
set scaled to grid matrix scaled by scalar
show cell 1, 2 of restored
show cell 2, 1 of restored
show cell 1, 1 of square
show cell 2, 2 of square
show cell 1, 2 of totals
show cell 2, 1 of scaled
set cell 1, 2 of restored to 9
show cell 1, 2 of grid
";
        let (r, out) = run(source);
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(out, "0.1\n0.2\n0.02\n0.02\n0.2\n-0.7\n0.1\n");
    }

    #[test]
    fn checker_rejects_wrong_kinds_aliases_and_existing_targets() {
        let base = "set grid to matrix of 2 rows and 2 columns filled with 0\nset ordinary to array of 4 numbers filled with 1\nset scalar to 3\nset name to \"text\"\n";
        for invalid in [
            "set result to ordinary matrix added to grid matrix",
            "set result to grid matrix multiplied by scalar matrix",
            "set result to grid matrix scaled by name",
            "set grid to transpose of grid",
            "set result to transpose of ordinary",
            "set scalar to grid matrix scaled by 2",
            "set alias to grid",
        ] {
            assert!(check(&format!("{base}{invalid}")).is_err(), "{invalid}");
        }
        // Do not reserve the word transpose as a new global keyword.
        let (r, out) = run(
            "set record to record\ntranspose: 7\nend record\nset result to transpose of record\nshow result",
        );
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(out, "7\n");
    }

    #[test]
    fn shape_errors_and_intermediate_decimal_overflow_are_catchable() {
        let source = "
set left to matrix of 2 rows and 2 columns filled with 7
set right to matrix of 1 rows and 2 columns filled with 2
try
set wrong to left matrix added to right matrix
otherwise
show \"add shape\"
end try
try
set wrong to left matrix multiplied by right matrix
otherwise
show \"multiply shape\"
end try
set huge to matrix of 1 rows and 2 columns filled with 9223372036854775807
set small to matrix of 2 rows and 1 columns filled with 1
try
set wrong to huge matrix multiplied by small matrix
otherwise
show \"dot overflow\"
end try
try
set wrong to huge matrix scaled by 2
otherwise
show \"scale overflow\"
end try
show cell 2, 2 of left
show cell 1, 1 of huge
";
        let (r, out) = run(source);
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(
            out,
            "add shape\nmultiply shape\ndot overflow\nscale overflow\n7\n9223372036854775807\n"
        );
    }

    #[test]
    fn output_shape_and_work_limits_uncatchable() {
        for body in [
            "set left to matrix of 101 rows and 1 columns filled with 1\nset right to matrix of 1 rows and 100 columns filled with 1",
            "set left to matrix of 100 rows and 100 columns filled with 1\nset right to matrix of 100 rows and 100 columns filled with 1",
        ] {
            let source = format!(
                "{body}\ntry\nset product to left matrix multiplied by right matrix\notherwise\nshow \"caught\"\nend try"
            );
            let (r, out) = run(&source);
            assert!(r.is_err(), "{body}");
            assert!(out.is_empty(), "{out}");
        }
    }
}
