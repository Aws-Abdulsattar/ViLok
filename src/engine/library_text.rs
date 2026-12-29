use super::*;
use crate::pattern_match_prototype::{MatchLimits, matches_pattern};

pub(super) fn signature(name: &str) -> Option<(Vec<Kind>, Kind)> {
    use Kind::{Boolean, Number, Text};
    Some(match name {
        "text.length" => (vec![Text], Number),
        "text.trim" => (vec![Text], Text),
        "text.find" => (vec![Text, Text], Number),
        "text.slice" => (vec![Text, Number, Number], Text),
        "text.contains" | "text.starts_with" | "text.ends_with" | "text.matches" => {
            (vec![Text, Text], Boolean)
        }
        "text.split_lines" => (vec![Text], Kind::List(ElementKind::Text)),
        "text.join_lines" => (vec![Kind::List(ElementKind::Text)], Text),
        _ => return None,
    })
}

fn text(value: &Value) -> Result<&str, Fault> {
    match value {
        Value::Text(value) => Ok(value),
        _ => Err("Expected text in this library call.".into()),
    }
}
fn position(value: &Value) -> Result<usize, Fault> {
    match value {
        Value::Number(value) => value
            .to_i64()
            .and_then(|n| usize::try_from(n).ok())
            .filter(|&n| n > 0)
            .ok_or_else(|| Fault::skippable("Choose a positive whole character position.")),
        _ => Err("Expected a character position.".into()),
    }
}
fn charge(budget: &EvalBudget, work: usize) -> Result<(), Fault> {
    budget
        .lists
        .charge_steps(work)
        .map_err(|e| e.to_string().into())
}
fn copy_text(value: &str, limit: usize, budget: &EvalBudget) -> Result<Value, Fault> {
    if value.len() > limit {
        return Err("The pure text result exceeds the host's value size limit.".into());
    }
    charge(budget, value.len())?;
    Ok(Value::Text(value.into()))
}
fn number(index: usize) -> Result<Value, Fault> {
    let n = i64::try_from(index).map_err(|_| Fault::from("The text size is too large."))?;
    Ok(Value::Number(Decimal::from(n)))
}

pub(super) fn call(
    name: &str,
    args: Vec<Value>,
    limit: usize,
    budget: &EvalBudget,
) -> Result<Value, Fault> {
    if name == "text.join_lines" {
        let [Value::List(lines)] = args.as_slice() else {
            return Err("Expected a text list.".into());
        };
        let lines = lines.borrow();
        let mut bytes = lines.len().saturating_sub(1);
        for i in 0..lines.len() {
            charge(budget, 1)?;
            let s = lines
                .get(i)
                .map_err(|e| e.to_string())?
                .as_text()
                .ok_or_else(|| Fault::from("Expected a text list."))?;
            bytes = bytes
                .checked_add(s.len())
                .filter(|&n| n <= limit)
                .ok_or_else(|| {
                    Fault::from("The joined lines exceed the host's value size limit.")
                })?;
        }
        if bytes > limit {
            return Err("The joined lines exceed the host's value size limit.".into());
        }
        charge(budget, bytes)?;
        let mut joined = String::new();
        joined
            .try_reserve_exact(bytes)
            .map_err(|_| Fault::from("Could not reserve joined text."))?;
        for i in 0..lines.len() {
            if i != 0 {
                joined.push('\n');
            }
            let s = lines
                .get(i)
                .map_err(|e| e.to_string())?
                .as_text()
                .ok_or_else(|| Fault::from("Expected a text list."))?;
            joined.push_str(s);
        }
        return Ok(Value::Text(joined.into()));
    }
    let first = args
        .first()
        .ok_or_else(|| Fault::from("Expected a text input."))?;
    let source = text(first)?;
    // Charge every input scan, including failures. Work remains cumulative.
    charge(budget, source.len().saturating_add(1))?;
    match name {
        "text.length" => number(source.chars().count()),
        "text.trim" => copy_text(source.trim(), limit, budget),
        "text.slice" => {
            let start = position(&args[1])?;
            let end = position(&args[2])?;
            if end < start {
                return Err(Fault::skippable(
                    "The last character position must not precede the first.",
                ));
            }
            let start_byte = source
                .char_indices()
                .nth(start - 1)
                .map(|(i, _)| i)
                .ok_or_else(|| Fault::skippable("The character position is outside this text."))?;
            let (end_byte, last) = source
                .char_indices()
                .nth(end - 1)
                .ok_or_else(|| Fault::skippable("The character position is outside this text."))?;
            charge(budget, source.len())?;
            copy_text(
                &source[start_byte..end_byte + last.len_utf8()],
                limit,
                budget,
            )
        }
        "text.find" | "text.contains" | "text.starts_with" | "text.ends_with" | "text.matches" => {
            let needle = text(&args[1])?;
            charge(budget, needle.len().saturating_add(1))?;
            match name {
                "text.find" => {
                    if needle.is_empty() {
                        return Err(Fault::skippable("Choose nonempty text to find."));
                    }
                    // The standard substring search is linear in the inputs; a
                    // second pass converts the byte offset to a scalar index.
                    charge(budget, source.len())?;
                    number(
                        source
                            .find(needle)
                            .map_or(0, |offset| source[..offset].chars().count() + 1),
                    )
                }
                "text.contains" => Ok(Value::Boolean(source.contains(needle))),
                "text.starts_with" => Ok(Value::Boolean(source.starts_with(needle))),
                "text.ends_with" => Ok(Value::Boolean(source.ends_with(needle))),
                "text.matches" => {
                    let t = source.chars().count();
                    let p = needle.chars().count();
                    // The reviewed two-pointer matcher may retry a suffix for
                    // each scalar. Charge that worst-case work before matching.
                    let work = t
                        .checked_add(1)
                        .and_then(|n| n.checked_mul(p.checked_add(2)?))
                        .ok_or_else(|| Fault::from("The pattern work is too large."))?;
                    charge(budget, work)?;
                    let limits = MatchLimits {
                        max_pattern_chars: 4096,
                        max_text_chars: limit.min(65536),
                        max_steps: work,
                    };
                    matches_pattern(source, needle, limits)
                        .map(Value::Boolean)
                        .map_err(|e| {
                            if e.is_uncatchable() {
                                Fault::from(e.message)
                            } else {
                                Fault::skippable(e.message)
                            }
                        })
                }
                _ => unreachable!("closed text catalog"),
            }
        }
        "text.split_lines" => {
            // Preserve empty lines, including the final empty line after LF.
            // A terminal CR is removed only when it belongs to a CRLF pair.
            let count = source
                .bytes()
                .filter(|&b| b == b'\n')
                .count()
                .saturating_add(1);
            let limits = ListLimits::default();
            if count > limits.max_elements || source.len() > limits.max_text_bytes {
                return Err("Splitting lines exceeds the list size limit.".into());
            }
            charge(budget, source.len().saturating_add(count))?;
            let mut list = List::new_typed(ElementKind::Text, limits, &budget.lists);
            let mut offset = 0usize;
            for line in source.split('\n') {
                let ends_with_lf = offset + line.len() < source.len();
                offset += line.len() + usize::from(ends_with_lf);
                let line = if ends_with_lf {
                    line.strip_suffix('\r').unwrap_or(line)
                } else {
                    line
                };
                if line.chars().any(char::is_control) {
                    return Err(Fault::skippable(
                        "A line contains a control character that cannot be stored in a text list.",
                    ));
                }
                list.add(ListElement::text_rc(line.into()))
                    .map_err(|e| e.to_string())?;
            }
            Ok(Value::List(Rc::new(RefCell::new(list))))
        }
        _ => Err("Unknown pure text library function.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn s(value: &str) -> Value {
        Value::Text(value.into())
    }
    fn n(value: i64) -> Value {
        Value::Number(Decimal::from(value))
    }
    #[test]
    fn unicode_positions_and_no_normalization() {
        let budget = EvalBudget::new(100000);
        assert_eq!(
            call("text.find", vec![s("aéচ"), s("চ")], 1024, &budget).unwrap(),
            n(3)
        );
        assert_eq!(
            call("text.slice", vec![s("aéচ"), n(2), n(3)], 1024, &budget).unwrap(),
            s("éচ")
        );
        assert_eq!(
            call("text.find", vec![s("café"), s("e\u{301}")], 1024, &budget).unwrap(),
            n(0)
        );
        assert!(
            call("text.slice", vec![s("a"), n(1), n(2)], 1024, &budget)
                .unwrap_err()
                .skippable
        );
        assert!(
            call("text.find", vec![s("a"), s("")], 1024, &budget)
                .unwrap_err()
                .skippable
        );
    }
    #[test]
    fn line_roundtrip_preserves_empty_lines_and_only_normalizes_crlf() {
        let budget = EvalBudget::new(100000);
        let lines = call("text.split_lines", vec![s("\r\na\r\n\nচ")], 1024, &budget).unwrap();
        assert_eq!(
            call("text.join_lines", vec![lines], 1024, &budget).unwrap(),
            s("\na\n\nচ")
        );
        assert!(
            call("text.split_lines", vec![s("a\r")], 1024, &budget)
                .unwrap_err()
                .skippable
        );
        let lines = call("text.split_lines", vec![s("a\n")], 1024, &budget).unwrap();
        assert_eq!(
            call("text.join_lines", vec![lines], 1024, &budget).unwrap(),
            s("a\n")
        );
    }
    #[test]
    fn wildcard_escapes_budget_and_output_limits() {
        let budget = EvalBudget::new(100000);
        assert_eq!(
            call("text.matches", vec![s("a*চ"), s(r"a\*?")], 1024, &budget).unwrap(),
            Value::Boolean(true)
        );
        assert!(
            call("text.matches", vec![s("a"), s(r"\a")], 1024, &budget)
                .unwrap_err()
                .skippable
        );
        assert!(
            !call("text.trim", vec![s("abc")], 2, &budget)
                .unwrap_err()
                .skippable
        );
        assert!(
            !call(
                "text.matches",
                vec![s(&"a".repeat(3000)), s(&"?".repeat(3000))],
                10000,
                &budget
            )
            .unwrap_err()
            .skippable
        );
    }
}
