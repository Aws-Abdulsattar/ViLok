#![forbid(unsafe_code)]

use std::fmt;

use crate::decimal::Decimal;

const HARD_MAX_DEPTH: usize = 16;
const HARD_MAX_ITEMS_PER_COLLECTION: usize = 10_000;
const HARD_MAX_VALUES: usize = 50_000;
const HARD_MAX_TEXT_BYTES: usize = 1_048_576;
const HARD_MAX_WORK: usize = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    TypeMismatch,
    NestingLimit,
    ItemLimit,
    ValueLimit,
    TextLimit,
    WorkLimit,
    AllocationFailed,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CollectionError {
    kind: ErrorKind,
    path: Vec<usize>,
    detail: String,
}

impl CollectionError {
    fn new(kind: ErrorKind, path: &[usize], detail: impl Into<String>) -> Self {
        Self {
            kind,
            path: path.to_vec(),
            detail: detail.into(),
        }
    }

    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    pub fn is_resource_limit(&self) -> bool {
        !matches!(self.kind, ErrorKind::TypeMismatch)
    }
}

impl fmt::Display for CollectionError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.path.is_empty() {
            write!(out, "{}", self.detail)
        } else {
            write!(out, "At ")?;
            for (index, item) in self.path.iter().enumerate() {
                if index > 0 {
                    write!(out, ", nested ")?;
                }
                write!(out, "item {}", item + 1)?;
            }
            write!(out, ": {}", self.detail)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalarKind {
    Text,
    Number,
    Boolean,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValueType {
    scalar: ScalarKind,
    collection_depth: u8,
}

impl ValueType {
    pub const fn text() -> Self {
        Self {
            scalar: ScalarKind::Text,
            collection_depth: 0,
        }
    }

    pub const fn number() -> Self {
        Self {
            scalar: ScalarKind::Number,
            collection_depth: 0,
        }
    }

    pub const fn boolean() -> Self {
        Self {
            scalar: ScalarKind::Boolean,
            collection_depth: 0,
        }
    }

    pub fn list_of(item_type: Self) -> Result<Self, CollectionError> {
        let depth = item_type.collection_depth.checked_add(1);
        if depth.is_none_or(|depth| usize::from(depth) > HARD_MAX_DEPTH) {
            return Err(CollectionError::new(
                ErrorKind::NestingLimit,
                &[],
                format!("This type exceeds the nesting limit of {HARD_MAX_DEPTH}."),
            ));
        }
        Ok(Self {
            scalar: item_type.scalar,
            collection_depth: depth.expect("depth checked above"),
        })
    }

    fn collection_depth(self) -> usize {
        usize::from(self.collection_depth)
    }

    fn display_name(self) -> String {
        if self.collection_depth == 0 {
            return match self.scalar {
                ScalarKind::Text => "text".into(),
                ScalarKind::Number => "number".into(),
                ScalarKind::Boolean => "yes/no value".into(),
            };
        }
        let mut name = String::new();
        for _ in 0..self.collection_depth {
            name.push_str("list of ");
        }
        name.push_str(match self.scalar {
            ScalarKind::Text => "text",
            ScalarKind::Number => "numbers",
            ScalarKind::Boolean => "yes/no values",
        });
        name
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Value(ValueData);

#[derive(Debug, PartialEq, Eq)]
enum ValueData {
    Text(Box<str>),
    Number(Decimal),
    Boolean(bool),
    Collection(CollectionValue),
}

/// Read-only scalar projection; no mutable aliases escape a validated tree.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ScalarRef<'a> {
    Text(&'a str),
    Number(Decimal),
    Boolean(bool),
}

impl Value {
    pub fn scalar_ref(&self) -> Option<ScalarRef<'_>> {
        match &self.0 {
            ValueData::Text(t) => Some(ScalarRef::Text(t)),
            ValueData::Number(n) => Some(ScalarRef::Number(*n)),
            ValueData::Boolean(b) => Some(ScalarRef::Boolean(*b)),
            ValueData::Collection(_) => None,
        }
    }
    pub fn into_collection(self) -> Option<CollectionValue> {
        match self.0 {
            ValueData::Collection(c) => Some(c),
            _ => None,
        }
    }

    pub fn text(text: impl Into<Box<str>>) -> Self {
        Self(ValueData::Text(text.into()))
    }

    pub fn number(number: Decimal) -> Self {
        Self(ValueData::Number(number))
    }

    pub fn boolean(value: bool) -> Self {
        Self(ValueData::Boolean(value))
    }

    pub fn collection(collection: CollectionValue) -> Self {
        Self(ValueData::Collection(collection))
    }

    pub fn collection_ref(&self) -> Option<&CollectionValue> {
        match &self.0 {
            ValueData::Collection(collection) => Some(collection),
            _ => None,
        }
    }

    fn type_name(&self) -> String {
        match &self.0 {
            ValueData::Text(_) => "text".into(),
            ValueData::Number(_) => "number".into(),
            ValueData::Boolean(_) => "yes/no value".into(),
            ValueData::Collection(collection) => collection.value_type().display_name(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct CollectionValue {
    item_type: ValueType,
    items: Vec<Value>,
}

#[derive(Clone, Copy)]
pub struct Limits {
    pub max_depth: usize,
    pub max_items_per_collection: usize,
    pub max_values: usize,
    pub max_text_bytes: usize,
    pub max_work: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_depth: HARD_MAX_DEPTH,
            max_items_per_collection: HARD_MAX_ITEMS_PER_COLLECTION,
            max_values: HARD_MAX_VALUES,
            max_text_bytes: HARD_MAX_TEXT_BYTES,
            max_work: HARD_MAX_WORK,
        }
    }
}

impl Limits {
    fn capped(self) -> Self {
        Self {
            max_depth: self.max_depth.min(HARD_MAX_DEPTH),
            max_items_per_collection: self
                .max_items_per_collection
                .min(HARD_MAX_ITEMS_PER_COLLECTION),
            max_values: self.max_values.min(HARD_MAX_VALUES),
            max_text_bytes: self.max_text_bytes.min(HARD_MAX_TEXT_BYTES),
            max_work: self.max_work.min(HARD_MAX_WORK),
        }
    }
}

#[derive(Default)]
struct Usage {
    values: usize,
    text_bytes: usize,
    work: usize,
}

impl CollectionValue {
    pub fn empty(item_type: ValueType, limits: Limits) -> Result<Self, CollectionError> {
        Self::new(item_type, Vec::new(), limits)
    }

    pub fn new(
        item_type: ValueType,
        items: Vec<Value>,
        limits: Limits,
    ) -> Result<Self, CollectionError> {
        let limits = limits.capped();
        let depth = item_type.collection_depth().checked_add(1);
        if depth.is_none_or(|depth| depth > limits.max_depth) {
            return Err(CollectionError::new(
                ErrorKind::NestingLimit,
                &[],
                format!(
                    "This collection type exceeds the nesting limit of {}.",
                    limits.max_depth
                ),
            ));
        }
        let mut usage = Usage {
            values: 1,
            work: 1,
            ..Usage::default()
        };
        let mut path = Vec::new();
        path.try_reserve_exact(limits.max_depth).map_err(|_| {
            CollectionError::new(
                ErrorKind::AllocationFailed,
                &[],
                "Not enough memory to validate this collection.",
            )
        })?;
        check_limit(
            ErrorKind::ValueLimit,
            usage.values,
            limits.max_values,
            &[],
            "The value tree",
            "values",
        )?;
        check_limit(
            ErrorKind::WorkLimit,
            usage.work,
            limits.max_work,
            &[],
            "The validation",
            "work steps",
        )?;
        check_collection_items(&item_type, &items, 1, &mut path, limits, &mut usage)?;
        Ok(Self { item_type, items })
    }

    pub fn item_type(&self) -> &ValueType {
        &self.item_type
    }

    pub fn items(&self) -> &[Value] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn value_type(&self) -> ValueType {
        ValueType {
            scalar: self.item_type.scalar,
            collection_depth: self
                .item_type
                .collection_depth
                .checked_add(1)
                .expect("collection depth is validated at construction"),
        }
    }

    pub fn value_type_name(&self) -> String {
        self.value_type().display_name()
    }
}

fn check_collection_items(
    item_type: &ValueType,
    items: &[Value],
    depth: usize,
    path: &mut Vec<usize>,
    limits: Limits,
    usage: &mut Usage,
) -> Result<(), CollectionError> {
    check_limit(
        ErrorKind::ItemLimit,
        items.len(),
        limits.max_items_per_collection,
        path,
        "This collection has",
        "items",
    )?;
    for (index, item) in items.iter().enumerate() {
        path.push(index);
        let result = check_value(item, item_type, depth, path, limits, usage);
        path.pop();
        result?;
    }
    Ok(())
}

fn check_value(
    value: &Value,
    expected: &ValueType,
    containing_depth: usize,
    path: &mut Vec<usize>,
    limits: Limits,
    usage: &mut Usage,
) -> Result<(), CollectionError> {
    usage.values = usage.values.checked_add(1).ok_or_else(|| {
        CollectionError::new(ErrorKind::ValueLimit, path, "The value count overflowed.")
    })?;
    check_limit(
        ErrorKind::ValueLimit,
        usage.values,
        limits.max_values,
        path,
        "The value tree contains",
        "values",
    )?;
    usage.work = usage.work.checked_add(1).ok_or_else(|| {
        CollectionError::new(ErrorKind::WorkLimit, path, "The work count overflowed.")
    })?;
    check_limit(
        ErrorKind::WorkLimit,
        usage.work,
        limits.max_work,
        path,
        "The validation used",
        "work steps",
    )?;

    let matches_type = match (&value.0, expected) {
        (
            ValueData::Text(text),
            ValueType {
                scalar: ScalarKind::Text,
                collection_depth: 0,
            },
        ) => {
            usage.text_bytes = usage.text_bytes.checked_add(text.len()).ok_or_else(|| {
                CollectionError::new(ErrorKind::TextLimit, path, "Text byte count overflowed.")
            })?;
            check_limit(
                ErrorKind::TextLimit,
                usage.text_bytes,
                limits.max_text_bytes,
                path,
                "The value tree contains",
                "UTF-8 text bytes",
            )?;
            true
        }
        (
            ValueData::Number(_),
            ValueType {
                scalar: ScalarKind::Number,
                collection_depth: 0,
            },
        ) => true,
        (
            ValueData::Boolean(_),
            ValueType {
                scalar: ScalarKind::Boolean,
                collection_depth: 0,
            },
        ) => true,
        (ValueData::Collection(collection), expected) => collection.value_type() == *expected,
        _ => false,
    };
    if !matches_type {
        return Err(CollectionError::new(
            ErrorKind::TypeMismatch,
            path,
            format!(
                "Expected {}, but found {}.",
                expected.display_name(),
                value.type_name()
            ),
        ));
    }

    if let ValueData::Collection(collection) = &value.0 {
        let nested_depth = containing_depth.checked_add(1);
        if nested_depth.is_none_or(|depth| depth > limits.max_depth) {
            return Err(CollectionError::new(
                ErrorKind::NestingLimit,
                path,
                format!(
                    "Nested collections exceed the depth limit of {}.",
                    limits.max_depth
                ),
            ));
        }
        check_collection_items(
            &collection.item_type,
            &collection.items,
            nested_depth.expect("depth checked above"),
            path,
            limits,
            usage,
        )?;
    }
    Ok(())
}

fn check_limit(
    kind: ErrorKind,
    actual: usize,
    limit: usize,
    path: &[usize],
    prefix: &str,
    unit: &str,
) -> Result<(), CollectionError> {
    if actual > limit {
        return Err(CollectionError::new(
            kind,
            path,
            format!("{prefix} {actual} {unit}, above the limit of {limit}."),
        ));
    }
    Ok(())
}
