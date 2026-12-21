//! Bounded OSC sequence parser (`133`, `7501`, `7577`, and `INV-SURF-24` `OSC 8`).

use crate::ProtoError;
use alloc::format;
use alloc::string::{String, ToString};

/// Hard byte cap for a single OSC control sequence body (`DEF-001` / `INV-SURF-24`).
pub const MAX_OSC_BYTES: usize = 4 * 1024;

/// `OSC 133` semantic shell integration marker kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Osc133Marker {
    PromptStart,
    PromptEnd,
    CommandStart,
    CommandEnd { exit_code: Option<i32> },
}

/// `OSC 7501` agent lifecycle state emitted into terminal status bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Osc7501State {
    Working,
    Idle,
    NeedsApproval,
    Blocked,
}

/// Decoded bounded OSC event produced by [`parse_osc_sequence`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OscEvent {
    Shell133(Osc133Marker),
    Agent7501 {
        state: Osc7501State,
        tag: Option<String>,
    },
    Meta7577 {
        key: String,
        value: String,
    },
    Hyperlink8 {
        id: Option<String>,
        uri: String,
        has_bidi_controls: bool,
    },
}

/// Parses one complete OSC sequence (`ESC ] ... BEL` or `ESC ] ... ESC \`).
///
/// Rejects sequences exceeding [`MAX_OSC_BYTES`], malformed terminators, invalid UTF-8,
/// disallowed `OSC 8` schemes, UNC `file://\\` links, and Bidi override controls per
/// `INV-SURF-24`.
pub fn parse_osc_sequence(input: &[u8]) -> Result<OscEvent, ProtoError> {
    if input.len() > MAX_OSC_BYTES {
        return Err(ProtoError::FrameTooLarge {
            len: input.len(),
            cap: MAX_OSC_BYTES,
        });
    }
    if input.len() < 3 || input[0] != 0x1b || input[1] != b']' {
        return Err(ProtoError::Codec("missing OSC introducer".into()));
    }
    let body_bytes = if input.ends_with(&[0x07]) {
        &input[2..input.len() - 1]
    } else if input.ends_with(&[0x1b, b'\\']) && input.len() >= 4 {
        &input[2..input.len() - 2]
    } else {
        return Err(ProtoError::Codec("missing OSC terminator".into()));
    };

    let body = core::str::from_utf8(body_bytes)
        .map_err(|_| ProtoError::Codec("OSC sequence is not valid UTF-8".into()))?;
    let (code_str, payload) = body
        .split_once(';')
        .ok_or_else(|| ProtoError::Codec("OSC sequence missing ';' separator".into()))?;

    match code_str {
        "133" => parse_osc_133(payload),
        "7501" => parse_osc_7501(payload),
        "7577" => parse_osc_7577(payload),
        "8" => parse_osc_8(payload),
        other => Err(ProtoError::Codec(format!("unsupported OSC code: {other}"))),
    }
}

fn contains_bidi_control(s: &str) -> bool {
    s.chars().any(|c| {
        let code = c as u32;
        matches!(code, 0x202A..=0x202E | 0x2066..=0x2069 | 0x200E | 0x200F | 0x061C)
    })
}

fn has_control_char(s: &str) -> bool {
    s.chars()
        .any(|c| c.is_ascii_control() || ('\u{0080}'..='\u{009F}').contains(&c))
}

fn parse_osc_133(payload: &str) -> Result<OscEvent, ProtoError> {
    if has_control_char(payload) || contains_bidi_control(payload) {
        return Err(ProtoError::Codec("control byte in OSC 133 payload".into()));
    }
    let mut parts = payload.split(';');
    let kind = parts
        .next()
        .ok_or_else(|| ProtoError::Codec("empty OSC 133 payload".into()))?;
    let marker = match kind {
        "A" => Osc133Marker::PromptStart,
        "B" => Osc133Marker::PromptEnd,
        "C" => Osc133Marker::CommandStart,
        "D" => {
            let exit_code = match parts.next() {
                None | Some("") => None,
                Some(raw) => {
                    let parsed = raw
                        .parse::<i32>()
                        .map_err(|_| ProtoError::Codec("invalid OSC 133 exit code".into()))?;
                    Some(parsed)
                }
            };
            Osc133Marker::CommandEnd { exit_code }
        }
        _ => return Err(ProtoError::Codec("unknown OSC 133 marker".into())),
    };
    Ok(OscEvent::Shell133(marker))
}

fn parse_osc_7501(payload: &str) -> Result<OscEvent, ProtoError> {
    if has_control_char(payload) || contains_bidi_control(payload) {
        return Err(ProtoError::Codec(
            "disallowed control char in OSC 7501".into(),
        ));
    }
    let (state_raw, tag) = match payload.split_once(';') {
        Some((s, t)) => {
            if t.len() > 128 {
                return Err(ProtoError::FrameTooLarge {
                    len: t.len(),
                    cap: 128,
                });
            }
            (s, Some(t.to_string()))
        }
        None => (payload, None),
    };
    let state = match state_raw {
        "working" => Osc7501State::Working,
        "idle" => Osc7501State::Idle,
        "needs_approval" => Osc7501State::NeedsApproval,
        "blocked" => Osc7501State::Blocked,
        _ => return Err(ProtoError::Codec("unknown OSC 7501 state".into())),
    };
    Ok(OscEvent::Agent7501 { state, tag })
}

fn parse_osc_7577(payload: &str) -> Result<OscEvent, ProtoError> {
    if has_control_char(payload) || contains_bidi_control(payload) {
        return Err(ProtoError::Codec(
            "disallowed control char in OSC 7577".into(),
        ));
    }
    let (key, value) = payload
        .split_once('=')
        .ok_or_else(|| ProtoError::Codec("OSC 7577 missing '='".into()))?;
    if key.is_empty() || key.len() > 64 {
        return Err(ProtoError::Codec("invalid OSC 7577 key length".into()));
    }
    if !key
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
    {
        return Err(ProtoError::Codec("invalid OSC 7577 key chars".into()));
    }
    if value.len() > 512 {
        return Err(ProtoError::FrameTooLarge {
            len: value.len(),
            cap: 512,
        });
    }
    Ok(OscEvent::Meta7577 {
        key: key.to_string(),
        value: value.to_string(),
    })
}

fn parse_osc_8(payload: &str) -> Result<OscEvent, ProtoError> {
    let (params, uri) = payload
        .split_once(';')
        .ok_or_else(|| ProtoError::Codec("OSC 8 missing params separator".into()))?;
    if has_control_char(params) || has_control_char(uri) {
        return Err(ProtoError::Codec("control byte in OSC 8 payload".into()));
    }
    if contains_bidi_control(params) || contains_bidi_control(uri) {
        return Err(ProtoError::Codec("bidi override blocked in OSC 8".into()));
    }

    let mut id: Option<String> = None;
    for pair in params.split(':').filter(|p| !p.is_empty()) {
        if let Some((k, v)) = pair.split_once('=')
            && k == "id"
        {
            if v.len() > 128 {
                return Err(ProtoError::FrameTooLarge {
                    len: v.len(),
                    cap: 128,
                });
            }
            id = Some(v.to_string());
        }
    }

    // Empty URI closes an active OSC 8 hyperlink span.
    if uri.is_empty() {
        return Ok(OscEvent::Hyperlink8 {
            id,
            uri: String::new(),
            has_bidi_controls: false,
        });
    }

    if uri.bytes().any(|b| b.is_ascii_whitespace()) {
        return Err(ProtoError::Codec("whitespace in OSC 8 URI".into()));
    }

    let lower = uri.to_ascii_lowercase();
    let scheme_ok = if let Some(rest) = lower.strip_prefix("https://") {
        !rest.is_empty() && !rest.starts_with('/')
    } else if let Some(rest) = lower.strip_prefix("http://") {
        !rest.is_empty() && !rest.starts_with('/')
    } else if let Some(rest) = lower.strip_prefix("sharbh://v1/") {
        !rest.is_empty()
    } else if lower.starts_with("file://") {
        is_safe_local_file_uri(&lower)
    } else {
        false
    };
    if !scheme_ok {
        return Err(ProtoError::Codec("disallowed OSC 8 URI scheme".into()));
    }

    Ok(OscEvent::Hyperlink8 {
        id,
        uri: uri.to_string(),
        has_bidi_controls: false,
    })
}

fn is_safe_local_file_uri(lower_uri: &str) -> bool {
    let Some(rest) = lower_uri.strip_prefix("file://") else {
        return false;
    };
    if rest.contains('\\') || rest.contains("%5c") {
        return false;
    }
    if rest.starts_with('/') && !rest.starts_with("//") {
        return true;
    }
    if let Some(after_host) = rest.strip_prefix("localhost/") {
        return !after_host.starts_with('/');
    }
    false
}
