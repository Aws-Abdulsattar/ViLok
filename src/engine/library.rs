use super::*;

// Closed, versioned catalog. Names and signatures are Rust code, never
// registrations supplied by a program. There is no symbol/module loading.
pub(super) const VERSION: &str = "1.0.0";

pub(super) fn signature(name: &str) -> Option<(Vec<Kind>, Kind)> {
    match name.split_once('.')?.0 {
        "text" => library_text::signature(name),
        "json" => library_json::signature(name),
        "csv" => library_csv::signature(name),
        "units" => library_units::signature(name),
        _ => None,
    }
}

pub(super) fn call(
    name: &str,
    terms: &[Term<'_>],
    values: &Values<'_>,
    value_limit: usize,
    budget: &EvalBudget,
) -> Result<Value, Fault> {
    if !cfg!(feature = "candidate-library") {
        return Err("This build has opted out of the pure library.".into());
    }
    let (expected, result) =
        signature(name).ok_or_else(|| Fault::from("Unknown pure library function."))?;
    if expected.len() != terms.len() {
        return Err("Library call has the wrong number of inputs.".into());
    }
    budget
        .lists
        .charge_steps(1 + terms.len())
        .map_err(|e| e.to_string())?;
    let mut args = Vec::new();
    args.try_reserve_exact(terms.len())
        .map_err(|_| Fault::from("Could not reserve library inputs."))?;
    for (term, kind) in terms.iter().zip(expected) {
        let value = term.get(values);
        if value.kind() != kind {
            return Err("A pure library input has the wrong kind.".into());
        }
        args.push(value);
    }
    let value = match name.split_once('.').map(|(prefix, _)| prefix) {
        Some("text") => library_text::call(name, args, value_limit, budget),
        Some("json") => library_json::call(name, args, value_limit, budget),
        Some("csv") => library_csv::call(name, args, value_limit, budget),
        Some("units") => library_units::call(name, args, value_limit, budget),
        _ => Err("Unknown pure library function.".into()),
    }?;
    if value.kind() != result {
        return Err("The pure library returned an unexpected value kind.".into());
    }
    Ok(value)
}
