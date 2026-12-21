//! Safe Markdown WYSIWYG/LaTeX parser with `600 KiB` auto-raw fallback (`FF-051`).
//!
//! Blocks raw HTML tags, `javascript:`/`data:` link schemes, dangerous TeX
//! primitives, and excessive brace nesting with zero script execution.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Maximum byte size parsed into structured WYSIWYG blocks (`600 KiB`).
pub const MAX_MARKDOWN_WYSIWYG_BYTES: usize = 600 * 1024;
/// Maximum brace nesting depth permitted inside LaTeX math expressions.
pub const MAX_LATEX_NESTING_DEPTH: usize = 32;

const BLOCKED_TEX_COMMANDS: &[&str] = &[
    "\\write18",
    "\\input",
    "\\include",
    "\\openout",
    "\\openin",
    "\\catcode",
    "\\def",
    "\\edef",
    "\\gdef",
    "\\xdef",
    "\\csname",
    "\\immediate",
    "\\special",
];

/// Sanitized block emitted by [`parse_safe_markdown`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarkdownBlock {
    Heading { level: u8, text: String },
    Paragraph(String),
    CodeFence { lang: String, body: String },
    MermaidFence(String),
    MathBlock(String),
    ListItem(String),
    RawFallback { reason: String, raw_bytes: usize },
}

/// Output of [`parse_safe_markdown`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedMarkdownDoc {
    pub blocks: Vec<MarkdownBlock>,
    pub fell_back_to_raw: bool,
    pub inline_math_count: usize,
    pub stripped_html_count: usize,
}

/// Errors returned by [`sanitize_latex_expr`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum MarkdownError {
    #[error("dangerous TeX primitive rejected: {command}")]
    BlockedTexCommand { command: &'static str },
    #[error("dangerous TeX URL scheme rejected")]
    BlockedTexUrl,
    #[error("LaTeX brace nesting exceeds {MAX_LATEX_NESTING_DEPTH}")]
    LatexNestingExceeded,
}

/// Validates and returns a safe LaTeX math expression with zero dangerous primitives.
pub fn sanitize_latex_expr(expr: &str) -> Result<String, MarkdownError> {
    let lower = expr.to_ascii_lowercase();
    for cmd in BLOCKED_TEX_COMMANDS {
        if let Some(idx) = lower.find(cmd) {
            let after = idx + cmd.len();
            let boundary_ok = lower[after..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphabetic());
            if boundary_ok {
                return Err(MarkdownError::BlockedTexCommand { command: cmd });
            }
        }
    }
    if lower.contains("\\url{javascript:") || lower.contains("\\href{javascript:") {
        return Err(MarkdownError::BlockedTexUrl);
    }
    let mut depth = 0usize;
    let mut escaped = false;
    for ch in expr.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '{' {
            depth += 1;
            if depth > MAX_LATEX_NESTING_DEPTH {
                return Err(MarkdownError::LatexNestingExceeded);
            }
        } else if ch == '}' {
            depth = depth.saturating_sub(1);
        }
    }
    Ok(expr.trim().to_owned())
}

/// Parses Markdown into safe blocks; drops to `RawFallback` above `600 KiB`.
pub fn parse_safe_markdown(input: &str) -> ParsedMarkdownDoc {
    if input.len() > MAX_MARKDOWN_WYSIWYG_BYTES {
        return ParsedMarkdownDoc {
            blocks: vec![MarkdownBlock::RawFallback {
                reason: format!(
                    "markdown size {} B exceeds {} B WYSIWYG cap",
                    input.len(),
                    MAX_MARKDOWN_WYSIWYG_BYTES
                ),
                raw_bytes: input.len(),
            }],
            fell_back_to_raw: true,
            inline_math_count: 0,
            stripped_html_count: 0,
        };
    }

    let mut blocks = Vec::new();
    let mut inline_math_count = 0usize;
    let mut stripped_html_count = 0usize;

    let lines: Vec<&str> = input.lines().collect();
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        if let Some(after_fence) = trimmed.strip_prefix("```") {
            let lang = after_fence.trim().to_ascii_lowercase();
            let mut body_lines = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                body_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            let body = body_lines.join("\n");
            if lang == "mermaid" {
                blocks.push(MarkdownBlock::MermaidFence(body));
            } else {
                blocks.push(MarkdownBlock::CodeFence { lang, body });
            }
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("$$") {
            let mut math_buf = Vec::new();
            if let Some(inline_body) = rest.strip_suffix("$$")
                && rest.len() >= 2
            {
                math_buf.push(inline_body);
                i += 1;
            } else {
                if !rest.is_empty() {
                    math_buf.push(rest);
                }
                i += 1;
                while i < lines.len() {
                    let cur = lines[i].trim();
                    if let Some(before) = cur.strip_suffix("$$") {
                        if !before.is_empty() {
                            math_buf.push(before);
                        }
                        i += 1;
                        break;
                    }
                    math_buf.push(cur);
                    i += 1;
                }
            }
            let raw_math = math_buf.join("\n");
            match sanitize_latex_expr(&raw_math) {
                Ok(safe) => blocks.push(MarkdownBlock::MathBlock(safe)),
                Err(err) => {
                    blocks.push(MarkdownBlock::Paragraph(format!("[blocked-math: {err}]")));
                }
            }
            continue;
        }

        let hash_count = trimmed.bytes().take_while(|b| *b == b'#').count();
        if (1..=6).contains(&hash_count) && trimmed.as_bytes().get(hash_count) == Some(&b' ') {
            let (safe, math_n, html_n) = sanitize_inline_text(&trimmed[hash_count + 1..]);
            inline_math_count += math_n;
            stripped_html_count += html_n;
            blocks.push(MarkdownBlock::Heading {
                level: hash_count as u8,
                text: safe,
            });
            i += 1;
            continue;
        }

        if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            let (safe, math_n, html_n) = sanitize_inline_text(item);
            inline_math_count += math_n;
            stripped_html_count += html_n;
            blocks.push(MarkdownBlock::ListItem(safe));
            i += 1;
            continue;
        }

        let (safe, math_n, html_n) = sanitize_inline_text(trimmed);
        inline_math_count += math_n;
        stripped_html_count += html_n;
        if !safe.is_empty() {
            blocks.push(MarkdownBlock::Paragraph(safe));
        }
        i += 1;
    }

    ParsedMarkdownDoc {
        blocks,
        fell_back_to_raw: false,
        inline_math_count,
        stripped_html_count,
    }
}

fn sanitize_inline_text(input: &str) -> (String, usize, usize) {
    let (no_html, stripped_html_count) = strip_raw_html(input);
    let neutralized = neutralize_unsafe_links(&no_html);
    let (final_text, inline_math_count) = sanitize_inline_math(&neutralized);
    (
        final_text.trim().to_owned(),
        inline_math_count,
        stripped_html_count,
    )
}

fn strip_raw_html(input: &str) -> (String, usize) {
    let mut out = String::with_capacity(input.len());
    let mut stripped = 0usize;
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut in_tag = String::new();
            let mut closed = false;
            for next in chars.by_ref() {
                if next == '>' {
                    closed = true;
                    break;
                }
                in_tag.push(next);
            }
            if closed {
                let tag_lower = in_tag.trim().to_ascii_lowercase();
                stripped += 1;
                // Drop script/style inner tags cleanly when written as single-line tags.
                if tag_lower.starts_with("script") {
                    // Already consumed opening tag; subsequent text up to </script> is skipped below.
                    let mut rest = String::new();
                    rest.extend(chars.by_ref());
                    let rest_lower = rest.to_ascii_lowercase();
                    if let Some(end_idx) = rest_lower.find("</script>") {
                        let tail = &rest[end_idx + "</script>".len()..];
                        let (cleaned_tail, more) = strip_raw_html(tail);
                        out.push_str(&cleaned_tail);
                        stripped += more + 1;
                    }
                    break;
                }
                continue;
            }
            out.push('<');
            out.push_str(&in_tag);
        } else {
            out.push(ch);
        }
    }
    (out, stripped)
}

fn neutralize_unsafe_links(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while i < input.len() {
        let rest_lower = &lower[i..];
        if rest_lower.starts_with("javascript:") || rest_lower.starts_with("data:text/html") {
            out.push_str("[blocked-scheme]");
            // Skip through the rest of the unsafe URI token up to whitespace or closing delimiter.
            while i < input.len() {
                let Some(ch) = input[i..].chars().next() else {
                    break;
                };
                if ch.is_whitespace() || ch == ')' || ch == '"' || ch == '\'' {
                    break;
                }
                i += ch.len_utf8();
            }
        } else if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn sanitize_inline_math(input: &str) -> (String, usize) {
    let mut out = String::with_capacity(input.len());
    let mut count = 0usize;
    let bytes = input.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'$'
            && (i == 0 || bytes[i - 1] != b'\\')
            && let Some(rel_end) = input[i + 1..].find('$')
        {
            let expr = &input[i + 1..i + 1 + rel_end];
            if !expr.trim().is_empty() {
                count += 1;
                match sanitize_latex_expr(expr) {
                    Ok(safe) => {
                        out.push('$');
                        out.push_str(&safe);
                        out.push('$');
                    }
                    Err(err) => {
                        out.push_str(&format!("[blocked-math: {err}]"));
                    }
                }
                i += rel_end + 2;
                continue;
            }
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    (out, count)
}
