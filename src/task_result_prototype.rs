#![forbid(unsafe_code)]
//! Proposed typed task results (#123); compiled by the integration harness only.
use vilok::task::{TaskKind, TaskValue};

/// Exactly one typed success payload or one ordinary validation explanation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Returned {
    Success(TaskValue),
    Failure(String),
}

/// Host-selected limits; these cannot be changed by the checked program.
#[derive(Debug, Copy, Clone)]
pub struct Limits {
    pub nodes: usize,
    pub steps: usize,
    pub text_bytes: usize,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Stop {
    Steps,
    Nodes,
    TextBytes,
    HostCancelled,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Invalid {
    MissingArm,
    WrongProjection,
    Unhandled,
    AlreadyHandled,
    BadTarget,
    WrongReturnKind,
    MissingReturn,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Error {
    Invalid(Invalid),
    Stopped(Stop),
}

#[derive(Debug, Copy, Clone)]
pub enum Read {
    Value,
    Reason,
}

/// Forward successors allow a linear, iterative all-path check; no AST recursion.
/// All nodes model a single bound result. A fork represents an ordinary if/otherwise.
#[derive(Debug, Copy, Clone)]
pub enum Node {
    Fork {
        yes: usize,
        no: usize,
    },
    Inspect {
        success: Option<Read>,
        failure: Option<Read>,
        next: usize,
    },
    End,
}

const PENDING: u8 = 1;
const HANDLED: u8 = 2;

#[derive(Debug)]
pub struct Checked<'a> {
    code: &'a [Node],
    kind: TaskKind,
    limits: Limits,
}

/// Both edges are visited even if the runtime predicate always takes the first.
/// A join preserves *all* incoming states instead of treating one checked path as enough.
pub fn check(code: &[Node], kind: TaskKind, limits: Limits) -> Result<Checked<'_>, Error> {
    if code.len() > limits.nodes {
        return Err(Error::Stopped(Stop::Nodes));
    }
    if code.is_empty() {
        return Err(Error::Invalid(Invalid::Unhandled));
    }
    let mut incoming = vec![0u8; code.len()];
    incoming[0] = PENDING;
    for (i, node) in code.iter().enumerate() {
        let state = incoming[i];
        if state == 0 {
            continue;
        }
        let mut edge = |target: usize, new_state: u8| {
            if target <= i || target >= code.len() {
                return Err(Error::Invalid(Invalid::BadTarget));
            }
            incoming[target] |= new_state;
            Ok(())
        };
        match *node {
            Node::Fork { yes, no } => {
                edge(yes, state)?;
                edge(no, state)?;
            }
            Node::Inspect {
                success,
                failure,
                next,
            } => {
                if state & HANDLED != 0 {
                    return Err(Error::Invalid(Invalid::AlreadyHandled));
                }
                match (success, failure) {
                    (None, _) | (_, None) => return Err(Error::Invalid(Invalid::MissingArm)),
                    (Some(Read::Value), Some(Read::Reason)) => edge(next, HANDLED)?,
                    _ => return Err(Error::Invalid(Invalid::WrongProjection)),
                }
            }
            Node::End if state & PENDING != 0 => return Err(Error::Invalid(Invalid::Unhandled)),
            Node::End => {}
        }
    }
    Ok(Checked { code, kind, limits })
}

impl Checked<'_> {
    /// Model the branch's single display as an output slot. Commit only on completion.
    /// The host can stop the task before it returns; a stop never becomes failure text.
    pub fn run_into(
        &self,
        task: Result<Returned, Stop>,
        predicate: bool,
        output: &mut Option<TaskValue>,
    ) -> Result<(), Error> {
        let result = task.map_err(Error::Stopped)?;
        self.inspect_into(&result, predicate, output, self.limits.steps)
    }

    fn inspect_into(
        &self,
        result: &Returned,
        predicate: bool,
        output: &mut Option<TaskValue>,
        mut steps: usize,
    ) -> Result<(), Error> {
        match result {
            Returned::Success(v) if v.kind() != self.kind => {
                return Err(Error::Invalid(Invalid::WrongReturnKind));
            }
            Returned::Success(TaskValue::Text(s)) if s.len() > self.limits.text_bytes => {
                return Err(Error::Stopped(Stop::TextBytes));
            }
            Returned::Failure(s) if s.len() > self.limits.text_bytes => {
                return Err(Error::Stopped(Stop::TextBytes));
            }
            _ => {}
        }
        let mut at = 0;
        let mut candidate = None;
        loop {
            steps = steps.checked_sub(1).ok_or(Error::Stopped(Stop::Steps))?;
            match self.code[at] {
                Node::Fork { yes, no } => at = if predicate { yes } else { no },
                Node::Inspect { next, .. } => {
                    candidate = Some(match result {
                        Returned::Success(v) => v.clone(),
                        Returned::Failure(reason) => TaskValue::text(reason),
                    });
                    at = next;
                }
                Node::End => {
                    *output = candidate;
                    return Ok(());
                }
            }
        }
    }
}

/// Return-path IR for one proposed task. An ordinary conditional chooses a successor;
/// every reachable leaf must explicitly return, including on the untaken branch.
pub enum TaskNode<'a> {
    Fork { yes: usize, no: usize },
    Return(&'a Returned),
    FallThrough,
}

pub struct CheckedTask<'a> {
    code: &'a [TaskNode<'a>],
    kind: TaskKind,
}

pub fn check_task<'a>(
    code: &'a [TaskNode<'a>],
    kind: TaskKind,
    limits: Limits,
) -> Result<CheckedTask<'a>, Error> {
    if code.len() > limits.nodes {
        return Err(Error::Stopped(Stop::Nodes));
    }
    if code.is_empty() {
        return Err(Error::Invalid(Invalid::MissingReturn));
    }
    let mut reachable = vec![false; code.len()];
    reachable[0] = true;
    for (i, node) in code.iter().enumerate() {
        if !reachable[i] {
            continue;
        }
        match node {
            TaskNode::Fork { yes, no } => {
                for target in [*yes, *no] {
                    if target <= i || target >= code.len() {
                        return Err(Error::Invalid(Invalid::BadTarget));
                    }
                    reachable[target] = true;
                }
            }
            TaskNode::FallThrough => return Err(Error::Invalid(Invalid::MissingReturn)),
            TaskNode::Return(Returned::Success(value)) if value.kind() != kind => {
                return Err(Error::Invalid(Invalid::WrongReturnKind));
            }
            TaskNode::Return(_) => {}
        }
    }
    Ok(CheckedTask { code, kind })
}

impl Checked<'_> {
    /// One shared step allowance covers task execution and caller inspection.
    pub fn call_into(
        &self,
        task: &CheckedTask<'_>,
        predicate: bool,
        out: &mut Option<TaskValue>,
    ) -> Result<(), Error> {
        if task.kind != self.kind {
            return Err(Error::Invalid(Invalid::WrongReturnKind));
        }
        let mut steps = self.limits.steps;
        let mut at = 0;
        loop {
            steps = steps.checked_sub(1).ok_or(Error::Stopped(Stop::Steps))?;
            match &task.code[at] {
                TaskNode::Fork { yes, no } => at = if predicate { *yes } else { *no },
                TaskNode::Return(value) => return self.inspect_into(value, predicate, out, steps),
                TaskNode::FallThrough => return Err(Error::Invalid(Invalid::MissingReturn)),
            }
        }
    }
}
