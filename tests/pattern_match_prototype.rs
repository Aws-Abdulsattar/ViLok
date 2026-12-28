#![forbid(unsafe_code)]

#[path = "../src/pattern_match_prototype.rs"]
mod pattern_match_prototype;

use pattern_match_prototype::{MatchErrorKind, MatchLimits, matches_pattern};

fn default_limits() -> MatchLimits {
    MatchLimits {
        max_pattern_chars: 128,
        max_text_chars: 128,
        max_steps: 1024,
    }
}

#[test]
fn empty_text_and_empty_patterns() {
    let l = default_limits();
    assert!(matches_pattern("", "", l).unwrap());
    assert!(matches_pattern("", "*", l).unwrap());
    assert!(matches_pattern("", "***", l).unwrap());
    assert!(!matches_pattern("", "?", l).unwrap());
    assert!(!matches_pattern("a", "", l).unwrap());
}

#[test]
fn unicode_scalar_matching() {
    let l = default_limits();
    assert!(matches_pattern("नमस्ते", "न?स्*", l).unwrap());
    assert!(matches_pattern("café", "caf?", l).unwrap());
    assert!(!matches_pattern("café", "caf??", l).unwrap());
    assert!(matches_pattern("🚀✨", "?*", l).unwrap());
}

#[test]
fn escaped_tokens_and_invalid_escape_diagnostics() {
    let l = default_limits();
    assert!(matches_pattern("a*b?c\\d", r"a\*b\?c\\d", l).unwrap());
    assert!(!matches_pattern("axb", r"a\*b", l).unwrap());
    assert_eq!(
        matches_pattern("abc", r"abc\", l).unwrap_err().kind,
        MatchErrorKind::TrailingEscape
    );
    assert_eq!(
        matches_pattern("abc", r"a\nb", l).unwrap_err().kind,
        MatchErrorKind::UnknownEscape
    );
}

#[test]
fn long_star_patterns_are_deterministic_and_bounded() {
    let l = default_limits();
    let pat = "*".repeat(40) + "z";
    assert!(!matches_pattern(&"a".repeat(40), &pat, l).unwrap());
    assert!(matches_pattern(&("a".repeat(40) + "z"), &pat, l).unwrap());
}

#[test]
fn enforces_uncatchable_host_selected_limits() {
    let ep = matches_pattern(
        "a",
        "abcdef",
        MatchLimits {
            max_pattern_chars: 3,
            max_text_chars: 10,
            max_steps: 100,
        },
    )
    .unwrap_err();
    assert_eq!(ep.kind, MatchErrorKind::PatternLimitExceeded);
    assert!(ep.is_uncatchable());
    let et = matches_pattern(
        "abcdef",
        "a*",
        MatchLimits {
            max_pattern_chars: 10,
            max_text_chars: 3,
            max_steps: 100,
        },
    )
    .unwrap_err();
    assert_eq!(et.kind, MatchErrorKind::TextLimitExceeded);
    assert!(et.is_uncatchable());
    let es = matches_pattern(
        "abcdef",
        "*f",
        MatchLimits {
            max_pattern_chars: 10,
            max_text_chars: 10,
            max_steps: 2,
        },
    )
    .unwrap_err();
    assert_eq!(es.kind, MatchErrorKind::StepLimitExceeded);
    assert!(es.is_uncatchable());
}
