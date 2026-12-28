#![forbid(unsafe_code)]

use std::process::Command;

const SAMPLE: &str = "docs/design/fixed-collections-preview.vilok";

#[test]
fn default_or_explicit_opt_out_is_visible_in_the_real_cli() {
    let invoke = |cmd| {
        Command::new(env!("CARGO_BIN_EXE_vilok"))
            .args([cmd, SAMPLE])
            .output()
            .unwrap()
    };
    let check = invoke("check");
    let run = invoke("run");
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
        assert_eq!(run.stdout, b"42\n5\nblue\nrose\n2\n3\n42.25\n0\n");
    } else {
        for declaration in [
            "set a to array of 0 numbers filled with 0",
            "set m to matrix of 1 rows and 1 columns filled with 0",
        ] {
            assert!(vilok::engine::check(declaration).is_err(), "{declaration}");
        }
        assert!(!check.status.success());
        assert!(!run.status.success());
        assert!(run.stdout.is_empty());
    }
}

#[cfg(feature = "candidate-fixed-collections")]
mod candidate {
    use vilok::engine::check;
    fn run(src: &str) -> Result<String, String> {
        let program = check(src)?;
        let mut out = Vec::new();
        program.run(&mut "".as_bytes(), &mut out)?;
        Ok(String::from_utf8(out).unwrap())
    }
    const ARRAY: &str = "set scores to array of 3 numbers filled with 0";
    const MATRIX: &str = "set grid to matrix of 2 rows and 3 columns filled with 0";

    #[test]
    fn exact_size_names_zero_length_and_read_modify_write() {
        let s = "set n to 2.00\nset nums to array of n numbers filled with 1.25\nreplace item n of nums with item 1 of nums + 0.75\nshow item n of nums\nset empty_array to array of 0 text filled with \"λ\"\nshow length of empty_array";
        assert_eq!(run(s).unwrap(), "2\n0\n");
    }

    #[test]
    fn checker_rejects_aliases_wrong_types_shape_changes_and_list_operations() {
        for stmt in [
            "set clone to scores",
            "set clone to copy of scores",
            "add 4 to scores",
            "remove item 2 from scores",
            "clear scores",
            "set scores to array of 4 numbers filled with 0",
            "replace item 1 of scores with \"text\"",
            "show cell 1, 1 of scores",
            "show scores",
            "set other to list of scores, scores",
        ] {
            assert!(check(&format!("{ARRAY}\n{stmt}")).is_err(), "{stmt}");
        }
        for src in [
            "set empty_array to array of 0 text filled with 1",
            "set grid to matrix of 2 rows and 2 columns filled with \"x\"",
            "set grid to array of yes numbers filled with 0",
            "set grid to array of 2 booleans filled with yes",
        ] {
            assert!(check(src).is_err(), "{src}");
        }
        for stmt in [
            "set cell 1, 2 of grid to \"text\"",
            "show item 1 of grid",
            "show cell 1, yes of grid",
            "set mirror to grid",
        ] {
            assert!(check(&format!("{MATRIX}\n{stmt}")).is_err(), "{stmt}");
        }
    }

    #[test]
    fn bad_positions_do_not_change_other_cells_or_truncate() {
        for pos in ["0, 1", "1, 0", "3, 1", "1, 4", "1.5, 2", "-1, 2"] {
            let src = format!(
                "{MATRIX}\nset cell 2, 3 of grid to 7.50\ntry\nset cell {pos} of grid to 999\notherwise\nshow cell 2, 3 of grid\nend try\nshow cell 1, 1 of grid"
            );
            assert_eq!(run(&src).unwrap(), "7.5\n0\n", "{pos}");
        }
        for pos in ["0", "-1", "4", "2.5"] {
            assert!(run(&format!("{ARRAY}\nshow item {pos} of scores")).is_err());
        }
    }

    #[test]
    fn dimensions_checked_before_allocation() {
        for size in ["-1", "0.5", "10001", "9223372036854775807"] {
            assert!(
                run(&format!(
                    "set scores to array of {size} numbers filled with 0"
                ))
                .is_err(),
                "{size}"
            );
        }
        for (r, c) in [
            (0, 1),
            (1, 0),
            (1025, 1),
            (1, 1025),
            (101, 100),
            (i64::MAX, i64::MAX),
        ] {
            assert!(
                run(&format!(
                    "set grid to matrix of {r} rows and {c} columns filled with 1"
                ))
                .is_err()
            );
        }
        assert_eq!(run("set grid to matrix of 100 rows and 100 columns filled with 1\nshow cell 100, 100 of grid").unwrap(),"1\n");
    }

    #[test]
    fn statistics_and_fixed_shapes_coexist_without_kind_coercion() {
        let src = "set ordinary to list of 4, 6, 9, 9
set scores to array of 3 numbers filled with 0
set grid to matrix of 2 rows and 3 columns filled with 0
set cell 2, 3 of grid to median of ordinary
replace item 1 of scores with spread of ordinary
show cell 2, 3 of grid
show item 1 of scores
show modes of ordinary
show ordinary";
        assert_eq!(
            run(src).unwrap(),
            "7.5
5
9
4, 6, 9, 9
"
        );
        for stmt in ["show median of scores", "show modes of scores"] {
            assert!(check(&format!("{ARRAY}\n{stmt}")).is_err(), "{stmt}");
        }
    }

    #[test]
    fn storage_and_cumulative_work_are_shared() {
        let mut src = String::from("set ordinary to list of 1\n");
        for name in ["alpha", "beta", "gamma", "delta", "epsilon"] {
            src.push_str(&format!(
                "set {name} to matrix of 100 rows and 100 columns filled with 1\n"
            ));
        }
        assert!(run(&src).unwrap_err().contains("in total"));
        let src =
            "repeat 108 times\nset array_name to array of 10000 numbers filled with 0\nend repeat";
        assert!(run(src).unwrap_err().contains("list steps"));
    }
}
