#![forbid(unsafe_code)]

#[path = "../src/task_result_prototype.rs"]
mod task_result_prototype;

use task_result_prototype::*;
use vilok::{
    decimal::Decimal,
    task::{TaskKind, TaskValue},
};

fn limits() -> Limits {
    Limits {
        nodes: 10,
        steps: 10,
        text_bytes: 12,
    }
}
fn inspect(next: usize) -> Node {
    Node::Inspect {
        success: Some(Read::Value),
        failure: Some(Read::Reason),
        next,
    }
}

#[test]
fn decimal_survives_the_round_trip_without_float_conversion() {
    let nodes = [inspect(1), Node::End];
    let program = check(&nodes, TaskKind::Decimal, limits()).unwrap();
    let price = TaskValue::Decimal(Decimal::parse("37.010001").unwrap());
    let mut out = None;
    program
        .run_into(Ok(Returned::Success(price.clone())), true, &mut out)
        .unwrap();
    assert_eq!(out, Some(price));
}

#[test]
fn validation_reason_is_data_and_the_caller_can_read_it() {
    let nodes = [inspect(1), Node::End];
    let program = check(&nodes, TaskKind::Number, limits()).unwrap();
    let mut out = None;
    program
        .run_into(
            Ok(Returned::Failure("not a number".into())),
            false,
            &mut out,
        )
        .unwrap();
    assert_eq!(out, Some(TaskValue::text("not a number")));
    program
        .run_into(
            Ok(Returned::Success(TaskValue::Number(i64::MIN))),
            true,
            &mut out,
        )
        .unwrap();
    assert_eq!(out, Some(TaskValue::Number(i64::MIN)));
}

#[test]
fn wrong_arm_and_absent_arm_are_rejected_before_execution() {
    for (success, failure, error) in [
        (
            Some(Read::Reason),
            Some(Read::Reason),
            Invalid::WrongProjection,
        ),
        (
            Some(Read::Value),
            Some(Read::Value),
            Invalid::WrongProjection,
        ),
        (Some(Read::Value), None, Invalid::MissingArm),
        (None, Some(Read::Reason), Invalid::MissingArm),
    ] {
        let code = [
            Node::Inspect {
                success,
                failure,
                next: 1,
            },
            Node::End,
        ];
        assert_eq!(
            check(&code, TaskKind::Number, limits()).unwrap_err(),
            Error::Invalid(error)
        );
    }
}

#[test]
fn control_flow_joins_cannot_drop_or_double_consume_a_result() {
    let fork = Node::Fork { yes: 1, no: 2 };
    for (code, error) in [
        (vec![Node::End], Invalid::Unhandled),
        (vec![fork, inspect(2), Node::End], Invalid::Unhandled),
        (
            vec![fork, inspect(2), inspect(3), Node::End],
            Invalid::AlreadyHandled,
        ),
        (
            vec![Node::Fork { yes: 1, no: 3 }, Node::End],
            Invalid::BadTarget,
        ),
        (
            vec![Node::Fork { yes: 0, no: 1 }, Node::End],
            Invalid::BadTarget,
        ),
    ] {
        assert_eq!(
            check(&code, TaskKind::Text, limits()).unwrap_err(),
            Error::Invalid(error)
        );
    }
}

#[test]
fn both_paths_may_handle_independently_then_join() {
    let code = [
        Node::Fork { yes: 1, no: 2 },
        inspect(3),
        inspect(3),
        Node::End,
    ];
    let checked = check(&code, TaskKind::Text, limits()).unwrap();
    for predicate in [false, true] {
        let mut out = None;
        checked
            .run_into(
                Ok(Returned::Success(TaskValue::text(""))),
                predicate,
                &mut out,
            )
            .unwrap();
        assert_eq!(out, Some(TaskValue::text("")));
    }
}

#[test]
fn fatal_limits_and_wrong_success_kind_do_not_write_a_partial_value() {
    let code = [inspect(1), Node::End];
    let checked = check(&code, TaskKind::Text, limits()).unwrap();
    let sentinel = Some(TaskValue::text("previous"));
    let mut out = sentinel.clone();
    for (input, error) in [
        (
            Err(Stop::HostCancelled),
            Error::Stopped(Stop::HostCancelled),
        ),
        (
            Ok(Returned::Success(TaskValue::Number(2))),
            Error::Invalid(Invalid::WrongReturnKind),
        ),
        (
            Ok(Returned::Failure("é".repeat(7))),
            Error::Stopped(Stop::TextBytes),
        ),
        (
            Ok(Returned::Success(TaskValue::text("é".repeat(7)))),
            Error::Stopped(Stop::TextBytes),
        ),
    ] {
        assert_eq!(checked.run_into(input, true, &mut out), Err(error));
        assert_eq!(out, sentinel);
    }
    let exact = "é".repeat(6);
    checked
        .run_into(Ok(Returned::Failure(exact.clone())), true, &mut out)
        .unwrap();
    assert_eq!(out, Some(TaskValue::text(exact)));
}

#[test]
fn step_limit_applies_even_after_the_branch_computed_its_value() {
    let code = [inspect(1), Node::End];
    let mut bound = limits();
    bound.nodes = 1;
    assert_eq!(
        check(&code, TaskKind::Number, bound).unwrap_err(),
        Error::Stopped(Stop::Nodes)
    );
    bound.nodes = 2;
    bound.steps = 1;
    let program = check(&code, TaskKind::Number, bound).unwrap();
    let mut out = Some(TaskValue::Number(17));
    assert_eq!(
        program.run_into(Ok(Returned::Failure("bad".into())), true, &mut out),
        Err(Error::Stopped(Stop::Steps))
    );
    assert_eq!(out, Some(TaskValue::Number(17)));
}

#[test]
fn all_task_exits_are_checked_before_a_call_including_the_unchosen_side() {
    let ok = Returned::Success(TaskValue::Number(7));
    let wrong = Returned::Success(TaskValue::text("7"));
    let fork = || TaskNode::Fork { yes: 1, no: 2 };
    for (other, expected) in [
        (TaskNode::FallThrough, Invalid::MissingReturn),
        (TaskNode::Return(&wrong), Invalid::WrongReturnKind),
    ] {
        let body = [fork(), TaskNode::Return(&ok), other];
        assert_eq!(
            check_task(&body, TaskKind::Number, limits()).err(),
            Some(Error::Invalid(expected))
        );
    }
}

#[test]
fn actual_call_preserves_reason_or_value_and_shares_steps_with_caller() {
    let ok = Returned::Success(TaskValue::Number(11));
    let err = Returned::Failure("negative".to_owned());
    let body = [
        TaskNode::Fork { yes: 1, no: 2 },
        TaskNode::Return(&ok),
        TaskNode::Return(&err),
    ];
    let task = check_task(&body, TaskKind::Number, limits()).unwrap();
    let nodes = [inspect(1), Node::End];
    let mut bound = limits();
    bound.steps = 4;
    let caller = check(&nodes, TaskKind::Number, bound).unwrap();
    let mut out = None;
    caller.call_into(&task, true, &mut out).unwrap();
    assert_eq!(out, Some(TaskValue::Number(11)));
    caller.call_into(&task, false, &mut out).unwrap();
    assert_eq!(out, Some(TaskValue::text("negative")));
    bound.steps = 3;
    let caller = check(&nodes, TaskKind::Number, bound).unwrap();
    assert_eq!(
        caller.call_into(&task, true, &mut out),
        Err(Error::Stopped(Stop::Steps))
    );
    assert_eq!(out, Some(TaskValue::text("negative")));
}
