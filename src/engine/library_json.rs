//! Typed, pure JSON conversion. The language exposes only homogeneous
//! scalar containers, rather than implicitly inventing dynamic layouts.
use super::*;
use crate::json_prototype as json;
use crate::nested_collection_prototype as nested_model;
use std::collections::BTreeMap;

fn subtype(name: &str) -> Option<Kind> {
    let (scalar, suffix) = name.split_once('_').unwrap_or((name, ""));
    let (kind, element) = match scalar {
        "text" => (Kind::Text, ElementKind::Text),
        "number" => (Kind::Number, ElementKind::Decimal),
        "boolean" => (Kind::Boolean, ElementKind::Boolean),
        _ => return None,
    };
    match suffix {
        "" => Some(kind),
        "list" => Some(Kind::List(element)),
        "dictionary" if cfg!(feature = "candidate-dictionaries") => Some(Kind::Dictionary(element)),
        suffix if cfg!(feature = "candidate-nested-collections") => {
            let raw = suffix.strip_prefix("nested_")?;
            let depth: usize = raw.parse().ok()?;
            if !(2..=16).contains(&depth) || depth.to_string() != raw {
                return None;
            }
            Some(Kind::Nested(nested::Shape {
                kind: element,
                depth,
            }))
        }
        _ => None,
    }
}

pub(super) fn signature(name: &str) -> Option<(Vec<Kind>, Kind)> {
    if let Some(kind) = name.strip_prefix("json.parse_").and_then(subtype) {
        Some((vec![Kind::Text], kind))
    } else {
        name.strip_prefix("json.format_")
            .and_then(subtype)
            .map(|kind| (vec![kind], Kind::Text))
    }
}

fn charge(budget: &RunBudget, cost: usize) -> Result<(), Fault> {
    budget.charge_steps(cost).map_err(|e| e.to_string().into())
}

fn json_fault(error: json::JsonError) -> Fault {
    if error.is_resource_limit() {
        Fault::from(error.message)
    } else {
        Fault::skippable(error.message)
    }
}

fn scalar_kind(element: ElementKind) -> Kind {
    match element {
        ElementKind::Text => Kind::Text,
        ElementKind::Number | ElementKind::Decimal => Kind::Number,
        ElementKind::Boolean => Kind::Boolean,
    }
}

fn check_text(text: &str, allow_layout: bool) -> Result<(), Fault> {
    if text
        .chars()
        .any(|ch| ch.is_control() && !(allow_layout && matches!(ch, '\n' | '\r' | '\t')))
    {
        return Err(Fault::skippable(
            "JSON contains a control character not supported by this ViLok text kind.",
        ));
    }
    Ok(())
}

fn text_value(text: String, value_limit: usize, allow_layout: bool) -> Result<Value, Fault> {
    if text.len() > value_limit {
        return Err("Decoded JSON text exceeds the host value limit.".into());
    }
    check_text(&text, allow_layout)?;
    Ok(Value::Text(Rc::from(text)))
}

fn scalar(
    value: json::JsonVal,
    kind: Kind,
    value_limit: usize,
    allow_layout: bool,
    budget: &RunBudget,
) -> Result<Value, Fault> {
    charge(budget, 1)?;
    match (value, kind) {
        (json::JsonVal::Decimal(raw), Kind::Number) => {
            charge(budget, raw.len())?;
            Decimal::parse(&raw)
                .map(Value::Number)
                .map_err(|e| Fault::skippable(decimal_error(e)))
        }
        (json::JsonVal::Text(text), Kind::Text) => {
            charge(budget, text.len())?;
            text_value(text, value_limit, allow_layout)
        }
        (json::JsonVal::Flag(value), Kind::Boolean) => Ok(Value::Boolean(value)),
        _ => Err(Fault::skippable(
            "JSON value does not match the requested scalar kind.",
        )),
    }
}

fn tree<'a>(
    value: json::JsonVal,
    shape: nested::Shape,
    remaining: usize,
    value_limit: usize,
    budget: &RunBudget,
) -> Result<nested::Tree<'a>, Fault> {
    if remaining == 0 {
        return Ok(nested::Tree::Leaf(Term::Literal(scalar(
            value,
            shape.scalar(),
            value_limit,
            false,
            budget,
        )?)));
    }
    let json::JsonVal::List(items) = value else {
        return Err(Fault::skippable(
            "JSON nested array depth or element kind does not match the requested type.",
        ));
    };
    charge(budget, items.len().saturating_add(1))?;
    let mut children = Vec::new();
    children
        .try_reserve_exact(items.len())
        .map_err(|_| Fault::from("Could not allocate JSON nested values."))?;
    for item in items {
        children.push(tree(item, shape, remaining - 1, value_limit, budget)?);
    }
    Ok(nested::Tree::Branch(children))
}

fn decoded(
    value: json::JsonVal,
    kind: Kind,
    value_limit: usize,
    budget: &RunBudget,
) -> Result<Value, Fault> {
    match kind {
        Kind::List(element) => {
            let json::JsonVal::List(items) = value else {
                return Err(Fault::skippable("Expected a JSON array."));
            };
            let mut list = List::new_typed(element, ListLimits::default(), budget);
            for item in items {
                list.add(list_element(scalar(
                    item,
                    scalar_kind(element),
                    value_limit,
                    false,
                    budget,
                )?)?)
                .map_err(|e| e.to_string())?;
            }
            Ok(Value::List(Rc::new(RefCell::new(list))))
        }
        Kind::Dictionary(element) => {
            let json::JsonVal::Record(map) = value else {
                return Err(Fault::skippable("Expected a JSON object."));
            };
            let mut dict = dictionary::Dictionary::new(element);
            // BTreeMap supplies deterministic lexicographical insertion order.
            for (key, item) in map {
                charge(budget, key.len())?;
                dict.set(
                    text_value(key, value_limit, false)?,
                    scalar(item, scalar_kind(element), value_limit, false, budget)?,
                    budget,
                )?;
            }
            Ok(Value::Dictionary(Rc::new(RefCell::new(dict))))
        }
        Kind::Nested(shape) => {
            let tree = tree(value, shape, shape.depth, value_limit, budget)?;
            Ok(Value::Nested(Rc::new(nested::Nested::create(
                &nested::Spec { shape, tree },
                &Values::new(),
                budget,
            )?)))
        }
        kind => scalar(value, kind, value_limit, true, budget),
    }
}

// Build a bounded intermediate JSON value. Reserve only the minimum bytes the
// eventual JSON can occupy and charge every clone/visit. The prototype writer
// additionally checks actual escaped output bytes before any append.
struct Encode<'b> {
    remaining: usize,
    budget: &'b RunBudget,
}
impl Encode<'_> {
    fn spend(&mut self, bytes: usize) -> Result<(), Fault> {
        self.remaining = self
            .remaining
            .checked_sub(bytes)
            .ok_or_else(|| Fault::from("JSON output byte limit exceeded."))?;
        charge(self.budget, bytes.saturating_add(1))
    }

    fn copy(&mut self, text: &str, allow_layout: bool) -> Result<String, Fault> {
        self.spend(
            text.len()
                .checked_add(2)
                .ok_or_else(|| Fault::from("JSON output size overflowed."))?,
        )?;
        check_text(text, allow_layout)?;
        let mut owned = String::new();
        owned
            .try_reserve_exact(text.len())
            .map_err(|_| Fault::from("Could not allocate JSON output text."))?;
        owned.push_str(text);
        Ok(owned)
    }

    fn number(&mut self, number: Decimal) -> Result<json::JsonVal, Fault> {
        // Ordinary Number has bounded canonical formatting.
        let text = number.to_string();
        self.spend(text.len())?;
        Ok(json::JsonVal::Decimal(text))
    }

    fn flag(&mut self, value: bool) -> Result<json::JsonVal, Fault> {
        self.spend(if value { 4 } else { 5 })?;
        Ok(json::JsonVal::Flag(value))
    }

    fn container(&mut self, len: usize) -> Result<(), Fault> {
        if len > json::MAX_COLLECTION_LEN {
            return Err("JSON collection length exceeds its limit.".into());
        }
        self.spend(2 + len.saturating_sub(1))
    }

    fn nested(
        &mut self,
        collection: &nested_model::CollectionValue,
    ) -> Result<json::JsonVal, Fault> {
        self.container(collection.len())?;
        let mut items = Vec::new();
        items
            .try_reserve_exact(collection.len())
            .map_err(|_| Fault::from("Could not allocate JSON nested output."))?;
        for value in collection.items() {
            let v = match value.scalar_ref() {
                Some(nested_model::ScalarRef::Number(n)) => self.number(n)?,
                Some(nested_model::ScalarRef::Boolean(b)) => self.flag(b)?,
                Some(nested_model::ScalarRef::Text(text)) => {
                    json::JsonVal::Text(self.copy(text, false)?)
                }
                None => self.nested(
                    value
                        .collection_ref()
                        .ok_or_else(|| Fault::from("Expected a checked nested collection."))?,
                )?,
            };
            items.push(v);
        }
        Ok(json::JsonVal::List(items))
    }

    fn scalar(&mut self, value: &Value, allow_layout: bool) -> Result<json::JsonVal, Fault> {
        match value {
            Value::Number(number) => self.number(*number),
            Value::Boolean(value) => self.flag(*value),
            Value::Text(text) => Ok(json::JsonVal::Text(self.copy(text, allow_layout)?)),
            _ => Err(Fault::from("Expected a scalar JSON value.")),
        }
    }

    fn value(&mut self, value: &Value) -> Result<json::JsonVal, Fault> {
        match value {
            Value::List(list) => {
                let list = list.borrow();
                self.container(list.len())?;
                let mut items = Vec::new();
                items
                    .try_reserve_exact(list.len())
                    .map_err(|_| Fault::from("Could not allocate JSON list output."))?;
                for i in 0..list.len() {
                    let value = list.get(i).map_err(|e| e.to_string())?;
                    items.push(self.scalar(&value_from_list_element(value.clone()), false)?);
                }
                Ok(json::JsonVal::List(items))
            }
            Value::Dictionary(dict) => {
                let dict = dict.borrow();
                self.container(dict.len())?;
                let mut map = BTreeMap::new();
                for (key, value) in dict.json_entries() {
                    // Charge colon and an upper bound for all key comparisons.
                    self.spend(1)?;
                    charge(
                        self.budget,
                        key.len()
                            .saturating_add(1)
                            .saturating_mul(map.len().saturating_add(1)),
                    )?;
                    let key = self.copy(key, false)?;
                    let value = self.scalar(value, false)?;
                    map.insert(key, value);
                }
                Ok(json::JsonVal::Record(map))
            }
            Value::Nested(nested) => self.nested(nested.json_root()),
            scalar => self.scalar(scalar, true),
        }
    }
}

pub(super) fn call(
    name: &str,
    args: Vec<Value>,
    value_limit: usize,
    budget: &EvalBudget,
) -> Result<Value, Fault> {
    let (input, output) =
        signature(name).ok_or_else(|| Fault::from("Unknown JSON library function."))?;
    let [value]: [Value; 1] = args
        .try_into()
        .map_err(|_| Fault::from("JSON conversion needs one input."))?;
    if value.kind() != input[0] {
        return Err("JSON conversion received a different input kind.".into());
    }
    let mut work = |steps| {
        budget
            .lists
            .charge_steps(steps)
            .map_err(|e| json::JsonError::limit(e.to_string()))
    };
    if name.starts_with("json.parse_") {
        let Value::Text(text) = value else {
            return Err("JSON parse needs text.".into());
        };
        let value = json::parse_json_with_work(&text, &mut work).map_err(json_fault)?;
        decoded(value, output, value_limit, &budget.lists)
    } else {
        let mut encoder = Encode {
            remaining: value_limit.min(json::MAX_JSON_BYTES),
            budget: &budget.lists,
        };
        let value = encoder.value(&value)?;
        let text =
            json::format_json_with_work(&value, value_limit, &mut work).map_err(json_fault)?;
        Ok(Value::Text(Rc::from(text)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call_text(
        name: &str,
        text: &str,
        value_limit: usize,
        budget: &EvalBudget,
    ) -> Result<Value, Fault> {
        call(name, vec![Value::Text(Rc::from(text))], value_limit, budget)
    }

    fn encoded(name: &str, value: Value, budget: &EvalBudget) -> String {
        let Value::Text(text) = call(name, vec![value], 65536, budget).unwrap() else {
            panic!("expected text");
        };
        text.to_string()
    }

    #[test]
    fn typed_scalars_exact_and_strict() {
        let work = EvalBudget::new(100);
        assert_eq!(
            encoded(
                "json.format_number",
                call_text("json.parse_number", "-12.3400", 65536, &work).unwrap(),
                &work
            ),
            "-12.34"
        );
        assert_eq!(
            encoded(
                "json.format_boolean",
                call_text("json.parse_boolean", "false", 65536, &work).unwrap(),
                &work
            ),
            "false"
        );
        assert_eq!(
            encoded(
                "json.format_text",
                call_text("json.parse_text", r#""a \" \uD83D\uDE00""#, 65536, &work).unwrap(),
                &work
            ),
            r#""a \" 😀""#
        );
        for (name, source) in [
            ("json.parse_number", "\"1\""),
            ("json.parse_number", "9223372036854775808"),
            ("json.parse_boolean", "1"),
            ("json.parse_text", r#""\u0000""#),
            ("json.parse_text", r#""\u0085""#),
            ("json.parse_number", "1e3"),
            ("json.parse_number", "null"),
        ] {
            assert!(
                call_text(name, source, 65536, &work).unwrap_err().skippable,
                "{source}"
            );
        }
    }

    #[test]
    fn scalar_layout_controls_roundtrip_but_containers_reject_them() {
        let work = EvalBudget::new(100);
        let source = r#""a\nb\r\tc""#;
        let value = call_text("json.parse_text", source, 65536, &work).unwrap();
        assert_eq!(value, Value::Text(Rc::from("a\nb\r\tc")));
        assert_eq!(encoded("json.format_text", value, &work), source);
        assert!(
            call_text("json.format_text", "\0", 65536, &work)
                .unwrap_err()
                .skippable
        );
        assert!(
            call_text("json.parse_text_list", r#"["a\nb"]"#, 65536, &work)
                .unwrap_err()
                .skippable
        );
        if cfg!(feature = "candidate-dictionaries") {
            assert!(
                call_text(
                    "json.parse_text_dictionary",
                    r#"{"a":"b\nc"}"#,
                    65536,
                    &work
                )
                .unwrap_err()
                .skippable
            );
        }
        if cfg!(feature = "candidate-nested-collections") {
            assert!(
                call_text("json.parse_text_nested_2", r#"[["a\nb"]]"#, 65536, &work)
                    .unwrap_err()
                    .skippable
            );
        }
    }

    #[test]
    fn homogeneous_lists_and_dictionary_order() {
        let work = EvalBudget::new(100);
        let list = call_text("json.parse_number_list", "[1.20,-2,0]", 65536, &work).unwrap();
        assert_eq!(work.lists.live_elements(), 3);
        assert_eq!(
            encoded("json.format_number_list", list, &work),
            "[1.2,-2,0]"
        );
        assert_eq!(work.lists.live_elements(), 0);
        let empty = call_text("json.parse_text_list", "[]", 65536, &work).unwrap();
        assert_eq!(empty.kind(), Kind::List(ElementKind::Text));
        assert_eq!(encoded("json.format_text_list", empty, &work), "[]");
        assert!(
            call_text("json.parse_number_list", "[1,false]", 65536, &work)
                .unwrap_err()
                .skippable
        );
        assert_eq!(work.lists.live_elements(), 0);
        if cfg!(feature = "candidate-dictionaries") {
            let dict = call_text(
                "json.parse_number_dictionary",
                r#"{"z":1.200,"a":2}"#,
                65536,
                &work,
            )
            .unwrap();
            let Value::Dictionary(inner) = &dict else {
                panic!("expected dictionary")
            };
            let keys: Vec<_> = inner
                .borrow()
                .json_entries()
                .map(|(k, _)| k.to_owned())
                .collect();
            assert_eq!(keys, ["a", "z"]);
            assert_eq!(
                encoded("json.format_number_dictionary", dict, &work),
                r#"{"a":2,"z":1.2}"#
            );
            assert_eq!(work.lists.live_elements(), 0);
            assert!(
                call_text(
                    "json.parse_number_dictionary",
                    r#"{"a":1,"\u0061":2}"#,
                    65536,
                    &work
                )
                .unwrap_err()
                .skippable
            );
            assert!(
                call_text(
                    "json.parse_number_dictionary",
                    r#"{"x":1,"y":[]}"#,
                    65536,
                    &work
                )
                .unwrap_err()
                .skippable
            );
            assert_eq!(work.lists.live_elements(), 0);
        }
    }

    #[test]
    fn explicit_nested_shape_handles_empty_and_ragged_arrays() {
        if !cfg!(feature = "candidate-nested-collections") {
            return;
        }
        let work = EvalBudget::new(100);
        let value = call_text(
            "json.parse_number_nested_2",
            "[[1.25],[],[2,3]]",
            65536,
            &work,
        )
        .unwrap();
        assert_eq!(
            value.kind(),
            Kind::Nested(nested::Shape {
                kind: ElementKind::Decimal,
                depth: 2
            })
        );
        assert_eq!(work.lists.live_elements(), 7);
        assert_eq!(
            encoded("json.format_number_nested_2", value, &work),
            "[[1.25],[],[2,3]]"
        );
        assert_eq!(work.lists.live_elements(), 0);
        let empty = call_text("json.parse_text_nested_16", "[]", 65536, &work).unwrap();
        assert_eq!(encoded("json.format_text_nested_16", empty, &work), "[]");
        for invalid in ["[1]", "[[[]]]", "[[false]]"] {
            assert!(
                call_text("json.parse_number_nested_2", invalid, 65536, &work)
                    .unwrap_err()
                    .skippable
            );
        }
        assert!(signature("json.parse_number_nested_02").is_none());
        assert!(signature("json.parse_number_nested_17").is_none());
        assert_eq!(work.lists.live_elements(), 0);
    }

    #[test]
    fn resource_exhaustion_stops_and_releases_all_partial_storage() {
        let work = EvalBudget::new(100);
        assert!(
            !call_text("json.parse_text", "\"abcdef\"", 5, &work)
                .unwrap_err()
                .skippable
        );
        assert!(
            !call_text("json.format_text", "abcdef", 7, &work)
                .unwrap_err()
                .skippable
        );
        assert!(
            !call_text(
                "json.parse_text",
                &" ".repeat(json::MAX_JSON_BYTES + 1),
                65536,
                &work
            )
            .unwrap_err()
            .skippable
        );
        let list = format!("[{}]", vec!["0"; json::MAX_COLLECTION_LEN + 1].join(","));
        assert!(
            !call_text("json.parse_number_list", &list, 65536, &work)
                .unwrap_err()
                .skippable
        );
        assert_eq!(work.lists.live_elements(), 0);
        let text = call_text("json.parse_text_list", r#"["a","bbbb"]"#, 65536, &work).unwrap();
        assert_eq!(work.lists.live_elements(), 2);
        assert!(
            !call("json.format_text_list", vec![text], 5, &work)
                .unwrap_err()
                .skippable
        );
        assert_eq!(work.lists.live_elements(), 0);
    }
}
