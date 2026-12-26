use vilok::budget::{self, Budgets, SourceError};
use vilok::engine;

use std::{env, fs, io, path::Path, process::ExitCode};

const USAGE: &str = "Commands: 'vilok demo', 'vilok check price.vilok', 'vilok diagnostics price.vilok' and 'vilok run price.vilok'.";

fn json_string(value: &str) -> String {
    let mut escaped = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if character.is_control() => {
                use std::fmt::Write;
                let _ = write!(escaped, "\\u{:04x}", character as u32);
            }
            character => escaped.push(character),
        }
    }
    escaped.push('"');
    escaped
}

fn diagnostic_json(source: &str, message: &str) -> String {
    let line = message
        .strip_prefix("Line ")
        .and_then(|rest| rest.split_once(':'))
        .and_then(|(line, _)| line.parse::<usize>().ok())
        .unwrap_or(1);
    let excerpt = source
        .lines()
        .nth(line.saturating_sub(1))
        .unwrap_or("")
        .trim();
    let message = message.strip_suffix(" No steps ran.").unwrap_or(message);
    format!(
        "{{\"diagnostics\":[{{\"line\":{line},\"message\":{},\"source\":{}}}],\"passed\":false}}",
        json_string(message),
        json_string(excerpt),
    )
}

fn read_source(path: &Path, budgets: &Budgets) -> Result<String, String> {
    // The caller grants access to this one source file on the command line.
    // No path from within the script can reach this function.
    if path.extension().is_none_or(|ext| ext != "vilok") {
        return Err("Choose a program file ending in .vilok.".into());
    }
    // Open once, then bound the read. File metadata is never trusted for size,
    // so a file that grows after a check cannot bypass the budget.
    let file = fs::File::open(path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            "Could not find that program. Check the file name and folder.".into()
        } else {
            format!(
                "Could not read this program. Check that you can open it and that it is saved as UTF-8 text. ({error})"
            )
        }
    })?;
    budget::read_source(file, budgets).map_err(|error| match error {
        SourceError::TooLarge { .. } => error.to_string(),
        SourceError::InvalidUtf8 => {
            "Could not read this program. Check that you can open it and that it is saved as UTF-8 text."
                .into()
        }
        SourceError::Io(error) => format!(
            "Could not read this program. Check that you can open it and that it is saved as UTF-8 text. ({error})"
        ),
    })
}

fn cli() -> Result<(), String> {
    let budgets = Budgets::default();
    let mut args = env::args_os().skip(1);
    let command = args.next();
    let run = match command.as_deref().and_then(|s| s.to_str()) {
        Some("run") => true,
        Some("check") => false,
        Some("diagnostics") => {
            let file = args.next().ok_or(USAGE)?;
            if args.next().is_some() {
                return Err(USAGE.into());
            }
            let source = read_source(Path::new(&file), &budgets)?;
            match engine::check_with_budgets(&source, &budgets) {
                Ok(_) => {
                    println!("{{\"diagnostics\":[],\"passed\":true}}");
                    return Ok(());
                }
                Err(message) => {
                    println!("{}", diagnostic_json(&source, &message));
                    return Ok(());
                }
            }
        }
        Some("demo") if args.len() == 0 => {
            return engine::check(include_str!("../examples/quiz.vilok"))?
                .run(&mut io::stdin().lock(), &mut io::stdout().lock());
        }
        Some("demo") => return Err(USAGE.into()),
        Some("--help" | "-h") => {
            println!(
                "ViLok {}\nCommands:\n  demo\n  check <file.vilok>\n  diagnostics <file.vilok>\n  run <file.vilok>",
                env!("CARGO_PKG_VERSION")
            );
            return Ok(());
        }
        Some("chek") => {
            let file = args.next();
            if args.next().is_some() {
                return Err(USAGE.into());
            }
            // Only suggest a command that can safely be pasted into a shell.
            let example = file
                .as_deref()
                .and_then(|s| s.to_str())
                .filter(|s| {
                    s.ends_with(".vilok")
                        && s.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b))
                })
                .unwrap_or("file.vilok");
            return Err(format!(
                "Unknown command 'chek'. Try 'vilok check {example}'."
            ));
        }
        Some(_) => return Err(format!("Unknown command. {USAGE}")),
        _ => return Err(USAGE.into()),
    };
    let file = args.next().ok_or(USAGE)?;
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    let source = read_source(Path::new(&file), &budgets)?;
    let program = engine::check_with_budgets(&source, &budgets)?;
    if run {
        program.run_with_budgets(&mut io::stdin().lock(), &mut io::stdout().lock(), &budgets)?;
    } else {
        println!("Check passed. No steps ran.");
    }
    Ok(())
}

fn main() -> ExitCode {
    match cli() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
