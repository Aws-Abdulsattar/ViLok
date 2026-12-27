//! Isolated, opt-in, in-memory module system prototype for ViLok.
//!
//! Zero new dependencies, no unsafe Rust, no filesystem/network/shell access,
//! and no changes to the main single-file ViLok interpreter.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Debug, Clone)]
pub struct ModuleLimits {
    pub max_modules: usize,
    pub max_depth: usize,
    pub max_module_bytes: usize,
    pub max_total_bytes: usize,
}

impl Default for ModuleLimits {
    fn default() -> Self {
        Self {
            max_modules: 32,
            max_depth: 8,
            max_module_bytes: 64 * 1024,
            max_total_bytes: 256 * 1024,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ModuleSource {
    pub name: String,
    pub source: String,
}

impl ModuleSource {
    pub fn new(name: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            source: source.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleErrorKind {
    InvalidName,
    DuplicateModule,
    MissingModule,
    CircularImport,
    PrivateAccess,
    NameCollision,
    LimitExceeded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleError {
    pub kind: ModuleErrorKind,
    pub module: String,
    pub detail: String,
}

impl fmt::Display for ModuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{:?}] in module \"{}\": {}",
            self.kind, self.module, self.detail
        )
    }
}

impl std::error::Error for ModuleError {}

#[derive(Debug, Clone)]
struct ParsedModule {
    imports: Vec<(String, String)>, // (target_module, local_alias)
    exports: BTreeSet<String>,
    privates: BTreeSet<String>,
    calls: Vec<(String, String)>, // (alias, symbol)
}

#[derive(Debug, Clone)]
pub struct ResolvedGraph {
    pub order: Vec<String>,
    pub exports: BTreeMap<String, BTreeSet<String>>,
}

fn is_valid_ident(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() || c == '_' => {
            chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
        }
        _ => false,
    }
}

fn parse_module(module: &ModuleSource) -> Result<ParsedModule, ModuleError> {
    let mut imports = Vec::new();
    let mut aliases = BTreeMap::new();
    let mut exports = BTreeSet::new();
    let mut privates = BTreeSet::new();
    let mut calls = Vec::new();

    for raw_line in module.source.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some(rest) = line.strip_prefix("use ") {
            let mut parts = rest.split_whitespace();
            let target = parts.next().unwrap_or("");
            let alias = match (parts.next(), parts.next()) {
                (Some("as"), Some(a)) => a,
                (None, None) => target,
                _ => {
                    return Err(ModuleError {
                        kind: ModuleErrorKind::InvalidName,
                        module: module.name.clone(),
                        detail: format!("invalid import syntax: \"{line}\""),
                    });
                }
            };
            if !is_valid_ident(target) || !is_valid_ident(alias) {
                return Err(ModuleError {
                    kind: ModuleErrorKind::InvalidName,
                    module: module.name.clone(),
                    detail: format!("invalid module or alias identifier in \"{line}\""),
                });
            }
            if let Some(prev) = aliases.insert(alias.to_string(), target.to_string()) {
                return Err(ModuleError {
                    kind: ModuleErrorKind::NameCollision,
                    module: module.name.clone(),
                    detail: format!(
                        "alias \"{alias}\" is already imported from \"{prev}\"; cannot also bind \"{target}\". Use \"as\" to pick a unique alias."
                    ),
                });
            }
            imports.push((target.to_string(), alias.to_string()));
        } else if let Some(rest) = line.strip_prefix("share task ") {
            if let Some(name) = rest.split_whitespace().next() {
                exports.insert(name.to_string());
            }
        } else if let Some(rest) = line.strip_prefix("task ") {
            if let Some(name) = rest.split_whitespace().next() {
                privates.insert(name.to_string());
            }
        } else if let Some(idx) = line.find('.') {
            let prefix = line[..idx].trim();
            let alias = prefix.split_whitespace().last().unwrap_or("");
            let after = &line[idx + 1..];
            let sym = after
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()
                .unwrap_or("");
            if !alias.is_empty() && !sym.is_empty() && aliases.contains_key(alias) {
                calls.push((alias.to_string(), sym.to_string()));
            }
        }
    }

    Ok(ParsedModule {
        imports,
        exports,
        privates,
        calls,
    })
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum VisitState {
    Visiting,
    Visited,
}

pub fn resolve_and_check(
    modules: &[ModuleSource],
    entry: &str,
    limits: &ModuleLimits,
) -> Result<ResolvedGraph, ModuleError> {
    if modules.len() > limits.max_modules {
        return Err(ModuleError {
            kind: ModuleErrorKind::LimitExceeded,
            module: entry.to_string(),
            detail: format!(
                "module count {} exceeds max limit {}",
                modules.len(),
                limits.max_modules
            ),
        });
    }

    let mut total_bytes = 0usize;
    let mut parsed_map: BTreeMap<String, ParsedModule> = BTreeMap::new();

    for m in modules {
        if !is_valid_ident(&m.name) {
            return Err(ModuleError {
                kind: ModuleErrorKind::InvalidName,
                module: m.name.clone(),
                detail: "module name must be lowercase ASCII snake_case".to_string(),
            });
        }
        if m.source.len() > limits.max_module_bytes {
            return Err(ModuleError {
                kind: ModuleErrorKind::LimitExceeded,
                module: m.name.clone(),
                detail: format!(
                    "module size {} bytes exceeds per-module limit {} bytes",
                    m.source.len(),
                    limits.max_module_bytes
                ),
            });
        }
        total_bytes = total_bytes.saturating_add(m.source.len());
        if total_bytes > limits.max_total_bytes {
            return Err(ModuleError {
                kind: ModuleErrorKind::LimitExceeded,
                module: m.name.clone(),
                detail: format!(
                    "total source size {total_bytes} bytes exceeds limit {} bytes",
                    limits.max_total_bytes
                ),
            });
        }
        if parsed_map.contains_key(&m.name) {
            return Err(ModuleError {
                kind: ModuleErrorKind::DuplicateModule,
                module: m.name.clone(),
                detail: format!("duplicate module name \"{}\" is not allowed", m.name),
            });
        }
        parsed_map.insert(m.name.clone(), parse_module(m)?);
    }

    if !parsed_map.contains_key(entry) {
        return Err(ModuleError {
            kind: ModuleErrorKind::MissingModule,
            module: entry.to_string(),
            detail: format!("entry module \"{entry}\" not found in module map"),
        });
    }

    let mut state: BTreeMap<String, VisitState> = BTreeMap::new();
    let mut stack: Vec<String> = Vec::new();
    let mut order: Vec<String> = Vec::new();

    #[allow(clippy::too_many_arguments)]
    fn visit(
        name: &str,
        depth: usize,
        limits: &ModuleLimits,
        parsed_map: &BTreeMap<String, ParsedModule>,
        state: &mut BTreeMap<String, VisitState>,
        stack: &mut Vec<String>,
        order: &mut Vec<String>,
    ) -> Result<(), ModuleError> {
        if depth > limits.max_depth {
            let mut chain = stack.join(" -> ");
            if !chain.is_empty() {
                chain.push_str(" -> ");
            }
            chain.push_str(name);
            return Err(ModuleError {
                kind: ModuleErrorKind::LimitExceeded,
                module: name.to_string(),
                detail: format!(
                    "dependency depth {depth} exceeds max depth {} ({chain})",
                    limits.max_depth
                ),
            });
        }

        if let Some(s) = state.get(name) {
            if *s == VisitState::Visiting {
                let start = stack.iter().position(|n| n == name).unwrap_or(0);
                let mut cycle: Vec<&str> = stack[start..].iter().map(String::as_str).collect();
                cycle.push(name);
                return Err(ModuleError {
                    kind: ModuleErrorKind::CircularImport,
                    module: name.to_string(),
                    detail: format!("circular import detected: {}", cycle.join(" -> ")),
                });
            }
            return Ok(());
        }

        let module = parsed_map.get(name).ok_or_else(|| ModuleError {
            kind: ModuleErrorKind::MissingModule,
            module: stack.last().cloned().unwrap_or_else(|| name.to_string()),
            detail: format!("module \"{name}\" not found in the provided module map"),
        })?;

        state.insert(name.to_string(), VisitState::Visiting);
        stack.push(name.to_string());

        for (target, _alias) in &module.imports {
            visit(target, depth + 1, limits, parsed_map, state, stack, order)?;
        }

        stack.pop();
        state.insert(name.to_string(), VisitState::Visited);
        order.push(name.to_string());
        Ok(())
    }

    visit(
        entry,
        0,
        limits,
        &parsed_map,
        &mut state,
        &mut stack,
        &mut order,
    )?;

    // Validate exported vs. private calls
    for name in &order {
        let module = &parsed_map[name];
        let alias_to_target: BTreeMap<&str, &str> = module
            .imports
            .iter()
            .map(|(t, a)| (a.as_str(), t.as_str()))
            .collect();

        for (alias, sym) in &module.calls {
            let target_name = alias_to_target[alias.as_str()];
            let target_mod = &parsed_map[target_name];
            if !target_mod.exports.contains(sym) {
                let detail = if target_mod.privates.contains(sym) {
                    format!(
                        "task \"{sym}\" is private to module \"{target_name}\" and cannot be accessed from \"{name}\""
                    )
                } else {
                    format!("module \"{target_name}\" does not export \"{sym}\"")
                };
                return Err(ModuleError {
                    kind: ModuleErrorKind::PrivateAccess,
                    module: name.clone(),
                    detail,
                });
            }
        }
    }

    let exports = order
        .iter()
        .map(|name| (name.clone(), parsed_map[name].exports.clone()))
        .collect();

    Ok(ResolvedGraph { order, exports })
}

fn billing_example() -> Vec<ModuleSource> {
    vec![
        ModuleSource::new(
            "tax",
            "share task add_tax with amount\n    give back amount * 1.18\nend task\n\ntask round_paise with value\n    give back value\nend task\n",
        ),
        ModuleSource::new(
            "invoice",
            "use tax\nshare task format_total with subtotal\n    show tax.add_tax with subtotal\nend task\n",
        ),
        ModuleSource::new("main", "use invoice\nshow invoice.format_total with 100\n"),
    ]
}

fn labeling_example() -> Vec<ModuleSource> {
    vec![
        ModuleSource::new(
            "sanitize",
            "share task clean_label with raw\n    give back raw\nend task\n\ntask strip_spaces with raw\n    give back raw\nend task\n",
        ),
        ModuleSource::new(
            "labels",
            "use sanitize\nshare task badge_text with raw\n    show sanitize.clean_label with raw\nend task\n",
        ),
        ModuleSource::new("main", "use labels\nshow labels.badge_text with \"beta\"\n"),
    ]
}

fn main() -> std::process::ExitCode {
    let limits = ModuleLimits::default();
    // Keep demo output independent of module source and diagnostic contents.
    if resolve_and_check(&billing_example(), "main", &limits).is_err() {
        eprintln!("Billing example did not resolve.");
        return std::process::ExitCode::FAILURE;
    }
    if resolve_and_check(&labeling_example(), "main", &limits).is_err() {
        eprintln!("Labeling example did not resolve.");
        return std::process::ExitCode::FAILURE;
    }

    println!("Billing example: resolved successfully.");
    println!("Labeling example: resolved successfully.");
    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_billing_and_labeling_examples() {
        let limits = ModuleLimits::default();
        let billing = resolve_and_check(&billing_example(), "main", &limits).unwrap();
        assert_eq!(billing.order, vec!["tax", "invoice", "main"]);

        let labeling = resolve_and_check(&labeling_example(), "main", &limits).unwrap();
        assert_eq!(labeling.order, vec!["sanitize", "labels", "main"]);
    }

    #[test]
    fn rejects_private_access() {
        let mods = vec![
            ModuleSource::new(
                "tax",
                "share task add_tax with amount\n    give back amount\nend task\ntask round_paise with v\n    give back v\nend task\n",
            ),
            ModuleSource::new("main", "use tax\nshow tax.round_paise with 10\n"),
        ];
        let err = resolve_and_check(&mods, "main", &ModuleLimits::default()).unwrap_err();
        assert_eq!(err.kind, ModuleErrorKind::PrivateAccess);
        assert!(err.detail.contains("private"));
    }

    #[test]
    fn rejects_alias_collision_and_allows_distinct_aliases() {
        let colliding = vec![
            ModuleSource::new("tax", "share task calc with x\n    give back x\nend task\n"),
            ModuleSource::new(
                "local_tax",
                "share task calc with x\n    give back x\nend task\n",
            ),
            ModuleSource::new(
                "main",
                "use tax as c\nuse local_tax as c\nshow c.calc with 1\n",
            ),
        ];
        let err = resolve_and_check(&colliding, "main", &ModuleLimits::default()).unwrap_err();
        assert_eq!(err.kind, ModuleErrorKind::NameCollision);

        let fixed = vec![
            ModuleSource::new("tax", "share task calc with x\n    give back x\nend task\n"),
            ModuleSource::new(
                "local_tax",
                "share task calc with x\n    give back x\nend task\n",
            ),
            ModuleSource::new(
                "main",
                "use tax as gst\nuse local_tax as city\nshow gst.calc with 1\nshow city.calc with 2\n",
            ),
        ];
        let graph = resolve_and_check(&fixed, "main", &ModuleLimits::default()).unwrap();
        assert_eq!(graph.order.len(), 3);
    }

    #[test]
    fn rejects_missing_and_duplicate_modules() {
        let missing = vec![ModuleSource::new("main", "use ghost\n")];
        let err = resolve_and_check(&missing, "main", &ModuleLimits::default()).unwrap_err();
        assert_eq!(err.kind, ModuleErrorKind::MissingModule);

        let dup = vec![ModuleSource::new("tax", ""), ModuleSource::new("tax", "")];
        let err = resolve_and_check(&dup, "tax", &ModuleLimits::default()).unwrap_err();
        assert_eq!(err.kind, ModuleErrorKind::DuplicateModule);
    }

    #[test]
    fn detects_two_and_three_node_cycles() {
        let two = vec![
            ModuleSource::new("a", "use b\n"),
            ModuleSource::new("b", "use a\n"),
        ];
        let err = resolve_and_check(&two, "a", &ModuleLimits::default()).unwrap_err();
        assert_eq!(err.kind, ModuleErrorKind::CircularImport);
        assert!(err.detail.contains("a -> b -> a"));

        let three = vec![
            ModuleSource::new("a", "use b\n"),
            ModuleSource::new("b", "use c\n"),
            ModuleSource::new("c", "use a\n"),
        ];
        let err = resolve_and_check(&three, "a", &ModuleLimits::default()).unwrap_err();
        assert_eq!(err.kind, ModuleErrorKind::CircularImport);
        assert!(err.detail.contains("a -> b -> c -> a"));
    }

    #[test]
    fn enforces_count_depth_and_size_limits() {
        let limits = ModuleLimits {
            max_modules: 2,
            max_depth: 1,
            max_module_bytes: 16,
            max_total_bytes: 24,
        };

        let too_many = vec![
            ModuleSource::new("a", ""),
            ModuleSource::new("b", ""),
            ModuleSource::new("c", ""),
        ];
        assert_eq!(
            resolve_and_check(&too_many, "a", &limits).unwrap_err().kind,
            ModuleErrorKind::LimitExceeded
        );

        let too_big = vec![ModuleSource::new("a", "12345678901234567890")];
        assert_eq!(
            resolve_and_check(&too_big, "a", &limits).unwrap_err().kind,
            ModuleErrorKind::LimitExceeded
        );

        let depth_limits = ModuleLimits {
            max_modules: 10,
            max_depth: 1,
            max_module_bytes: 100,
            max_total_bytes: 200,
        };
        let too_deep = vec![
            ModuleSource::new("a", "use b\n"),
            ModuleSource::new("b", "use c\n"),
            ModuleSource::new("c", ""),
        ];
        assert_eq!(
            resolve_and_check(&too_deep, "a", &depth_limits)
                .unwrap_err()
                .kind,
            ModuleErrorKind::LimitExceeded
        );
    }
}
