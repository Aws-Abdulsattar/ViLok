#![forbid(unsafe_code)]

#[path = "../src/named_task_prototype.rs"]
mod named_task_prototype;
use named_task_prototype::{
    Argument, Error, Kind::*, Limits, Literal, Parameter, Signature, Slot::*,
};

fn limits() -> Limits {
    Limits {
        inputs: 32,
        name_bytes: 64,
        literal_bytes: 128,
    }
}
fn p<'a>(
    name: &'a str,
    kind: named_task_prototype::Kind,
    default: Option<&'a str>,
) -> Parameter<'a> {
    Parameter {
        name,
        kind,
        default,
    }
}
fn a(label: Option<&str>, kind: named_task_prototype::Kind) -> Argument<'_> {
    Argument { label, kind }
}

#[test]
fn named_reordering_and_positional_compatibility() {
    let sig = Signature::check(
        &[p("price", Number, None), p("quantity", Number, Some("3"))],
        limits(),
    )
    .unwrap();
    assert_eq!(
        sig.bind(&[a(Some("quantity"), Number), a(Some("price"), Number)])
            .unwrap(),
        [Supplied(1), Supplied(0)]
    );
    assert_eq!(
        sig.bind(&[a(None, Number), a(None, Number)]).unwrap(),
        [Supplied(0), Supplied(1)]
    );
    assert_eq!(
        sig.bind(&[a(None, Number)]).unwrap(),
        [Supplied(0), Default(Literal::Number("3".parse().unwrap()))]
    );
}
#[test]
fn omitted_named_defaults_and_frame_plans_are_independent() {
    let sig = Signature::check(
        &[
            p("name", Text, Some("\"a, b\"")),
            p("active", Boolean, Some("no")),
        ],
        limits(),
    )
    .unwrap();
    let mut first = sig.bind(&[a(Some("active"), Boolean)]).unwrap();
    assert_eq!(first, [Default(Literal::Text("a, b")), Supplied(0)]);
    first[0] = Supplied(1);
    assert_eq!(
        sig.bind(&[]).unwrap(),
        [
            Default(Literal::Text("a, b")),
            Default(Literal::Boolean(false))
        ]
    );
    assert_eq!(first[0], Supplied(1));
}
#[test]
fn calls_cannot_mix_repeat_omit_or_mistype_inputs() {
    let sig = Signature::check(&[p("x", Number, None), p("y", Text, None)], limits()).unwrap();
    assert_eq!(sig.bind(&[a(Some("z"), Text)]), Err(Error::UnknownName(0)));
    assert_eq!(
        sig.bind(&[a(Some("x"), Number), a(Some("x"), Number)]),
        Err(Error::RepeatedArgument(1))
    );
    assert_eq!(
        sig.bind(&[a(None, Number), a(Some("y"), Text)]),
        Err(Error::MixedArguments(1))
    );
    assert_eq!(sig.bind(&[a(Some("y"), Text)]), Err(Error::Missing(0)));
    assert_eq!(sig.bind(&[a(Some("x"), Boolean)]), Err(Error::WrongKind(0)));
    assert_eq!(
        sig.bind(&[a(None, Number), a(None, Text), a(None, Number)]),
        Err(Error::TooManyArguments)
    );
}
#[test]
fn declarations_are_checked_even_if_defaults_would_not_be_used() {
    assert_eq!(
        Signature::check(&[p("x", Number, None), p("x", Number, None)], limits()).unwrap_err(),
        Error::DuplicateParameter(1)
    );
    assert_eq!(
        Signature::check(&[p("x", Number, Some("1")), p("y", Text, None)], limits()).unwrap_err(),
        Error::RequiredAfterDefault(1)
    );
    for (kind, bad) in [
        (Number, "price"),
        (Number, "1 + 2"),
        (Number, "no"),
        (Boolean, "true"),
        (Text, "\"bad\"text\""),
        (Text, "\"a\nb\""),
    ] {
        assert_eq!(
            Signature::check(&[p("x", kind, Some(bad))], limits()).unwrap_err(),
            Error::InvalidDefault(0)
        );
    }
}
#[test]
fn host_budgets_are_checked_before_lookup_or_parsing() {
    let l = Limits {
        inputs: 1,
        name_bytes: 1,
        literal_bytes: 2,
    };
    assert_eq!(
        Signature::check(&[p("x", Boolean, Some("yes"))], l).unwrap_err(),
        Error::Limit
    );
    assert_eq!(
        Signature::check(&[p("xx", Number, None)], l).unwrap_err(),
        Error::Limit
    );
    let sig = Signature::check(&[p("x", Boolean, Some("no"))], l).unwrap();
    assert_eq!(sig.bind(&[a(Some("xx"), Boolean)]), Err(Error::Limit));
    assert_eq!(
        sig.bind(&[a(None, Boolean), a(None, Boolean)]),
        Err(Error::Limit)
    );
    assert_eq!(
        Signature::check(&[], Limits { inputs: 0, ..l })
            .unwrap()
            .bind(&[])
            .unwrap(),
        []
    );
}
#[test]
fn current_engine_keeps_caller_and_positional_task_locals_separate() {
    let program = vilok::engine::check("set price to 99\nset total to sum_bill using 3, 4\nshow total\nshow price\ntask sum_bill using price as number, quantity as number\n    set result to price + quantity\n    give back result\nend task").unwrap();
    let mut output = Vec::new();
    program.run(&mut std::io::empty(), &mut output).unwrap();
    assert_eq!(String::from_utf8(output).unwrap(), "7\n99\n");
}
