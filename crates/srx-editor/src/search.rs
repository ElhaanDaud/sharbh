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

fn glob_match(pat: &[u8], text: &[u8]) -> bool {
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star_pi: Option<usize> = None;
    let mut star_ti: usize = 0;

    while ti < text.len() {
        if pi + 1 < pat.len() && pat[pi] == b'*' && pat[pi + 1] == b'*' {
            // Double-star matches across '/' path separators.
            while pi < pat.len() && pat[pi] == b'*' {
                pi += 1;
            }
            if pi < pat.len() && pat[pi] == b'/' {
                pi += 1;
            }
            if pi == pat.len() {
                return true;
            }
            for k in ti..=text.len() {
                if glob_match(&pat[pi..], &text[k..]) {
                    return true;
                }
            }
            return false;
        } else if pi < pat.len() && pat[pi] == b'*' {
            star_pi = Some(pi);
            star_ti = ti;
            pi += 1;
        } else if pi < pat.len() && pat[pi] == b'?' && text[ti] != b'/' {
            pi += 1;
            ti += 1;
        } else if pi < pat.len() && pat[pi] == b'[' {
            if let Some((end, ok)) = match_char_class(&pat[pi + 1..], text[ti])
                && ok
            {
                pi += 1 + end + 1;
                ti += 1;
                continue;
            }
            if let Some(sp) = star_pi {
                if text[star_ti] == b'/' {
                    return false;
                }
                star_ti += 1;
                ti = star_ti;
                pi = sp + 1;
            } else {
                return false;
            }
        } else if pi < pat.len() && pat[pi] == text[ti] {
            pi += 1;
            ti += 1;
        } else if let Some(sp) = star_pi {
            if text[star_ti] == b'/' {
                return false;
            }
            star_ti += 1;
            ti = star_ti;
            pi = sp + 1;
        } else {
            return false;
        }
    }

    while pi < pat.len() && pat[pi] == b'*' {
        pi += 1;
    }
    pi == pat.len()
}

fn match_char_class(rest: &[u8], ch: u8) -> Option<(usize, bool)> {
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
    Some((close, if neg { !found } else { found }))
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
        score += bonus;
        prev_match = Some(idx);
        indices.push(idx);
    }

    // Prefer shorter candidates on ties.
    score -= (c_chars.len() as i32) / 16;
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
            let abs_start = byte_base + (offset + pos) as u64;
            let abs_end = abs_start + query.needle.len() as u64;
            if query.case_sensitive || line.len() == haystack.len() {
                matches.push(SearchMatch {
                    line: line_no,
                    range: ByteOffset(abs_start)..ByteOffset(abs_end),
                    preview: line.to_owned(),
                });
            } else {
                // Non-length-preserving Unicode case folding: anchor safely to line span.
                matches.push(SearchMatch {
                    line: line_no,
                    range: ByteOffset(byte_base)..ByteOffset(byte_base + line.len() as u64),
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
