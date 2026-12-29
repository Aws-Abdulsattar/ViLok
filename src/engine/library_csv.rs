//! Source adapter for the bounded CSV/table bridge contributed in #238/#242.
//! No filesystem, shell or network: inputs and output are in-memory values.
use super::*;
use crate::csv_prototype::{CsvLimits, spend_work};
use crate::csv_table_prototype::{format_table_with_work, parse_table_with_work};

pub(super) fn signature(name: &str) -> Option<(Vec<Kind>, Kind)> {
    match name {
        "csv.parse" => Some((vec![Kind::Text, Kind::Table], Kind::Table)),
        "csv.format" => Some((vec![Kind::Table], Kind::Text)),
        _ => None,
    }
}

// The historical prototype returns human-readable strings. Recognize only
// fixed, known data-error prefixes; never classify from user-controlled text
// inside a diagnostic. All other errors fail closed and are noncatchable.
fn parse_fault(error: String) -> Fault {
    let data = error == "csv input is missing required header row"
        || error
            .strip_prefix("row ")
            .and_then(|tail| tail.split_once(": "))
            .is_some_and(|(location, why)| {
                let location_ok = location.split_once(", col ").map_or_else(
                    || location.bytes().all(|b| b.is_ascii_digit()),
                    |(row, col)| {
                        row.bytes().all(|b| b.is_ascii_digit())
                            && col.bytes().all(|b| b.is_ascii_digit())
                    },
                );
                location_ok
                    && [
                        "header has ",
                        "header mismatch,",
                        "expected ",
                        "unexpected ",
                        "unclosed quoted field",
                    ]
                    .iter()
                    .any(|prefix| why.starts_with(prefix))
            });
    if data {
        Fault::skippable(
            "CSV data does not match the required header, quoting, row width, or scalar kind.",
        )
    } else {
        Fault::from("CSV parsing exceeds a resource limit or cannot reserve checked storage.")
    }
}

fn bounded_limits(value_limit: usize, budget: &RunBudget) -> CsvLimits {
    let mut limits = CsvLimits::default();
    limits.max_bytes = limits.max_bytes.min(value_limit);
    limits.max_work = limits.max_work.min(
        budget
            .limits()
            .max_iterations
            .saturating_sub(budget.steps()),
    );
    limits
}

pub(super) fn call(
    name: &str,
    args: Vec<Value>,
    value_limit: usize,
    budget: &EvalBudget,
) -> Result<Value, Fault> {
    let limits = bounded_limits(value_limit, &budget.lists);
    let mut work = 0usize;
    let result = match (name, args.as_slice()) {
        ("csv.parse", [Value::Text(input), Value::Table(schema)]) => (|| {
            if input.len() > limits.max_bytes {
                return Err("CSV input exceeds its byte limit.".into());
            }
            // Column schemas are already checked and bounded. Charge before
            // copying names or scanning schema validity in the bridge.
            let schema = schema.borrow();
            let columns = schema.csv_model().schema();
            let bytes = columns.iter().map(|c| c.name.len()).sum::<usize>();
            spend_work(
                &mut work,
                limits.max_work,
                bytes
                    .saturating_add(columns.len())
                    .saturating_mul(columns.len()),
            )
            .map_err(Fault::from)?;
            let mut copied = Vec::new();
            copied
                .try_reserve_exact(columns.len())
                .map_err(|_| Fault::from("Could not reserve CSV schema."))?;
            for column in columns {
                let mut name = String::new();
                name.try_reserve_exact(column.name.len())
                    .map_err(|_| Fault::from("Could not reserve CSV column name."))?;
                name.push_str(&column.name);
                copied.push(crate::table_prototype::Column {
                    name,
                    kind: column.kind,
                });
            }
            let parsed =
                parse_table_with_work(input, copied, limits, &mut work).map_err(parse_fault)?;
            let imported =
                table::Table::from_csv_model(parsed, &budget.lists, &mut work, limits.max_work)?;
            Ok(Value::Table(Rc::new(RefCell::new(imported))))
        })(),
        ("csv.format", [Value::Table(source)]) => (|| {
            let source = source.borrow();
            let output = format_table_with_work(source.csv_model(), limits, &mut work)
                .map_err(|_| Fault::from("CSV formatting exceeds a resource limit or cannot reserve checked storage."))?;
            spend_work(&mut work, limits.max_work, output.len()).map_err(Fault::from)?;
            Ok(Value::Text(Rc::from(output)))
        })(),
        _ => Err("CSV requires the declared text and table argument kinds.".into()),
    };
    // Always settle work, including malformed input and failed import.
    budget
        .lists
        .charge_steps(work)
        .map_err(|e| Fault::from(e.to_string()))?;
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::RunLimits;
    fn schema(budget: &EvalBudget) -> Value {
        Value::Table(Rc::new(RefCell::new(
            table::Table::new(
                &[
                    ("item", Kind::Text),
                    ("amount", Kind::Number),
                    ("paid", Kind::Boolean),
                ],
                &budget.lists,
            )
            .unwrap(),
        )))
    }
    fn text(s: &str) -> Value {
        Value::Text(Rc::from(s))
    }
    fn parse(s: &str, schema: Value, b: &EvalBudget) -> Result<Value, Fault> {
        call("csv.parse", vec![text(s), schema], 65536, b)
    }

    #[test]
    fn exact_round_trip_and_independent_schema() {
        let budget = EvalBudget::new(1000000);
        let original = schema(&budget);
        assert_eq!(
            signature("csv.parse"),
            Some((vec![Kind::Text, Kind::Table], Kind::Table))
        );
        assert_eq!(
            signature("csv.format"),
            Some((vec![Kind::Table], Kind::Text))
        );
        assert!(signature("csv.unknown").is_none());
        let result = parse(
            "item,amount,paid\r\n\"Tea, \"\"Masala\"\"\r\nChai\",12.50,true\r\ncafé,0.10,false",
            original.clone(),
            &budget,
        )
        .unwrap();
        let Value::Table(table) = &result else {
            panic!("expected table")
        };
        assert_eq!(table.borrow().row_count(), 2);
        assert_eq!(
            table
                .borrow()
                .get(Decimal::from(1), "item", &budget.lists)
                .unwrap(),
            text("Tea, \"Masala\"\nChai")
        );
        assert_eq!(
            table
                .borrow()
                .get(Decimal::from(1), "amount", &budget.lists)
                .unwrap(),
            Value::Number(Decimal::parse("12.5").unwrap())
        );
        let output = call("csv.format", vec![result.clone()], 65536, &budget).unwrap();
        assert_eq!(
            output,
            text("item,amount,paid\n\"Tea, \"\"Masala\"\"\nChai\",12.5,true\ncafé,0.1,false")
        );
        let Value::Table(original_table) = &original else {
            panic!("expected table")
        };
        assert_eq!(original_table.borrow().row_count(), 0);
        assert_eq!(budget.lists.live_elements(), 14);
        drop(result);
        drop(original);
        assert_eq!(
            (budget.lists.live_elements(), budget.lists.live_text_bytes()),
            (0, 0)
        );
    }

    #[test]
    fn malformed_data_is_catchable_but_bounds_are_not_and_no_claim_leaks() {
        let budget = EvalBudget::new(1000000);
        let original = schema(&budget);
        let live = (budget.lists.live_elements(), budget.lists.live_text_bytes());
        for bad in [
            "",
            "amount,item,paid",
            "item,amount,paid\nTea,2",
            "item,amount,paid\nTea,wrong,true",
            "item,amount,paid\nTea,1,yes",
            "item,amount,paid\n\"unfinished",
            "item,amount,paid\nTea,999999999999999999999999999999999,true",
        ] {
            let steps = budget.lists.steps();
            let error = parse(bad, original.clone(), &budget).unwrap_err();
            assert!(error.skippable, "{bad}: {}", error.why);
            assert!(budget.lists.steps() >= steps);
            assert_eq!(
                (budget.lists.live_elements(), budget.lists.live_text_bytes()),
                live
            );
        }
        let long = format!("item,amount,paid\n{},1,true", "x".repeat(1025));
        assert!(
            !parse(&long, original.clone(), &budget)
                .unwrap_err()
                .skippable
        );
        assert_eq!(
            (budget.lists.live_elements(), budget.lists.live_text_bytes()),
            live
        );
        assert!(
            !call("csv.format", vec![original], 1, &budget)
                .unwrap_err()
                .skippable
        );
    }

    #[test]
    fn shared_work_and_storage_limits_are_fatal() {
        let mut budget = EvalBudget::new(1000000);
        budget.lists = RunBudget::with_limits(RunLimits {
            max_live_elements: 7,
            max_live_text_bytes: 1000,
            max_iterations: 100000,
        });
        let original = schema(&budget);
        assert!(
            !parse("item,amount,paid\nTea,1,true", original.clone(), &budget)
                .unwrap_err()
                .skippable
        );
        assert_eq!(budget.lists.live_elements(), 3);
        let mut budget = EvalBudget::new(1000000);
        budget.lists = RunBudget::with_limits(RunLimits {
            max_live_elements: 100,
            max_live_text_bytes: 1000,
            max_iterations: 150,
        });
        let original = schema(&budget);
        assert!(
            !parse("item,amount,paid\nTea,1,true", original.clone(), &budget)
                .unwrap_err()
                .skippable
        );
        assert_eq!(budget.lists.live_elements(), 3);
    }
}
