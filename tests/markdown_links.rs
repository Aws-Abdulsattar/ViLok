//! Zero-dependency, deterministic local Markdown link checker.
//! Scans README.md, CONTRIBUTING.md, and docs/**/*.md without network access.

use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokenLink {
    pub source: String,
    pub line: usize,
    pub target: String,
    pub reason: String,
}

fn normalize_rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn is_external_or_anchor(raw: &str) -> bool {
    let t = raw.trim();
    t.is_empty()
        || t.starts_with('#')
        || t.starts_with("http://")
        || t.starts_with("https://")
        || t.starts_with("mailto:")
}

fn normalize_path(path: &Path) -> Option<PathBuf> {
    let mut stack = Vec::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                stack.pop()?;
            }
            other => stack.push(other.as_os_str()),
        }
    }
    let mut out = PathBuf::new();
    for part in stack {
        out.push(part);
    }
    Some(out)
}

pub fn extract_inline_links(content: &str) -> Vec<(usize, String)> {
    let fence = "\u{60}\u{60}\u{60}";
    let mut links = Vec::new();
    let mut in_fence = false;
    let mut fence_char = ' ';
    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with(fence) || trimmed.starts_with("~~~") {
            let ch = trimmed.chars().next().unwrap();
            if !in_fence {
                in_fence = true;
                fence_char = ch;
            } else if ch == fence_char {
                in_fence = false;
            }
            continue;
        }
        if in_fence {
            continue;
        }
        let bytes = line.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b']' && i + 1 < bytes.len() && bytes[i + 1] == b'(' {
                let start = i + 2;
                if let Some(rel_end) = line[start..].find(')') {
                    let raw = line[start..start + rel_end].trim().to_string();
                    links.push((idx + 1, raw));
                    i = start + rel_end + 1;
                    continue;
                }
            }
            i += 1;
        }
    }
    links
}

pub fn check_markdown_text(root: &Path, source: &Path, content: &str) -> Vec<BrokenLink> {
    let mut errors = Vec::new();
    let src_dir = source.parent().unwrap_or(root);
    let src_label = normalize_rel(root, source);
    let norm_root = normalize_path(root).unwrap_or_else(|| root.to_path_buf());
    for (line, raw) in extract_inline_links(content) {
        if is_external_or_anchor(&raw) {
            continue;
        }
        let without_title = raw.split_whitespace().next().unwrap_or(&raw);
        let path_part = without_title.split('#').next().unwrap_or("");
        if path_part.is_empty() {
            continue;
        }
        let decoded = percent_decode(path_part);
        let joined = src_dir.join(&decoded);
        let Some(norm_target) = normalize_path(&joined) else {
            errors.push(BrokenLink {
                source: src_label.clone(),
                line,
                target: raw,
                reason: "escapes repository root".into(),
            });
            continue;
        };
        if !norm_target.starts_with(&norm_root) {
            errors.push(BrokenLink {
                source: src_label.clone(),
                line,
                target: raw,
                reason: "escapes repository root".into(),
            });
            continue;
        }
        if !norm_target.exists() {
            errors.push(BrokenLink {
                source: src_label.clone(),
                line,
                target: raw,
                reason: "missing target".into(),
            });
        }
    }
    errors
}

fn collect_md(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|x| x.path())).collect();
        paths.sort();
        for p in paths {
            if p.is_dir() {
                collect_md(&p, out);
            } else if p.extension().and_then(|s| s.to_str()) == Some("md") {
                out.push(p);
            }
        }
    }
}

#[test]
fn checks_repo_local_markdown_links() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("README.md"), root.join("CONTRIBUTING.md")];
    collect_md(&root.join("docs"), &mut files);
    files.retain(|p| p.exists());
    files.sort();
    let mut all_errors = Vec::new();
    for f in files {
        let text = fs::read_to_string(&f).expect("readable markdown file");
        all_errors.extend(check_markdown_text(&root, &f, &text));
    }
    if !all_errors.is_empty() {
        let report: Vec<String> = all_errors
            .iter()
            .map(|e| format!("{}:{}: {} '{}'", e.source, e.line, e.reason, e.target))
            .collect();
        panic!("Broken local Markdown links found:\n{}", report.join("\n"));
    }
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn handles_valid_missing_fenced_external_and_percent_encoded() {
        let tmp = std::env::temp_dir().join("vilok_md_link_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("docs")).unwrap();
        fs::write(tmp.join("docs/my guide.md"), "# Hi").unwrap();
        let md = "[ok](my%20guide.md#hi)\n[ext](https://example.com)\n[miss](nope.md)\n\u{60}\u{60}\u{60}\n[fenced](ignored.md)\n\u{60}\u{60}\u{60}\n";
        let errs = check_markdown_text(&tmp, &tmp.join("docs/index.md"), md);
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].line, 3);
        assert_eq!(errs[0].target, "nope.md");
        assert_eq!(errs[0].source, "docs/index.md");
        let _ = fs::remove_dir_all(&tmp);
    }
}
