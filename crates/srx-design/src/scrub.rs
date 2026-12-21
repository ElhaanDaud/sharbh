//! Fail-closed DOM and CSS secret scrubbing before returning Design Mode data to agents.

use crate::sourcemap::SourceNavigationTarget;
use serde::{Deserialize, Serialize};
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::TrustRank;
use srx_webview::ElementRef;
use std::collections::BTreeMap;

/// Maximum CSS token diffs emitted per inspected element.
pub const MAX_CSS_DIFF_PROPS: usize = 128;
/// Maximum byte length of a CSS property name.
pub const MAX_CSS_PROP_NAME_BYTES: usize = 128;
/// Maximum byte length of a CSS property value.
pub const MAX_CSS_PROP_VALUE_BYTES: usize = 512;
/// Maximum byte length of a sanitized CSS selector.
pub const MAX_SELECTOR_BYTES: usize = 256;
/// Maximum byte length of a sanitized HTML tag name.
pub const MAX_TAG_NAME_BYTES: usize = 64;
/// Maximum byte length of a text excerpt (dropped completely for password/hidden inputs).
pub const MAX_TEXT_EXCERPT_BYTES: usize = 512;

const REDACTED_MARKER: &str = "[REDACTED:SRX]";

/// Optional 0-based generated bundle location captured by the browser inspector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratedSourceHint {
    pub generated_line: u32,
    pub generated_column: u32,
}

/// Raw DOM inspection envelope produced inside the browser process.
/// Never serialize or forward this struct directly to `srx-agent`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawDomInspection {
    pub element_ref: ElementRef,
    pub tag_name: String,
    pub input_type: Option<String>,
    pub css_selector: String,
    pub attributes: BTreeMap<String, String>,
    pub computed_styles: BTreeMap<String, String>,
    pub proposed_styles: BTreeMap<String, String>,
    pub text_excerpt: Option<String>,
    pub raw_html: Option<String>,
    pub cookies: Option<String>,
    pub auth_headers: Option<BTreeMap<String, String>>,
    pub source_hint: Option<GeneratedSourceHint>,
}

/// Sanitized single CSS property diff (`before != after`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CssTokenDiff {
    pub property: String,
    pub before: String,
    pub after: String,
}

/// Workspace-relative source location returned to agents (never leaks host absolute paths).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizedSourceLocation {
    pub relative_path: String,
    pub line: u32,
    pub column: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
}

/// Agent-safe Design Mode inspection payload (`FF-098`, `TrustRank::UntrustedExternal`).
///
/// Structurally omits `raw_html`, `cookies`, `auth_headers`, raw `attributes`, and password text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizedDesignPayload {
    pub trust_rank: TrustRank,
    pub element_handle: String,
    pub frame_epoch: u64,
    pub role: String,
    pub tag_name: String,
    pub css_selector: String,
    pub css_token_diffs: Vec<CssTokenDiff>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_location: Option<SanitizedSourceLocation>,
    pub redaction_count: usize,
}

fn truncate_utf8(input: &str, max_bytes: usize) -> String {
    if input.len() <= max_bytes {
        return input.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !input.is_char_boundary(end) {
        end -= 1;
    }
    input[..end].to_owned()
}

fn is_valid_css_prop_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_CSS_PROP_NAME_BYTES
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn is_sensitive_attr_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    lower.starts_with("on")
        || matches!(
            lower.as_str(),
            "value"
                | "cookie"
                | "set-cookie"
                | "authorization"
                | "password"
                | "token"
                | "csrf"
                | "x-csrf-token"
                | "api-key"
                | "apikey"
                | "secret"
        )
        || lower.contains("token")
        || lower.contains("secret")
        || lower.contains("password")
        || lower.contains("cookie")
        || lower.contains("auth")
        || lower.contains("csrf")
}

fn is_sensitive_input_type(input_type: Option<&str>) -> bool {
    matches!(
        input_type.map(str::to_ascii_lowercase).as_deref(),
        Some("password" | "hidden")
    )
}

fn redact_bearer_and_headers(input: &str, redactions: &mut usize) -> String {
    let mut out = input.to_owned();
    // Redact `Bearer <token>` sequences case-insensitively.
    loop {
        let lower = out.to_ascii_lowercase();
        let Some(pos) = lower.find("bearer ") else {
            break;
        };
        let token_start = pos + 7;
        let tail = &out[token_start..];
        let token_len = tail
            .bytes()
            .take_while(|b| {
                !b.is_ascii_whitespace() && *b != b'"' && *b != b'\'' && *b != b';' && *b != b','
            })
            .count();
        if token_len == 0 || tail.starts_with(REDACTED_MARKER) {
            break;
        }
        out.replace_range(token_start..token_start + token_len, REDACTED_MARKER);
        *redactions += 1;
    }

    // Redact Cookie / Set-Cookie header fragments.
    for prefix in ["set-cookie:", "cookie:"] {
        let lower = out.to_ascii_lowercase();
        if let Some(pos) = lower.find(prefix) {
            let val_start = pos + prefix.len();
            let tail = &out[val_start..];
            if !tail.trim_start().starts_with(REDACTED_MARKER) {
                out.truncate(val_start);
                out.push(' ');
                out.push_str(REDACTED_MARKER);
                *redactions += 1;
            }
        }
    }

    // Redact key=value fragments for common session/token/csrf fields.
    for key in ["sessionid=", "session=", "csrf=", "token=", "password="] {
        let lower = out.to_ascii_lowercase();
        if let Some(pos) = lower.find(key) {
            let val_start = pos + key.len();
            let tail = &out[val_start..];
            let val_len = tail
                .bytes()
                .take_while(|b| {
                    !b.is_ascii_whitespace()
                        && *b != b';'
                        && *b != b'&'
                        && *b != b'"'
                        && *b != b'\''
                        && *b != b','
                })
                .count();
            if val_len > 0 && !tail.starts_with(REDACTED_MARKER) {
                out.replace_range(val_start..val_start + val_len, REDACTED_MARKER);
                *redactions += 1;
            }
        }
    }

    out
}

fn redact_jwts(input: &str, redactions: &mut usize) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find("eyJ") {
        out.push_str(&rest[..pos]);
        let candidate = &rest[pos..];
        let tok_len = candidate
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_' || *b == b'.')
            .count();
        let token = &candidate[..tok_len];
        let parts = token.split('.').count();
        if parts == 3 && tok_len >= 20 {
            out.push_str(REDACTED_MARKER);
            *redactions += 1;
        } else {
            out.push_str(token);
        }
        rest = &candidate[tok_len..];
    }
    out.push_str(rest);
    out
}

fn scrub_text(
    matcher: &LinearSecretMatcher,
    raw: &str,
    max_bytes: usize,
    redactions: &mut usize,
) -> String {
    let (stage1, hits) = matcher.redact(raw);
    *redactions += hits as usize;
    let stage2 = redact_bearer_and_headers(&stage1, redactions);
    let stage3 = redact_jwts(&stage2, redactions);
    truncate_utf8(&stage3, max_bytes)
}

/// Scrubs a [`RawDomInspection`] into an agent-safe [`SanitizedDesignPayload`].
pub fn scrub_dom_inspection(
    raw: &RawDomInspection,
    resolved_source: Option<&SourceNavigationTarget>,
) -> SanitizedDesignPayload {
    let matcher = LinearSecretMatcher::new();
    let mut redaction_count: usize = 0;

    // Structurally drop cookies, auth headers, and raw HTML.
    if raw.cookies.as_ref().is_some_and(|c| !c.is_empty()) {
        redaction_count += 1;
    }
    if raw.raw_html.as_ref().is_some_and(|h| !h.is_empty()) {
        redaction_count += 1;
    }
    if let Some(headers) = &raw.auth_headers {
        redaction_count += headers.len();
    }

    // Count dropped sensitive attributes (value/cookie/token/csrf/on*).
    for key in raw.attributes.keys() {
        if is_sensitive_attr_key(key) {
            redaction_count += 1;
        }
    }

    // Never retain password or hidden field text excerpts; scrub check counts if present.
    if let Some(excerpt) = &raw.text_excerpt
        && !excerpt.is_empty()
        && is_sensitive_input_type(raw.input_type.as_deref())
    {
        redaction_count += 1;
    }
    let _ = MAX_TEXT_EXCERPT_BYTES;

    let role = scrub_text(
        &matcher,
        &raw.element_ref.role,
        MAX_TAG_NAME_BYTES,
        &mut redaction_count,
    );
    let tag_name = scrub_text(
        &matcher,
        &raw.tag_name,
        MAX_TAG_NAME_BYTES,
        &mut redaction_count,
    );
    let css_selector = scrub_text(
        &matcher,
        &raw.css_selector,
        MAX_SELECTOR_BYTES,
        &mut redaction_count,
    );

    let mut css_token_diffs = Vec::new();
    for (prop, after_raw) in &raw.proposed_styles {
        if css_token_diffs.len() >= MAX_CSS_DIFF_PROPS {
            break;
        }
        if !is_valid_css_prop_name(prop) {
            redaction_count += 1;
            continue;
        }
        let before_raw = raw
            .computed_styles
            .get(prop)
            .map(String::as_str)
            .unwrap_or_default();
        if before_raw == after_raw.as_str() {
            continue;
        }
        let before = scrub_text(
            &matcher,
            before_raw,
            MAX_CSS_PROP_VALUE_BYTES,
            &mut redaction_count,
        );
        let after = scrub_text(
            &matcher,
            after_raw,
            MAX_CSS_PROP_VALUE_BYTES,
            &mut redaction_count,
        );
        css_token_diffs.push(CssTokenDiff {
            property: prop.clone(),
            before,
            after,
        });
    }

    let source_location = resolved_source.map(|src| SanitizedSourceLocation {
        relative_path: src.relative_path.to_string_lossy().replace('\\', "/"),
        line: src.line,
        column: src.column,
        symbol: src
            .symbol_name
            .as_deref()
            .map(|sym| scrub_text(&matcher, sym, MAX_TAG_NAME_BYTES, &mut redaction_count)),
    });

    SanitizedDesignPayload {
        trust_rank: TrustRank::UntrustedExternal,
        element_handle: raw.element_ref.handle.clone(),
        frame_epoch: raw.element_ref.frame_epoch,
        role,
        tag_name,
        css_selector,
        css_token_diffs,
        source_location,
        redaction_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn strips_cookies_tokens_jwts_and_password_values() -> Result<(), Box<dyn std::error::Error>> {
        let gh_tok = format!("{}{}", "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789");
        let sk_tok = format!("{}{}", "sk-", "proj-1234567890abcdefghij1234567890");
        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJ1c2VyIn0.signaturevalue12345";
        let pw = "SuperSecretPassword!9";
        let cookie = "sessionid=abc123secretcookie; HttpOnly";

        let mut attrs = BTreeMap::new();
        attrs.insert("value".to_owned(), pw.to_owned());
        attrs.insert("onclick".to_owned(), "steal()".to_owned());

        let mut computed = BTreeMap::new();
        computed.insert("color".to_owned(), "rgb(0, 0, 0)".to_owned());
        computed.insert("--bg".to_owned(), format!("Bearer {sk_tok}"));

        let mut proposed = BTreeMap::new();
        proposed.insert("color".to_owned(), "rgb(255, 255, 255)".to_owned());
        proposed.insert("--bg".to_owned(), format!("url(https://x?k={gh_tok})"));

        let mut headers = BTreeMap::new();
        headers.insert("Authorization".to_owned(), format!("Bearer {jwt}"));

        let raw = RawDomInspection {
            element_ref: ElementRef {
                handle: "@e3".to_owned(),
                frame_epoch: 7,
                role: "textbox".to_owned(),
                accessible_name: pw.to_owned(),
            },
            tag_name: "input".to_owned(),
            input_type: Some("password".to_owned()),
            css_selector: format!("input[data-jwt='{jwt}']"),
            attributes: attrs,
            computed_styles: computed,
            proposed_styles: proposed,
            text_excerpt: Some(pw.to_owned()),
            raw_html: Some(format!("<input type=\"password\" value=\"{pw}\">")),
            cookies: Some(cookie.to_owned()),
            auth_headers: Some(headers),
            source_hint: Some(GeneratedSourceHint {
                generated_line: 0,
                generated_column: 0,
            }),
        };

        let src = SourceNavigationTarget {
            relative_path: PathBuf::from("src/Login.tsx"),
            canonical_path: PathBuf::from("/private/tmp/repo/src/Login.tsx"),
            line: 12,
            column: 4,
            symbol_name: Some("LoginForm".to_owned()),
        };

        let payload = scrub_dom_inspection(&raw, Some(&src));
        assert_eq!(payload.trust_rank, TrustRank::UntrustedExternal);
        assert!(payload.redaction_count >= 5);

        let json = serde_json::to_string(&payload)?;
        for forbidden in [
            gh_tok.as_str(),
            sk_tok.as_str(),
            jwt,
            pw,
            "abc123secretcookie",
            "steal()",
            "/private/tmp/repo",
        ] {
            assert!(!json.contains(forbidden), "leaked secret: {forbidden}");
        }
        assert!(json.contains("src/Login.tsx"));
        assert!(json.contains("rgb(255, 255, 255)"));
        Ok(())
    }
}
