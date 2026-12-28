#![forbid(unsafe_code)]

mod decimal {
    pub use vilok::decimal::Decimal;
}

#[path = "../src/queue_prototype.rs"]
mod queue_prototype;

use queue_prototype::{Error, Kind, Mode, Queue, Value};
use vilok::decimal::Decimal;

fn text(s: &str) -> Value {
    Value::Text(s.to_owned())
}

#[test]
fn fifo_keeps_duplicates_and_reuses_slots() {
    let mut q = Queue::new(Mode::Fifo, Kind::Text, 2, 12);
    q.enqueue(text("first"), None).unwrap();
    q.enqueue(text("second"), None).unwrap();
    assert_eq!(q.dequeue(), Ok(text("first")));
    q.enqueue(text("second"), None).unwrap();
    assert_eq!(q.dequeue(), Ok(text("second")));
    assert_eq!(q.dequeue(), Ok(text("second")));
    assert_eq!(q.dequeue(), Err(Error::Empty));
}

#[test]
fn higher_priorities_first_with_stable_decimal_ties() {
    let mut q = Queue::new(Mode::Priority, Kind::Text, 4, 4);
    for (s, p) in [("a", "1.5"), ("b", "-2"), ("c", "1.50"), ("d", "2")] {
        q.enqueue(text(s), Some(Decimal::parse(p).unwrap()))
            .unwrap();
    }
    for s in ["d", "a", "c", "b"] {
        assert_eq!(q.dequeue(), Ok(text(s)));
    }
}

#[test]
fn full_priority_queue_never_evicts_or_reorders() {
    let mut q = Queue::new(Mode::Priority, Kind::Number, 2, 0);
    for n in [1, 2] {
        q.enqueue(Value::Number(Decimal::from(n)), Some(Decimal::from(n)))
            .unwrap();
    }
    assert_eq!(
        q.enqueue(Value::Number(Decimal::from(3)), Some(Decimal::from(9))),
        Err(Error::Full)
    );
    for n in [2, 1] {
        assert_eq!(q.dequeue(), Ok(Value::Number(Decimal::from(n))));
    }
    assert_eq!(q.dequeue(), Err(Error::Empty));
}

#[test]
fn zero_capacity_is_always_full_and_empty() {
    let mut q = Queue::new(Mode::Fifo, Kind::Boolean, 0, 0);
    assert_eq!(q.enqueue(Value::Boolean(true), None), Err(Error::Full));
    assert_eq!(q.dequeue(), Err(Error::Empty));
}

#[test]
fn wrong_kind_and_empty_removal_preserve_queue_type_and_space() {
    let mut q = Queue::new(Mode::Fifo, Kind::Boolean, 1, 0);
    assert_eq!(q.dequeue(), Err(Error::Empty));
    assert_eq!(q.enqueue(text("yes"), None), Err(Error::WrongKind));
    q.enqueue(Value::Boolean(true), None).unwrap();
    assert_eq!(q.dequeue(), Ok(Value::Boolean(true)));
    assert_eq!(q.enqueue(text("no"), None), Err(Error::WrongKind));
}

#[test]
fn missing_or_unexpected_priority_does_not_use_capacity() {
    let p = Some(Decimal::from(0));
    for (mode, invalid, valid) in [(Mode::Priority, None, p), (Mode::Fifo, p, None)] {
        let mut q = Queue::new(mode, Kind::Text, 1, 1);
        assert_eq!(q.enqueue(text("x"), invalid), Err(Error::WrongMode));
        q.enqueue(text("y"), valid).unwrap();
        assert_eq!(q.dequeue(), Ok(text("y")));
    }
}

#[test]
fn utf8_budget_is_atomic_and_released_on_removal() {
    let mut q = Queue::new(Mode::Fifo, Kind::Text, 2, 3);
    q.enqueue(text("é"), None).unwrap();
    assert_eq!(q.enqueue(text("é"), None), Err(Error::TextLimit));
    q.enqueue(text("a"), None).unwrap();
    assert_eq!(q.dequeue(), Ok(text("é")));
    q.enqueue(text("é"), None).unwrap();
    assert_eq!(q.dequeue(), Ok(text("a")));
    assert_eq!(q.dequeue(), Ok(text("é")));
}

#[test]
fn accounting_tokens_follow_priority_order_and_preflight_is_read_only() {
    let mut q = Queue::with_token(Mode::Priority, Kind::Number, 2, 0);
    assert!(q.is_empty());
    q.enqueue_owned(
        Value::Number(Decimal::from(1)),
        Some(Decimal::from(1)),
        "first",
    )
    .unwrap();
    q.enqueue_owned(
        Value::Number(Decimal::from(2)),
        Some(Decimal::from(2)),
        "second",
    )
    .unwrap();
    assert_eq!(q.len(), 2);
    assert_eq!(q.front(), Some(&Value::Number(Decimal::from(2))));
    assert_eq!(
        q.preflight(Kind::Number, 0, Some(Decimal::from(3))),
        Err(Error::Full)
    );
    assert_eq!(
        q.dequeue_owned(),
        Ok((Value::Number(Decimal::from(2)), "second"))
    );
    assert_eq!(
        q.dequeue_owned(),
        Ok((Value::Number(Decimal::from(1)), "first"))
    );
}
