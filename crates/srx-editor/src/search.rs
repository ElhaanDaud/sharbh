//! Pure-Rust glob matcher, fuzzy scorer for `Goto Anything`, and two-pass `WorkspaceSearch`
//! (clean-room study of `Apache-2.0` RSCode `search`).

use crate::buffer::{BufferError, TextBuffer};
use srx_proto::ByteOffset;
use std::ops::Range;

/// Compiled pure-Rust glob matcher supporting `*`, `?`, `**`, `[abc]`, and leading `!` negation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobPattern {
    raw: String,
    negated: bool,
    pattern: String,
}

impl GlobPattern {
    /// Compiles a glob expression.
    pub fn new(raw: &str) -> Self {
        let (negated, rest) = match raw.strip_prefix('!') {
            Some(stripped) => (true, stripped),
            None => (false, raw),
        };
        Self {
            raw: raw.to_owned(),
            negated,
            pattern: rest.to_owned(),
        }
    }

    /// Returns the raw pattern string.
    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// Returns `true` when `path` matches the glob rule (applying leading `!` negation).
    pub fn matches(&self, path: &str) -> bool {
        let matched = glob_match(self.pattern.as_bytes(), path.as_bytes());
        if self.negated { !matched } else { matched }
    }
}

enum GlobToken<'a> {
    DoubleStarSlash,
    DoubleStar,
    Star,
    AnyNonSlash,
    Class { neg: bool, chars: &'a [u8] },
    Literal(u8),
}

fn tokenize_glob(pat: &[u8]) -> Vec<GlobToken<'_>> {
    let mut tokens = Vec::new();
    let mut i = 0usize;
    while i < pat.len() {
        if i + 1 < pat.len() && pat[i] == b'*' && pat[i + 1] == b'*' {
            while i < pat.len() && pat[i] == b'*' {
                i += 1;
            }
            if i < pat.len() && pat[i] == b'/' {
                i += 1;
                tokens.push(GlobToken::DoubleStarSlash);
            } else {
                tokens.push(GlobToken::DoubleStar);
            }
        } else if pat[i] == b'*' {
            i += 1;
            if !matches!(tokens.last(), Some(GlobToken::Star | GlobToken::DoubleStar)) {
                tokens.push(GlobToken::Star);
            }
        } else if pat[i] == b'?' {
            i += 1;
            tokens.push(GlobToken::AnyNonSlash);
        } else if pat[i] == b'[' {
            if let Some((close, neg, chars)) = parse_char_class(&pat[i + 1..]) {
                tokens.push(GlobToken::Class { neg, chars });
                i += 1 + close + 1;
            } else {
                tokens.push(GlobToken::Literal(b'['));
                i += 1;
            }
        } else {
            tokens.push(GlobToken::Literal(pat[i]));
            i += 1;
        }
    }
    tokens
}

fn glob_match(pat: &[u8], text: &[u8]) -> bool {
    let tokens = tokenize_glob(pat);
    let m = text.len();
    let mut prev = vec![false; m + 1];
    let mut cur = vec![false; m + 1];
    prev[0] = true;

    for tok in &tokens {
        cur.fill(false);
        match *tok {
            GlobToken::DoubleStar => {
                cur[0] = prev[0];
                for j in 1..=m {
                    cur[j] = prev[j] || cur[j - 1];
                }
            }
            GlobToken::DoubleStarSlash => {
                let mut seen_prev = prev[0];
                cur[0] = prev[0];
                for j in 1..=m {
                    if prev[j] {
                        seen_prev = true;
                        cur[j] = true;
                    } else if text[j - 1] == b'/' && seen_prev {
                        cur[j] = true;
                    }
                }
            }
            GlobToken::Star => {
                cur[0] = prev[0];
                for j in 1..=m {
                    cur[j] = prev[j] || (text[j - 1] != b'/' && cur[j - 1]);
                }
            }
            GlobToken::AnyNonSlash => {
                for j in 1..=m {
                    cur[j] = text[j - 1] != b'/' && prev[j - 1];
                }
            }
            GlobToken::Class { neg, chars } => {
                for j in 1..=m {
                    cur[j] = text[j - 1] != b'/'
                        && prev[j - 1]
                        && char_class_matches(neg, chars, text[j - 1]);
                }
            }
            GlobToken::Literal(b) => {
                for j in 1..=m {
                    cur[j] = text[j - 1] == b && prev[j - 1];
                }
            }
        }
        std::mem::swap(&mut prev, &mut cur);
    }

    prev[m]
}

fn parse_char_class(rest: &[u8]) -> Option<(usize, bool, &[u8])> {
    let close = rest.iter().position(|&b| b == b']')?;
    let body = &rest[..close];
    if body.is_empty() {
        return None;
    }
    let (neg, chars) = if body[0] == b'!' || body[0] == b'^' {
        (true, &body[1..])
    } else {
        (false, body)
    };
    Some((close, neg, chars))
}

fn char_class_matches(neg: bool, chars: &[u8], ch: u8) -> bool {
    let mut found = false;
    let mut i = 0usize;
    while i < chars.len() {
        if i + 2 < chars.len() && chars[i + 1] == b'-' {
            if ch >= chars[i] && ch <= chars[i + 2] {
                found = true;
            }
            i += 3;
        } else {
            if ch == chars[i] {
                found = true;
            }
            i += 1;
        }
    }
    if neg { !found } else { found }
}

/// Fuzzy match score and matched character indices for `Goto Anything`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FuzzyMatch {
    pub score: i32,
    pub indices: Vec<usize>,
}

/// Scores `query` as a subsequence of `candidate`, favoring prefix and boundary matches.
pub fn score_fuzzy(query: &str, candidate: &str) -> Option<FuzzyMatch> {
    if query.is_empty() {
        return Some(FuzzyMatch {
            score: 0,
            indices: Vec::new(),
        });
    }
    let q_chars: Vec<char> = query.chars().collect();
    let c_chars: Vec<char> = candidate.chars().collect();

    let mut indices = Vec::with_capacity(q_chars.len());
    let mut score = 0i32;
    let mut ci = 0usize;
    let mut prev_match: Option<usize> = None;

    for qc in q_chars {
        let ql = qc.to_ascii_lowercase();
        let mut found = None;
        while ci < c_chars.len() {
            if c_chars[ci].to_ascii_lowercase() == ql {
                found = Some(ci);
                ci += 1;
                break;
            }
            ci += 1;
        }
        let idx = found?;
        let mut bonus = 1i32;
        if idx == 0 {
            bonus += 10;
        } else if matches!(c_chars[idx - 1], '/' | '_' | '-' | '.' | ' ') {
            bonus += 8;
        } else if c_chars[idx].is_ascii_uppercase() && c_chars[idx - 1].is_ascii_lowercase() {
            bonus += 6;
        }
        if prev_match == Some(idx.saturating_sub(1)) {
            bonus += 5;
        }
        if c_chars[idx] == qc {
            bonus += 1;
        }
        score = score.saturating_add(bonus);
        prev_match = Some(idx);
        indices.push(idx);
    }

    // Prefer shorter candidates on ties.
    let len_penalty = i32::try_from(c_chars.len() / 16).unwrap_or(i32::MAX);
    score = score.saturating_sub(len_penalty);
    Some(FuzzyMatch { score, indices })
}

/// Query options for two-pass [`search_buffer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchQuery {
    pub needle: String,
    pub case_sensitive: bool,
    pub max_results: usize,
}

impl SearchQuery {
    /// Creates a case-insensitive literal query capped at `1_000` results.
    pub fn literal(needle: impl Into<String>) -> Self {
        Self {
            needle: needle.into(),
            case_sensitive: false,
            max_results: 1_000,
        }
    }
}

/// Single literal match emitted by [`search_buffer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    pub line: u64,
    pub range: Range<ByteOffset>,
    pub preview: String,
}

/// Runs a two-pass search (fast line scan then exact byte-range extraction) over a [`TextBuffer`].
pub fn search_buffer(
    buf: &dyn TextBuffer,
    query: &SearchQuery,
) -> Result<Vec<SearchMatch>, BufferError> {
    if query.needle.is_empty() || query.max_results == 0 {
        return Ok(Vec::new());
    }
    let full = buf.slice_utf8(ByteOffset(0)..buf.len_bytes())?;
    let needle_cmp = if query.case_sensitive {
        query.needle.clone()
    } else {
        query.needle.to_lowercase()
    };

    let mut matches = Vec::new();
    let mut byte_base = 0u64;
    for (idx, line) in full.split('\n').enumerate() {
        let line_no = (idx + 1) as u64;
        let haystack = if query.case_sensitive {
            line.to_owned()
        } else {
            line.to_lowercase()
        };
        let mut offset = 0usize;
        while let Some(pos) = haystack[offset..].find(&needle_cmp) {
            let start_in_line = offset + pos;
            let end_in_line = start_in_line.saturating_add(query.needle.len());
            let exact_valid = query.case_sensitive
                || (line.is_ascii() && query.needle.is_ascii())
                || (line.len() == haystack.len()
                    && end_in_line <= line.len()
                    && line.is_char_boundary(start_in_line)
                    && line.is_char_boundary(end_in_line)
                    && line[start_in_line..end_in_line].to_lowercase() == needle_cmp);
            if exact_valid {
                let abs_start = byte_base.saturating_add(start_in_line as u64);
                let abs_end = byte_base.saturating_add(end_in_line as u64);
                matches.push(SearchMatch {
                    line: line_no,
                    range: ByteOffset(abs_start)..ByteOffset(abs_end),
                    preview: line.to_owned(),
                });
            } else {
                // Non-length-preserving Unicode case folding: anchor safely to line span.
                matches.push(SearchMatch {
                    line: line_no,
                    range: ByteOffset(byte_base)
                        ..ByteOffset(byte_base.saturating_add(line.len() as u64)),
                    preview: line.to_owned(),
                });
            }
            if matches.len() >= query.max_results {
                return Ok(matches);
            }
            offset += pos + needle_cmp.len().max(1);
        }
        byte_base = byte_base
            .saturating_add(line.len() as u64)
            .saturating_add(1);
    }

    Ok(matches)
}
