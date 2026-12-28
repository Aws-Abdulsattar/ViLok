#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternToken {
    AnySeq,
    AnyChar,
    Literal(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchErrorKind {
    TrailingEscape,
    UnknownEscape,
    PatternLimitExceeded,
    TextLimitExceeded,
    StepLimitExceeded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchError {
    pub kind: MatchErrorKind,
    pub message: String,
}

impl MatchError {
    fn new(kind: MatchErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
    pub fn is_uncatchable(&self) -> bool {
        matches!(
            self.kind,
            MatchErrorKind::PatternLimitExceeded
                | MatchErrorKind::TextLimitExceeded
                | MatchErrorKind::StepLimitExceeded
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchLimits {
    pub max_pattern_chars: usize,
    pub max_text_chars: usize,
    pub max_steps: usize,
}

pub fn compile_pattern(
    pattern: &str,
    limits: MatchLimits,
) -> Result<Vec<PatternToken>, MatchError> {
    let mut tokens = Vec::new();
    let mut chars = pattern.chars();
    let mut count = 0usize;
    while let Some(ch) = chars.next() {
        count = count.checked_add(1).ok_or_else(|| {
            MatchError::new(
                MatchErrorKind::PatternLimitExceeded,
                "pattern length overflow",
            )
        })?;
        if count > limits.max_pattern_chars {
            return Err(MatchError::new(
                MatchErrorKind::PatternLimitExceeded,
                format!(
                    "pattern exceeds max_pattern_chars ({})",
                    limits.max_pattern_chars
                ),
            ));
        }
        if ch == '\\' {
            let Some(next) = chars.next() else {
                return Err(MatchError::new(
                    MatchErrorKind::TrailingEscape,
                    "trailing backslash escape in pattern",
                ));
            };
            count = count.checked_add(1).ok_or_else(|| {
                MatchError::new(
                    MatchErrorKind::PatternLimitExceeded,
                    "pattern length overflow",
                )
            })?;
            if count > limits.max_pattern_chars {
                return Err(MatchError::new(
                    MatchErrorKind::PatternLimitExceeded,
                    format!(
                        "pattern exceeds max_pattern_chars ({})",
                        limits.max_pattern_chars
                    ),
                ));
            }
            match next {
                '*' | '?' | '\\' => tokens.push(PatternToken::Literal(next)),
                other => {
                    return Err(MatchError::new(
                        MatchErrorKind::UnknownEscape,
                        format!("unknown escape sequence '\\{other}'"),
                    ));
                }
            }
        } else if ch == '*' {
            if tokens.last() != Some(&PatternToken::AnySeq) {
                tokens.push(PatternToken::AnySeq);
            }
        } else if ch == '?' {
            tokens.push(PatternToken::AnyChar);
        } else {
            tokens.push(PatternToken::Literal(ch));
        }
    }
    Ok(tokens)
}

pub fn matches_pattern(text: &str, pattern: &str, limits: MatchLimits) -> Result<bool, MatchError> {
    let pat = compile_pattern(pattern, limits)?;
    let txt: Vec<char> = text.chars().collect();
    if txt.len() > limits.max_text_chars {
        return Err(MatchError::new(
            MatchErrorKind::TextLimitExceeded,
            format!(
                "text length {} exceeds max_text_chars ({})",
                txt.len(),
                limits.max_text_chars
            ),
        ));
    }
    let (mut ti, mut pi, mut steps) = (0usize, 0usize, 0usize);
    let mut star_pi: Option<usize> = None;
    let mut match_ti = 0usize;
    while ti < txt.len() {
        steps = steps.checked_add(1).ok_or_else(|| {
            MatchError::new(
                MatchErrorKind::StepLimitExceeded,
                "match step counter overflow",
            )
        })?;
        if steps > limits.max_steps {
            return Err(MatchError::new(
                MatchErrorKind::StepLimitExceeded,
                format!("match steps exceeded max_steps ({})", limits.max_steps),
            ));
        }
        if pi < pat.len()
            && (pat[pi] == PatternToken::AnyChar || pat[pi] == PatternToken::Literal(txt[ti]))
        {
            ti += 1;
            pi += 1;
        } else if pi < pat.len() && pat[pi] == PatternToken::AnySeq {
            star_pi = Some(pi);
            match_ti = ti;
            pi += 1;
        } else if let Some(sp) = star_pi {
            match_ti += 1;
            ti = match_ti;
            pi = sp + 1;
        } else {
            return Ok(false);
        }
    }
    while pi < pat.len() && pat[pi] == PatternToken::AnySeq {
        steps = steps.checked_add(1).ok_or_else(|| {
            MatchError::new(
                MatchErrorKind::StepLimitExceeded,
                "match step counter overflow",
            )
        })?;
        if steps > limits.max_steps {
            return Err(MatchError::new(
                MatchErrorKind::StepLimitExceeded,
                format!("match steps exceeded max_steps ({})", limits.max_steps),
            ));
        }
        pi += 1;
    }
    Ok(pi == pat.len())
}
