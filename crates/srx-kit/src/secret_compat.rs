//! Target-gated secret-matcher facade keeping `srx-kit` `wasm32`-clean without `cedar-policy`.

#[cfg(not(target_arch = "wasm32"))]
pub use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScrubStatus {
    Clean,
    SecretFound { rule: &'static str },
}

#[cfg(target_arch = "wasm32")]
pub trait SecretMatcher {
    fn scan(&self, bytes: &[u8]) -> ScrubStatus;
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Default, Clone, Copy)]
pub struct LinearSecretMatcher;

#[cfg(target_arch = "wasm32")]
impl LinearSecretMatcher {
    pub const fn new() -> Self {
        Self
    }
}

#[cfg(target_arch = "wasm32")]
impl SecretMatcher for LinearSecretMatcher {
    fn scan(&self, bytes: &[u8]) -> ScrubStatus {
        const PATTERNS: &[(&str, &[u8])] = &[
            ("aws-access-key", b"AKIA"),
            ("github-token", b"ghp_"),
            ("api-key", b"sk-"),
            ("private-key", b"-----BEGIN "),
        ];
        for &(rule, needle) in PATTERNS {
            if bytes.windows(needle.len()).any(|w| w == needle) {
                return ScrubStatus::SecretFound { rule };
            }
        }
        ScrubStatus::Clean
    }
}

pub(crate) fn is_bidi_or_invisible_control(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{061C}'
            | '\u{200B}'
            | '\u{200C}'
            | '\u{200D}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

/// Strips 7-bit/8-bit ANSI/C1 escape sequences, `\0`, bidi controls, invisible format chars,
/// and non-whitespace control characters before secret redaction runs.
pub(crate) fn strip_unsafe_before_redact(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']' | 'P' | 'X' | '^' | '_') => {
                    let _ = chars.next();
                    while let Some(next) = chars.next() {
                        if next == '\x07' || next == '\u{009C}' {
                            break;
                        }
                        if next == '\x1b' && chars.peek() == Some(&'\\') {
                            let _ = chars.next();
                            break;
                        }
                    }
                }
                Some(next) if (' '..='/').contains(&next) => {
                    let _ = chars.next();
                    for tail in chars.by_ref() {
                        if ('0'..='~').contains(&tail) {
                            break;
                        }
                    }
                }
                Some(next) if ('0'..='~').contains(&next) => {
                    let _ = chars.next();
                }
                _ => {}
            }
            continue;
        }
        if ch == '\u{009B}' {
            for next in chars.by_ref() {
                if ('@'..='~').contains(&next) {
                    break;
                }
            }
            continue;
        }
        if matches!(
            ch,
            '\u{0090}' | '\u{0098}' | '\u{009D}' | '\u{009E}' | '\u{009F}'
        ) {
            while let Some(next) = chars.next() {
                if next == '\x07' || next == '\u{009C}' {
                    break;
                }
                if next == '\x1b' && chars.peek() == Some(&'\\') {
                    let _ = chars.next();
                    break;
                }
            }
            continue;
        }
        if ch == '\0' || is_bidi_or_invisible_control(ch) {
            continue;
        }
        if ch.is_control() && !ch.is_whitespace() {
            continue;
        }
        out.push(ch);
    }
    out
}
