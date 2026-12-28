#![forbid(unsafe_code)]

pub const VALID_TEMPLATES: &[&str] = &["greeting", "calculator", "choice"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateError {
    pub message: String,
}

pub fn list_templates() -> &'static str {
    "Available starter templates:\n  greeting   - Minimal prompt and output greeting\n  calculator - Simple checked arithmetic example\n  choice     - Straightforward if/otherwise decision\n"
}

pub fn render_template(name: &str) -> Result<&'static str, TemplateError> {
    match name {
        "greeting" => {
            Ok("show \"What is your name?\"\nask for text as name\nshow \"Hello, \" with name\n")
        }
        "calculator" => Ok("set a to 6\nset b to 7\nset total to a plus b\nshow total\n"),
        "choice" => Ok(
            "set score to 85\nif score is at least 50\n    show \"Pass\"\notherwise\n    show \"Try again\"\nend if\n",
        ),
        other => Err(TemplateError {
            message: format!(
                "unknown template '{other}'. Valid templates: greeting, calculator, choice"
            ),
        }),
    }
}

pub fn handle_args(args: &[&str]) -> Result<String, TemplateError> {
    match args {
        [] | ["--list"] | ["--help"] | ["-h"] => Ok(list_templates().to_string()),
        [name] => render_template(name).map(|s| s.to_string()),
        _ => Err(TemplateError {
            message: "usage: vilok template <name> | --list".to_string(),
        }),
    }
}
