//! Zed-compatible CLI open target and flag parsing (`FF-165`).
//!
//! Supports `srx [path[:line[:col]]]`, `--wait`, `--diff <LEFT> <RIGHT>`, `--add`, `--new`,
//! stdin `-`, and validated `ssh://[user@]host[:port]/path` remote URIs.

use serde::{Deserialize, Serialize};
use std::io::Read;

/// Maximum bytes read from stdin when `-` is passed.
pub const MAX_OPEN_STDIN_BYTES: usize = 1024 * 1024;
/// Maximum byte length of a single CLI open target argument.
pub const MAX_OPEN_TARGET_BYTES: usize = 2_048;

/// One validated CLI open target passed to `srx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OpenTarget {
    LocalFile {
        path: String,
        line: Option<usize>,
        col: Option<usize>,
    },
    Stdin,
    SshRemote {
        user: Option<String>,
        host: String,
        port: Option<u16>,
        path: String,
    },
}

/// Validated dispatch plan for Zed-style CLI open invocations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenDispatchPlan {
    pub targets: Vec<OpenTarget>,
    pub wait: bool,
    pub add_to_window: bool,
    pub new_window: bool,
    pub diff_pair: Option<(OpenTarget, OpenTarget)>,
}

fn is_bidi(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn has_forbidden_chars(s: &str) -> bool {
    s.chars().any(|c| c.is_control() || is_bidi(c))
}

fn has_shell_meta(s: &str) -> bool {
    s.chars().any(|c| {
        c.is_whitespace()
            || matches!(
                c,
                ';' | '|' | '&' | '`' | '$' | '(' | ')' | '<' | '>' | '\'' | '"' | '\\'
            )
    })
}

fn split_windows_drive(raw: &str) -> (&str, &str) {
    let bytes = raw.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        (&raw[..2], &raw[2..])
    } else {
        ("", raw)
    }
}

fn parse_ssh_uri(raw: &str) -> Result<OpenTarget, String> {
    let rest = raw
        .strip_prefix("ssh://")
        .ok_or_else(|| "expected ssh:// prefix".to_owned())?;
    if rest.is_empty() || has_forbidden_chars(rest) || has_shell_meta(rest) {
        return Err(format!("invalid SSH URI `{raw}`"));
    }
    let (authority, path_part) = match rest.split_once('/') {
        Some((auth, p)) => (auth, format!("/{p}")),
        None => (rest, "/".to_owned()),
    };
    if authority.is_empty() {
        return Err(format!("SSH URI missing host: `{raw}`"));
    }
    let (user, host_port) = match authority.rsplit_once('@') {
        Some((u, hp)) => {
            if u.is_empty()
                || u.starts_with('-')
                || !u
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
            {
                return Err(format!("invalid SSH username in `{raw}`"));
            }
            (Some(u.to_owned()), hp)
        }
        None => (None, authority),
    };

    let (host, port) = if let Some(after_open) = host_port.strip_prefix('[') {
        let (ipv6, tail) = after_open
            .split_once(']')
            .ok_or_else(|| format!("unclosed IPv6 host in `{raw}`"))?;
        if ipv6.is_empty() || !ipv6.chars().all(|c| c.is_ascii_hexdigit() || c == ':') {
            return Err(format!("invalid IPv6 host in `{raw}`"));
        }
        let port = if tail.is_empty() {
            None
        } else if let Some(p_str) = tail.strip_prefix(':') {
            let p = p_str
                .parse::<u16>()
                .map_err(|_| format!("invalid SSH port in `{raw}`"))?;
            if p == 0 {
                return Err(format!("SSH port must be non-zero in `{raw}`"));
            }
            Some(p)
        } else {
            return Err(format!("invalid SSH host suffix in `{raw}`"));
        };
        (ipv6.to_owned(), port)
    } else {
        let (h, p_opt) = match host_port.rsplit_once(':') {
            Some((h, p_str)) => {
                let p = p_str
                    .parse::<u16>()
                    .map_err(|_| format!("invalid SSH port in `{raw}`"))?;
                if p == 0 {
                    return Err(format!("SSH port must be non-zero in `{raw}`"));
                }
                (h, Some(p))
            }
            None => (host_port, None),
        };
        if h.is_empty()
            || h.starts_with('-')
            || !h
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
        {
            return Err(format!("invalid SSH host `{h}` in `{raw}`"));
        }
        (h.to_owned(), p_opt)
    };

    Ok(OpenTarget::SshRemote {
        user,
        host,
        port,
        path: path_part,
    })
}

impl OpenTarget {
    /// Parses and validates one CLI open target (`-`, `ssh://...`, or `path[:line[:col]]`).
    pub fn parse(raw: &str) -> Result<Self, String> {
        if raw.is_empty() || raw.len() > MAX_OPEN_TARGET_BYTES {
            return Err(format!(
                "open target length must be 1..={MAX_OPEN_TARGET_BYTES} bytes"
            ));
        }
        if has_forbidden_chars(raw) {
            return Err("open target contains control or Unicode BiDi characters".to_owned());
        }
        if raw == "-" {
            return Ok(Self::Stdin);
        }
        if raw.starts_with("ssh://") {
            return parse_ssh_uri(raw);
        }
        let (drive, rest) = split_windows_drive(raw);
        if rest.is_empty() {
            return Err(format!("invalid local open target `{raw}`"));
        }
        // Parse optional trailing `:line` or `:line:col` suffixes.
        let mut parts = rest.rsplitn(3, ':');
        let last = parts.next();
        let prev = parts.next();
        let head = parts.next();
        let (path_body, line, col) = match (head, prev, last) {
            (Some(h), Some(l), Some(c))
                if !h.is_empty()
                    && !l.is_empty()
                    && !c.is_empty()
                    && l.bytes().all(|b| b.is_ascii_digit())
                    && c.bytes().all(|b| b.is_ascii_digit()) =>
            {
                let ln = l
                    .parse::<usize>()
                    .map_err(|_| format!("invalid line number `{l}`"))?;
                let cl = c
                    .parse::<usize>()
                    .map_err(|_| format!("invalid column number `{c}`"))?;
                (h, Some(ln), Some(cl))
            }
            (Some(h), Some(l), Some(c))
                if !c.is_empty() && c.bytes().all(|b| b.is_ascii_digit()) =>
            {
                let ln = c
                    .parse::<usize>()
                    .map_err(|_| format!("invalid line number `{c}`"))?;
                // Preserve earlier colon in path (e.g. `foo:bar:12`).
                let prefix_len = rest.len().saturating_sub(c.len() + 1);
                let _ = (h, l);
                (&rest[..prefix_len], Some(ln), None)
            }
            (None, Some(h), Some(l))
                if !h.is_empty() && !l.is_empty() && l.bytes().all(|b| b.is_ascii_digit()) =>
            {
                let ln = l
                    .parse::<usize>()
                    .map_err(|_| format!("invalid line number `{l}`"))?;
                (h, Some(ln), None)
            }
            _ => (rest, None, None),
        };
        let path = format!("{drive}{path_body}");
        if path.is_empty() {
            return Err(format!("open target path is empty: `{raw}`"));
        }
        Ok(Self::LocalFile { path, line, col })
    }
}

/// Validates and builds an [`OpenDispatchPlan`] from CLI flags and positional targets.
pub fn build_open_dispatch_plan(
    raw_targets: &[String],
    wait: bool,
    add_to_window: bool,
    new_window: bool,
    diff_args: Option<&[String]>,
) -> Result<OpenDispatchPlan, String> {
    if add_to_window && new_window {
        return Err("--add and --new cannot be combined".to_owned());
    }
    let mut targets = Vec::with_capacity(raw_targets.len());
    for raw in raw_targets {
        targets.push(OpenTarget::parse(raw)?);
    }
    let diff_pair = match diff_args {
        Some(pair) if pair.len() == 2 => {
            Some((OpenTarget::parse(&pair[0])?, OpenTarget::parse(&pair[1])?))
        }
        Some(_) => return Err("--diff requires exactly 2 target paths".to_owned()),
        None => None,
    };
    Ok(OpenDispatchPlan {
        targets,
        wait,
        add_to_window,
        new_window,
        diff_pair,
    })
}

/// Reads bounded stdin bytes when `-` is requested in a non-TTY invocation.
pub fn read_bounded_stdin_len() -> Result<usize, String> {
    let mut buf = Vec::new();
    let mut limited = std::io::stdin().take((MAX_OPEN_STDIN_BYTES as u64) + 1);
    limited
        .read_to_end(&mut buf)
        .map_err(|e| format!("failed reading stdin: {e}"))?;
    if buf.len() > MAX_OPEN_STDIN_BYTES {
        return Err(format!("stdin exceeds {MAX_OPEN_STDIN_BYTES} byte limit"));
    }
    Ok(buf.len())
}
