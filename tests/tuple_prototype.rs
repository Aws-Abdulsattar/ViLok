#![forbid(unsafe_code)]

#[path = "../src/tuple_prototype.rs"]
mod tuple_prototype;
use tuple_prototype::*;
use vilok::decimal::{self, Decimal};

const LIMITS: Limits = Limits {
    fields: 8,
    text_bytes: 1024,
};
fn num(s: &str) -> Decimal {
    s.parse().expect("valid test decimal")
}
fn slot(value: Scalar<'_>) -> Slot<'_> {
    Slot {
        value,
        mutable: true,
    }
}

#[test]
fn return_heterogeneous_tuple_and_unpack_without_changing_source() {
    let number = Scalar::Number(num("0.100000000000000001"));
    let text = Scalar::Text("kg");
    let tuple = Tuple::new(&[number, text, Scalar::Boolean(true)], &LIMITS).unwrap();
    ResultKind::Tuple(&[Kind::Number, Kind::Text, Kind::Boolean])
        .check(Returned::Tuple(&tuple))
        .unwrap();
    let mut frame = [
        slot(Scalar::Text("")),
        slot(Scalar::Boolean(false)),
        slot(Scalar::Number(num("0"))),
    ];
    tuple
        .unpack(&[Some(2), Some(0), Some(1)], &mut frame)
        .unwrap();
    assert_eq!(
        frame,
        [slot(text), slot(Scalar::Boolean(true)), slot(number)]
    );
    frame[2].value = Scalar::Number(num("0"));
    assert_ne!(frame[2].value, tuple.at(num("1")).unwrap());
    assert_eq!(tuple.at(num("1")).unwrap(), number);
    assert_eq!(tuple.at(num("3")).unwrap(), Scalar::Boolean(true));
    assert_eq!(tuple.at(num("2")).unwrap(), text);
}

#[test]
fn rejects_wrong_tuple_lengths_and_enforces_host_and_absolute_arity_before_copy() {
    let field = Scalar::Boolean(false);
    for count in 0..=1 {
        assert_eq!(
            Tuple::new(&[field; 1][..count], &LIMITS),
            Err(Error::TooFewFields)
        );
    }
    let restrictive = Limits {
        fields: 2,
        text_bytes: 0,
    };
    assert!(Tuple::new(&[field; 2], &restrictive).is_ok());
    assert_eq!(
        Tuple::new(&[field; 3], &restrictive),
        Err(Error::FieldLimit)
    );
    let permissive = Limits {
        fields: usize::MAX,
        text_bytes: usize::MAX,
    };
    assert!(Tuple::new(&[field; 8], &permissive).is_ok());
    assert_eq!(Tuple::new(&[field; 9], &permissive), Err(Error::FieldLimit));
}

#[test]
fn charges_combined_utf8_bytes_and_cannot_raise_absolute_ceiling() {
    let two = [Scalar::Text("é"), Scalar::Text("é")];
    assert!(
        Tuple::new(
            &two,
            &Limits {
                fields: 2,
                text_bytes: 4
            }
        )
        .is_ok()
    );
    assert_eq!(
        Tuple::new(
            &two,
            &Limits {
                fields: 2,
                text_bytes: 3
            }
        ),
        Err(Error::TextLimit)
    );
    let kib = "x".repeat(1024);
    let permissive = Limits {
        fields: usize::MAX,
        text_bytes: usize::MAX,
    };
    assert!(Tuple::new(&[Scalar::Text(&kib), Scalar::Text("")], &permissive).is_ok());
    assert_eq!(
        Tuple::new(&[Scalar::Text(&kib), Scalar::Text("x")], &permissive),
        Err(Error::TextLimit)
    );
}

#[test]
fn positions_are_one_based_integral_and_never_wrap() {
    let pair = Tuple::new(&[Scalar::Text("a"), Scalar::Text("b")], &LIMITS).unwrap();
    assert_eq!(pair.at(num("2.00")), Ok(Scalar::Text("b")));
    for bad in ["0", "-1", "1.1", "3", "9223372036854775807"] {
        assert_eq!(pair.at(num(bad)), Err(Error::InvalidPosition), "{bad}");
    }
}

#[test]
fn any_invalid_destination_leaves_every_slot_untouched() {
    let zero = Scalar::Number(num("0"));
    let pair = Tuple::new(&[Scalar::Number(num("9")), Scalar::Text("after")], &LIMITS).unwrap();
    let initial = [
        slot(zero),
        slot(Scalar::Text("before")),
        Slot {
            value: Scalar::Text("constant"),
            mutable: false,
        },
    ];
    for (targets, err) in [
        (&[Some(0)][..], Error::WrongArity),
        (&[Some(0), None][..], Error::UnknownTarget { position: 2 }),
        (
            &[Some(0), Some(3)][..],
            Error::UnknownTarget { position: 2 },
        ),
        (
            &[Some(0), Some(0)][..],
            Error::DuplicateTarget { position: 2 },
        ),
        (
            &[Some(0), Some(2)][..],
            Error::ReadOnlyTarget { position: 2 },
        ),
        (&[Some(1), Some(0)][..], Error::WrongKind { position: 1 }),
    ] {
        let mut frame = initial;
        assert_eq!(pair.unpack(targets, &mut frame), Err(err));
        assert_eq!(frame, initial);
    }
    let mut frame = [slot(zero), slot(zero)];
    assert_eq!(
        pair.unpack(&[Some(0), Some(1)], &mut frame),
        Err(Error::WrongKind { position: 2 })
    );
    assert_eq!(frame, [slot(zero), slot(zero)]);
}

#[test]
fn display_and_equality_consider_exact_values_types_and_order() {
    let n = Scalar::Number(num("1.00"));
    let s = Scalar::Text("x, \"y\"\n");
    let a = Tuple::new(&[n, s], &LIMITS).unwrap();
    let equal = Tuple::new(
        &[Scalar::Number(num("1")), s],
        &Limits {
            fields: 2,
            text_bytes: 12,
        },
    )
    .unwrap();
    assert_eq!(a, equal);
    assert_eq!(a.to_string(), "(1, \"x, \\\"y\\\"\\n\")");
    assert_ne!(a, Tuple::new(&[s, n], &LIMITS).unwrap());
    assert_ne!(a, Tuple::new(&[Scalar::Text("1"), s], &LIMITS).unwrap());
    assert_ne!(a, Tuple::new(&[n, s, n], &LIMITS).unwrap());
}

#[test]
fn check_return_type_before_passing_results_to_caller() {
    let flag = Scalar::Boolean(false);
    let pair = Tuple::new(&[flag, Scalar::Text("n/a")], &LIMITS).unwrap();
    let got = || Returned::Tuple(&pair);
    assert_eq!(
        ResultKind::One(Kind::Boolean).check(Returned::One(flag)),
        Ok(())
    );
    assert_eq!(
        ResultKind::One(Kind::Number).check(Returned::One(flag)),
        Err(Error::WrongKind { position: 1 })
    );
    assert_eq!(
        ResultKind::One(Kind::Boolean).check(got()),
        Err(Error::WrongReturnShape)
    );
    assert_eq!(
        ResultKind::Tuple(&[Kind::Boolean, Kind::Text]).check(Returned::One(flag)),
        Err(Error::WrongReturnShape)
    );
    assert_eq!(
        ResultKind::Tuple(&[Kind::Boolean]).check(got()),
        Err(Error::WrongArity)
    );
    assert_eq!(
        ResultKind::Tuple(&[Kind::Boolean, Kind::Number]).check(got()),
        Err(Error::WrongKind { position: 2 })
    );
}
