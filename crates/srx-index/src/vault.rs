//! Secret-scrubbed multi-CLI `ai-vault` search and safe external conversation importer (`FF-005`, `FF-119`).

use crate::types::{IndexError, MAX_INDEX_BLOB_BYTES, TranscriptImportRecord};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{ContentDigest, TrustRank};
use std::fs;
use std::io::Read;
use std::path::Path;

/// Maximum turns imported from a single external conversation file.
pub const MAX_VAULT_TURNS_PER_FILE: usize = 2_048;
/// Maximum byte length of snippets returned by `search_ai_vault`.
pub const MAX_VAULT_SNIPPET_BYTES: usize = 256;

/// Canonical multi-CLI sources supported by `ai-vault` (`FF-005`).
pub const SUPPORTED_AI_VAULT_CLIS: &[&str] = &[
    "claude",
    "codex",
    "opencode",
    "gemini",
    "cursor",
    "windsurf",
    "aider",
    "cline",
    "roo",
    "continue",
    "copilot",
    "amp",
    "goose",
    "zed",
    "kilo",
    "qwen",
    "kimi",
    "crush",
    "pi",
    "muse",
    "chatgpt",
    "claude-web",
];

const SQLITE_MAGIC_HEADER: &[u8] = b"SQLite format 3\0";

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

/// Single ranked `ai-vault` FTS5 hit stamped with `TrustRank::UntrustedExternal` (`0`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiVaultSearchHit {
    pub source_tool: String,
    pub session_key: String,
    pub turn_index: u32,
    pub snippet: String,
    pub trust_rank: TrustRank,
    pub imported_ns: i64,
}

/// Receipt returned after importing a user-selected external conversation file (`FF-119`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultImportResult {
    pub manifest_id: [u8; 16],
    pub source_tool: String,
    pub session_key: String,
    pub cas_digest: ContentDigest,
    pub turns_imported: usize,
    pub secret_redactions: u32,
    pub trust_rank: TrustRank,
}

/// Rejects symlinks, foreign databases, browser cookie/credential stores, `.env`, and key files.
pub fn validate_external_import_path(path: &Path) -> Result<(), IndexError> {
    if path.as_os_str().is_empty() {
        return Err(IndexError::InvalidInput(
            "import path must not be empty".to_owned(),
        ));
    }
    let raw = path.to_string_lossy();
    if raw.contains('\0') {
        return Err(IndexError::InvalidInput(
            "import path contains null byte".to_owned(),
        ));
    }
    let lower_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    const FORBIDDEN_EXTENSIONS: &[&str] = &[
        ".db",
        ".sqlite",
        ".sqlite3",
        ".sqlite-wal",
        ".sqlite-shm",
        ".wal",
        ".shm",
        ".ldb",
        ".sst",
        ".cookie",
        ".cookies",
        ".pem",
        ".key",
    ];
    if FORBIDDEN_EXTENSIONS
        .iter()
        .any(|ext| lower_name.ends_with(ext))
    {
        return Err(IndexError::InvalidInput(format!(
            "refused forbidden database, cookie, or key file: '{lower_name}'"
        )));
    }
    if lower_name == ".env"
        || lower_name.starts_with(".env.")
        || lower_name == "id_rsa"
        || lower_name == "id_ed25519"
        || lower_name == "cookies"
        || lower_name == "login data"
        || lower_name == "web data"
        || lower_name == "key4.db"
        || lower_name == "logins.json"
        || lower_name == "local state"
    {
        return Err(IndexError::InvalidInput(format!(
            "refused sensitive file: '{lower_name}'"
        )));
    }

    for comp in path.components() {
        let seg = comp.as_os_str().to_string_lossy().to_ascii_lowercase();
        if seg == ".git"
            || seg == ".srx"
            || seg == ".env"
            || seg.starts_with(".env.")
            || seg == "indexeddb"
            || seg == "cookies"
        {
            return Err(IndexError::InvalidInput(format!(
                "refused forbidden path segment: '{seg}'"
            )));
        }
    }

    let meta = fs::symlink_metadata(path)
        .map_err(|e| IndexError::InvalidInput(format!("cannot inspect import path: {e}")))?;
    if meta.file_type().is_symlink() {
        return Err(IndexError::InvalidInput(
            "symlink import paths are forbidden".to_owned(),
        ));
    }
    if !meta.file_type().is_file() {
        return Err(IndexError::InvalidInput(
            "import path must be a regular file".to_owned(),
        ));
    }
    if meta.len() > MAX_INDEX_BLOB_BYTES as u64 {
        return Err(IndexError::InvalidInput(format!(
            "import file exceeds {MAX_INDEX_BLOB_BYTES} bytes"
        )));
    }
    Ok(())
}

/// Reads a user-selected external conversation file safely with `O_NOFOLLOW` and magic-header checks.
pub fn read_safe_external_conversation_file(path: &Path) -> Result<Vec<u8>, IndexError> {
    validate_external_import_path(path)?;
    let file = {
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            fs::OpenOptions::new()
                .read(true)
                .custom_flags(UNIX_O_NOFOLLOW)
                .open(path)
                .map_err(|e| IndexError::InvalidInput(format!("cannot open import file: {e}")))?
        }
        #[cfg(not(unix))]
        {
            fs::File::open(path)
                .map_err(|e| IndexError::InvalidInput(format!("cannot open import file: {e}")))?
        }
    };
    let open_meta = file
        .metadata()
        .map_err(|e| IndexError::InvalidInput(format!("cannot stat import file: {e}")))?;
    if !open_meta.file_type().is_file() {
        return Err(IndexError::InvalidInput(
            "opened import target is not a regular file".to_owned(),
        ));
    }
    if open_meta.len() > MAX_INDEX_BLOB_BYTES as u64 {
        return Err(IndexError::InvalidInput(format!(
            "import file exceeds {MAX_INDEX_BLOB_BYTES} bytes"
        )));
    }
    let mut bytes = Vec::new();
    file.take((MAX_INDEX_BLOB_BYTES as u64).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| IndexError::InvalidInput(format!("cannot read import file: {e}")))?;
    if bytes.len() > MAX_INDEX_BLOB_BYTES {
        return Err(IndexError::InvalidInput(format!(
            "import file grew beyond {MAX_INDEX_BLOB_BYTES} bytes"
        )));
    }
    if bytes.starts_with(SQLITE_MAGIC_HEADER) {
        return Err(IndexError::InvalidInput(
            "refused foreign SQLite database header".to_owned(),
        ));
    }
    if bytes.contains(&0) {
        return Err(IndexError::InvalidInput(
            "refused binary import file containing NUL bytes".to_owned(),
        ));
    }
    std::str::from_utf8(&bytes)
        .map_err(|_| IndexError::InvalidInput("import file must be valid UTF-8".to_owned()))?;
    Ok(bytes)
}

/// Scrubs secret tokens from `raw` and guarantees the returned text scans `ScrubStatus::Clean`.
pub fn scrub_vault_text(raw: &str) -> (String, u32) {
    let matcher = LinearSecretMatcher::new();
    let (mut clean, mut count) = matcher.redact(raw);
    if matches!(
        matcher.scan(clean.as_bytes()),
        ScrubStatus::SecretFound { .. }
    ) {
        clean = "[REDACTED]".to_owned();
        count = count.saturating_add(1);
    }
    (clean, count)
}

/// Truncates a string to at most `max_bytes` on a UTF-8 char boundary.
pub fn truncate_vault_snippet(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

fn extract_content_text(val: &Value) -> Option<String> {
    if let Some(s) = val.as_str() {
        return (!s.trim().is_empty()).then(|| s.to_owned());
    }
    if let Some(arr) = val.as_array() {
        let mut parts = Vec::new();
        for item in arr {
            if let Some(s) = item.as_str() {
                parts.push(s.to_owned());
            } else if let Some(text) = item.get("text").and_then(Value::as_str) {
                parts.push(text.to_owned());
            }
        }
        let joined = parts.join("\n");
        return (!joined.trim().is_empty()).then_some(joined);
    }
    if let Some(parts) = val.get("parts").and_then(Value::as_array) {
        let mut out = Vec::new();
        for p in parts {
            if let Some(s) = p.as_str() {
                out.push(s.to_owned());
            }
        }
        let joined = out.join("\n");
        return (!joined.trim().is_empty()).then_some(joined);
    }
    None
}

fn extract_turn_from_object(obj: &Value) -> Option<String> {
    let role = obj
        .get("role")
        .and_then(Value::as_str)
        .or_else(|| {
            obj.get("message")
                .and_then(|m| m.get("role"))
                .and_then(Value::as_str)
        })
        .or_else(|| {
            obj.get("author")
                .and_then(|a| a.get("role"))
                .and_then(Value::as_str)
        });
    let content = obj
        .get("content")
        .and_then(extract_content_text)
        .or_else(|| {
            obj.get("message")
                .and_then(|m| m.get("content"))
                .and_then(extract_content_text)
        })
        .or_else(|| obj.get("text").and_then(Value::as_str).map(str::to_owned));
    let body = content?;
    if body.trim().is_empty() {
        return None;
    }
    match role {
        Some(r) if !r.trim().is_empty() => Some(format!("[{r}] {body}")),
        _ => Some(body),
    }
}

fn extract_raw_turns(text: &str) -> Vec<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    // 1. Try single JSON document (array, messages/chat_messages object, or ChatGPT mapping).
    if (trimmed.starts_with('{') || trimmed.starts_with('['))
        && let Ok(val) = serde_json::from_str::<Value>(trimmed)
    {
        let mut turns = Vec::new();
        if let Some(arr) = val.as_array() {
            for item in arr.iter().take(MAX_VAULT_TURNS_PER_FILE) {
                if let Some(t) = extract_turn_from_object(item) {
                    turns.push(t);
                }
            }
            if !turns.is_empty() {
                return turns;
            }
        }
        for key in ["messages", "chat_messages"] {
            if let Some(arr) = val.get(key).and_then(Value::as_array) {
                for item in arr.iter().take(MAX_VAULT_TURNS_PER_FILE) {
                    if let Some(t) = extract_turn_from_object(item) {
                        turns.push(t);
                    }
                }
                if !turns.is_empty() {
                    return turns;
                }
            }
        }
        if let Some(mapping) = val.get("mapping").and_then(Value::as_object) {
            let mut keys: Vec<&String> = mapping.keys().collect();
            keys.sort();
            for key in keys.into_iter().take(MAX_VAULT_TURNS_PER_FILE) {
                if let Some(node) = mapping.get(key)
                    && let Some(msg) = node.get("message")
                    && let Some(t) = extract_turn_from_object(msg)
                {
                    turns.push(t);
                }
            }
            if !turns.is_empty() {
                return turns;
            }
        }
        if let Some(single) = extract_turn_from_object(&val) {
            return vec![single];
        }
    }

    // 2. Try JSONL / NDJSON line-by-line (Claude Code, Codex, OpenCode transcripts).
    let mut jsonl_turns = Vec::new();
    let mut saw_json_line = false;
    for line in text.lines() {
        let lt = line.trim();
        if lt.starts_with('{')
            && let Ok(val) = serde_json::from_str::<Value>(lt)
        {
            saw_json_line = true;
            if jsonl_turns.len() < MAX_VAULT_TURNS_PER_FILE
                && let Some(t) = extract_turn_from_object(&val)
            {
                jsonl_turns.push(t);
            }
        }
    }
    if saw_json_line && !jsonl_turns.is_empty() {
        return jsonl_turns;
    }

    // 3. Fallback: Markdown headings / blank-line-separated paragraphs.
    let mut sections = Vec::new();
    let mut current = String::new();
    for line in text.lines() {
        let is_heading = line.starts_with("# ") || line.starts_with("## ");
        if (is_heading || line.trim().is_empty()) && !current.trim().is_empty() {
            sections.push(current.trim().to_owned());
            current.clear();
            if sections.len() >= MAX_VAULT_TURNS_PER_FILE {
                break;
            }
            if !is_heading {
                continue;
            }
        }
        if !line.trim().is_empty() {
            if !current.is_empty() {
                current.push('\n');
            }
            current.push_str(line);
        }
    }
    if sections.len() < MAX_VAULT_TURNS_PER_FILE && !current.trim().is_empty() {
        sections.push(current.trim().to_owned());
    }
    sections
}

/// Parses an external conversation export (JSON, JSONL, or Markdown) and scrubs every turn.
///
/// Returns `(records, total_secret_redactions)`.
pub fn parse_external_conversation_bytes(
    source_tool: &str,
    session_key: &str,
    bytes: &[u8],
    imported_ns: i64,
) -> Result<(Vec<TranscriptImportRecord>, u32), IndexError> {
    if bytes.len() > MAX_INDEX_BLOB_BYTES {
        return Err(IndexError::InvalidInput(format!(
            "conversation payload exceeds {MAX_INDEX_BLOB_BYTES} bytes"
        )));
    }
    if bytes.starts_with(SQLITE_MAGIC_HEADER) {
        return Err(IndexError::InvalidInput(
            "refused foreign SQLite database header".to_owned(),
        ));
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| IndexError::InvalidInput("conversation must be valid UTF-8".to_owned()))?;
    let (clean_tool, mut redactions) = scrub_vault_text(source_tool.trim());
    let (clean_session, sess_red) = scrub_vault_text(session_key.trim());
    redactions = redactions.saturating_add(sess_red);
    if clean_tool.is_empty() || clean_session.is_empty() {
        return Err(IndexError::InvalidInput(
            "source_tool and session_key must not be empty".to_owned(),
        ));
    }

    let raw_turns = extract_raw_turns(text);
    let mut records = Vec::with_capacity(raw_turns.len());
    for (idx, body) in raw_turns
        .into_iter()
        .take(MAX_VAULT_TURNS_PER_FILE)
        .enumerate()
    {
        let (clean_body, body_red) = scrub_vault_text(&body);
        redactions = redactions.saturating_add(body_red);
        let turn_index = u32::try_from(idx).unwrap_or(u32::MAX);
        records.push(TranscriptImportRecord {
            source_tool: clean_tool.clone(),
            session_key: clean_session.clone(),
            turn_index,
            body: clean_body,
            imported_ns,
        });
    }
    Ok((records, redactions))
}
