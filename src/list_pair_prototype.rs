#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairErrorKind {
    LengthMismatch,
    ItemLimitExceeded,
    StepLimitExceeded,
    AllocationFailed,
    IndexOverflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairError {
    pub kind: PairErrorKind,
    pub message: String,
}

impl PairError {
    fn new(kind: PairErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
    pub fn is_uncatchable(&self) -> bool {
        matches!(
            self.kind,
            PairErrorKind::ItemLimitExceeded
                | PairErrorKind::StepLimitExceeded
                | PairErrorKind::AllocationFailed
                | PairErrorKind::IndexOverflow
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairLimits {
    pub max_items: usize,
    pub max_steps: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    Text,
    Int,
    Decimal,
    Bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedList<T> {
    kind: ValueKind,
    items: Vec<T>,
}

impl<T> TypedList<T> {
    pub fn new(kind: ValueKind, items: Vec<T>) -> Self {
        Self { kind, items }
    }
    pub fn kind(&self) -> ValueKind {
        self.kind
    }
    pub fn items(&self) -> &[T] {
        &self.items
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairList<A, B> {
    left_kind: ValueKind,
    right_kind: ValueKind,
    pairs: Vec<(A, B)>,
}

impl<A, B> PairList<A, B> {
    pub fn left_kind(&self) -> ValueKind {
        self.left_kind
    }
    pub fn right_kind(&self) -> ValueKind {
        self.right_kind
    }
    pub fn pairs(&self) -> &[(A, B)] {
        &self.pairs
    }
}

pub fn zip_lists<A: Clone, B: Clone>(
    left: &TypedList<A>,
    right: &TypedList<B>,
    limits: PairLimits,
) -> Result<PairList<A, B>, PairError> {
    let ln = left.items.len();
    let rn = right.items.len();
    if ln != rn {
        return Err(PairError::new(
            PairErrorKind::LengthMismatch,
            format!("cannot zip lists of different lengths ({ln} vs {rn})"),
        ));
    }
    if ln > limits.max_items {
        return Err(PairError::new(
            PairErrorKind::ItemLimitExceeded,
            format!("zip length {ln} exceeds max_items ({})", limits.max_items),
        ));
    }
    if ln > limits.max_steps {
        return Err(PairError::new(
            PairErrorKind::StepLimitExceeded,
            format!("zip exceeded max_steps ({})", limits.max_steps),
        ));
    }
    let mut pairs = Vec::new();
    pairs.try_reserve_exact(ln).map_err(|_| {
        PairError::new(
            PairErrorKind::AllocationFailed,
            "failed to preallocate zipped pair list",
        )
    })?;
    for (a, b) in left.items.iter().zip(right.items.iter()) {
        pairs.push((a.clone(), b.clone()));
    }
    Ok(PairList {
        left_kind: left.kind,
        right_kind: right.kind,
        pairs,
    })
}

pub fn enumerate_list<T: Clone>(
    input: &TypedList<T>,
    limits: PairLimits,
) -> Result<PairList<usize, T>, PairError> {
    let n = input.items.len();
    if n > limits.max_items {
        return Err(PairError::new(
            PairErrorKind::ItemLimitExceeded,
            format!(
                "enumerate length {n} exceeds max_items ({})",
                limits.max_items
            ),
        ));
    }
    if n > limits.max_steps {
        return Err(PairError::new(
            PairErrorKind::StepLimitExceeded,
            format!("enumerate exceeded max_steps ({})", limits.max_steps),
        ));
    }
    let mut pairs = Vec::new();
    pairs.try_reserve_exact(n).map_err(|_| {
        PairError::new(
            PairErrorKind::AllocationFailed,
            "failed to preallocate enumerated pair list",
        )
    })?;
    for (i, item) in input.items.iter().enumerate() {
        let idx = i.checked_add(1).ok_or_else(|| {
            PairError::new(PairErrorKind::IndexOverflow, "one-based index overflow")
        })?;
        pairs.push((idx, item.clone()));
    }
    Ok(PairList {
        left_kind: ValueKind::Int,
        right_kind: input.kind,
        pairs,
    })
}
