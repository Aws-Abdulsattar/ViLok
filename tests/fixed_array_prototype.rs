#![forbid(unsafe_code)]

#[path = "../src/fixed_array_prototype.rs"]
mod fixed_array_prototype;

use fixed_array_prototype::{Error, FixedArray, Kind, Run, Value};
use vilok::decimal::Decimal;

fn n(value: i64) -> Value<'static> {
    Value::Number(Decimal::from(value))
}
fn dec(value: &str) -> Value<'static> {
    Value::Number(Decimal::parse(value).unwrap())
}

#[test]
fn candidate_example_and_bounds() {
    let run = Run::new(5, 30);
    let mut scores = FixedArray::filled(&run, Kind::Number, n(5), n(0)).unwrap();
    assert_eq!(scores.len(), 5);
    for i in 1..=5 {
        assert_eq!(scores.read(n(i)), Ok(n(0)));
    }
    scores.replace(n(3), n(42)).unwrap();
    assert_eq!(scores.read(n(3)), Ok(n(42)));
    scores.replace(n(1), dec("0.125")).unwrap();
    scores.replace(n(5), n(-2)).unwrap();
    assert_eq!(scores.read(n(1)), Ok(dec("0.125")));
    assert_eq!(scores.read(n(5)), Ok(n(-2)));
    assert_eq!(scores.read(n(3)), Ok(n(42)));
    assert_eq!(scores.len(), 5);
}

#[test]
fn invalid_positions_and_wrong_kind_leave_values_unchanged() {
    let run = Run::new(3, 60);
    let mut a = FixedArray::filled(&run, Kind::Text, n(2), Value::Text("old")).unwrap();
    for (index, error) in [
        (n(-2), Error::Index),
        (n(0), Error::Index),
        (n(3), Error::Outside),
        (dec("1.5"), Error::Index),
        (Value::Text("1"), Error::Index),
        (n(i64::MAX), Error::Outside),
    ] {
        assert_eq!(a.read(index), Err(error));
        assert_eq!(a.replace(index, Value::Text("new")), Err(error));
    }
    assert_eq!(a.replace(n(1), n(0)), Err(Error::WrongKind));
    assert_eq!(a.read(n(1)), Ok(Value::Text("old")));
    assert_eq!(a.read(n(2)), Ok(Value::Text("old")));
}

#[test]
fn empty_arrays_still_check_the_declared_type() {
    let run = Run::new(0, 4);
    assert_eq!(
        FixedArray::filled(&run, Kind::Number, n(0), Value::Text("0")).unwrap_err(),
        Error::WrongKind
    );
    let mut a = FixedArray::filled(&run, Kind::Text, n(0), Value::Text("")).unwrap();
    assert_eq!(a.len(), 0);
    assert_eq!(a.read(n(1)), Err(Error::Outside));
    assert_eq!(a.replace(n(1), Value::Text("x")), Err(Error::Outside));
}

#[test]
fn lengths_are_whole_nonnegative_numbers_with_a_host_cap() {
    let run = Run::new(3, 4);
    for len in [n(-1), dec("1.5"), Value::Text("3")] {
        assert_eq!(
            FixedArray::filled(&run, Kind::Number, len, n(0)).unwrap_err(),
            Error::Length
        );
    }
    for len in [n(4), n(i64::MAX)] {
        assert_eq!(
            FixedArray::filled(&run, Kind::Number, len, n(0)).unwrap_err(),
            Error::LengthLimit
        );
    }
    assert_eq!(
        FixedArray::filled(&run, Kind::Number, dec("3.00"), n(0))
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn work_is_shared_and_preflighted_before_allocation() {
    let run = Run::new(usize::MAX, 5);
    let huge = n(i64::from(i32::MAX));
    assert_eq!(
        FixedArray::filled(&run, Kind::Text, huge, Value::Text("é")).unwrap_err(),
        Error::WorkLimit
    );
    assert_eq!(
        FixedArray::filled(&run, Kind::Text, n(2), Value::Text("é")).unwrap_err(),
        Error::WorkLimit
    );
    let first = FixedArray::filled(&run, Kind::Number, n(2), n(7)).unwrap(); // 3 units
    let second = FixedArray::filled(&run, Kind::Number, n(1), n(7)).unwrap(); // 2 units
    assert_eq!(first.read(n(1)), Err(Error::WorkLimit));
    assert_eq!(second.read(n(1)), Err(Error::WorkLimit));
}

#[test]
fn text_is_owned_and_failed_copy_does_not_change_the_old_value() {
    let run = Run::new(2, 13);
    let mut a = {
        let source = String::from("é");
        FixedArray::filled(&run, Kind::Text, n(2), Value::Text(&source)).unwrap() // 7 units
    };
    a.replace(n(1), Value::Text("A")).unwrap(); // 2 units
    assert_eq!(
        a.replace(n(2), Value::Text("expensive")),
        Err(Error::WorkLimit)
    ); // 1 base unit
    assert_eq!(a.read(n(1)), Ok(Value::Text("A")));
    assert_eq!(a.read(n(2)), Ok(Value::Text("é")));
}

#[test]
fn approved_list_still_grows_and_shrinks_and_arrays_follow_build_features() {
    let source = "set scores to list of 0, 0\nadd 42 to scores\nremove item 1 from scores\nshow item 2 of scores\nshow length of scores";
    let mut output = Vec::new();
    vilok::engine::check(source)
        .unwrap()
        .run(&mut std::io::empty(), &mut output)
        .unwrap();
    assert_eq!(output, b"42\n2\n");
    assert_eq!(
        vilok::engine::check("set scores to array of 5 numbers filled with 0").is_ok(),
        cfg!(feature = "candidate-fixed-collections")
    );
}
