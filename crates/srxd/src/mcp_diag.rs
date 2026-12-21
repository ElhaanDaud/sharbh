//! Bounded live MCP stdio server discovery, pinning verification, and diagnostics for `srxd`.

use crate::{DaemonError, DaemonRuntime, check_regular_non_symlink};
use serde::Deserialize;
use srx_mcp::{MCP_PROTOCOL_VERSION, McpServerSpec, StdioMcpClient, scrub_mcp_text};
use srx_proto::{
    ContentDigest, McpProbeReq, McpProbeResp, McpServerStatusDto, McpStatusResp, McpToolStubDto,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::OpenOptions;
use std::io::Read;
use std::path::{Component, Path};
use std::time::Instant;

const MCP_CONFIG_FILENAME: &str = "mcp-servers.json";
const MAX_MCP_CONFIG_BYTES: usize = 64 * 1024;
const MAX_MCP_SERVERS: usize = 16;
const MAX_MCP_TOOL_STUBS: usize = 128;
const MAX_MCP_NAME_BYTES: usize = 96;
const MAX_MCP_DESC_BYTES: usize = 240;
const MAX_MCP_ERROR_BYTES: usize = 240;
const MAX_MCP_STDERR_TAIL_BYTES: usize = 512;
const MAX_MCP_ARGS: usize = 64;
const MAX_MCP_ARG_BYTES: usize = 4_096;
const MAX_MCP_ENV_KEYS: usize = 64;
const MAX_MCP_ENV_KEY_BYTES: usize = 128;
const MAX_MCP_PATH_BYTES: usize = 4_096;

const FORBIDDEN_MCP_ENV_KEYS: &[&str] = &[
    "LD_PRELOAD",
    "LD_LIBRARY_PATH",
    "DYLD_INSERT_LIBRARIES",
    "DYLD_LIBRARY_PATH",
    "DYLD_FRAMEWORK_PATH",
    "BASH_ENV",
    "ENV",
    "IFS",
    "PYTHONPATH",
    "NODE_OPTIONS",
    "RUSTC_WRAPPER",
];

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

/// Owner-only JSON entry read from `<state_dir>/mcp-servers.json`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct McpServerConfigEntry {
    server_id: String,
    binary_path: String,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    env_allowlist: Vec<String>,
    #[serde(default)]
    expected_sha256_hex: Option<String>,
}

/// Cached diagnostic snapshot for one MCP stdio server.
#[derive(Clone, Debug)]
struct CachedServerDiag {
    lifecycle: String,
    tool_count: u32,
    last_probe_ok: Option<bool>,
    last_elapsed_ms: Option<u64>,
    last_error: Option<String>,
    stderr_tail: Option<String>,
    tools: Vec<McpToolStubDto>,
}

/// In-memory diagnostic state held by `DaemonRuntime` (zero background threads).
#[derive(Debug, Default)]
pub(crate) struct McpRuntimeState {
    servers: BTreeMap<String, CachedServerDiag>,
    last_diagnostic: Option<String>,
}

fn truncate_utf8_prefix(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

fn truncate_utf8_tail(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_owned();
    }
    let mut start = text.len().saturating_sub(max_bytes);
    while start < text.len() && !text.is_char_boundary(start) {
        start += 1;
    }
    text[start..].to_owned()
}

fn strip_terminal_controls(text: &str, preserve_newlines: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    for nc in chars.by_ref() {
                        if ('@'..='~').contains(&nc) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    let _ = chars.next();
                    let mut prev_esc = false;
                    for nc in chars.by_ref() {
                        if nc == '\x07' || (prev_esc && nc == '\\') {
                            break;
                        }
                        prev_esc = nc == '\x1b';
                    }
                }
                _ => {}
            }
            continue;
        }
        if matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}') {
            continue;
        }
        if matches!(c, '\r' | '\n' | '\t') {
            if preserve_newlines {
                if c != '\r' {
                    out.push(c);
                }
            } else {
                out.push(' ');
            }
            continue;
        }
        if c.is_control() {
            continue;
        }
        out.push(c);
    }
    out
}

fn scrub_bounded_prefix(text: &str, max_bytes: usize) -> String {
    let sanitized = strip_terminal_controls(text.trim(), false);
    let (clean, _) = scrub_mcp_text(&sanitized);
    truncate_utf8_prefix(&clean, max_bytes)
}

fn scrub_bounded_tail(text: &str, max_bytes: usize) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let sanitized = strip_terminal_controls(trimmed, true);
    let (clean, _) = scrub_mcp_text(&sanitized);
    let tail = truncate_utf8_tail(&clean, max_bytes);
    if tail.is_empty() { None } else { Some(tail) }
}

fn parse_sha256_hex(hex: &str) -> Option<ContentDigest> {
    let trimmed = hex.trim();
    if trimmed.len() != 64 || !trimmed.is_ascii() {
        return None;
    }
    let mut out = [0u8; 32];
    let bytes = trimmed.as_bytes();
    for (idx, slot) in out.iter_mut().enumerate() {
        let hi = hex_nibble(bytes[idx * 2])?;
        let lo = hex_nibble(bytes[idx * 2 + 1])?;
        *slot = (hi << 4) | lo;
    }
    if out == [0u8; 32] {
        return None;
    }
    Some(ContentDigest(out))
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn is_valid_server_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

fn load_mcp_entries(state_dir: &std::path::Path) -> Result<Vec<McpServerConfigEntry>, DaemonError> {
    let path = state_dir.join(MCP_CONFIG_FILENAME);
    if !check_regular_non_symlink(&path, MCP_CONFIG_FILENAME)? {
        return Ok(Vec::new());
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW);
    }
    let mut file = opts
        .open(&path)
        .map_err(|e| DaemonError::Io(format!("open {MCP_CONFIG_FILENAME}: {e}")))?;
    let meta = file
        .metadata()
        .map_err(|e| DaemonError::Io(format!("stat {MCP_CONFIG_FILENAME}: {e}")))?;
    if !meta.file_type().is_file() {
        return Err(DaemonError::BadRequest(format!(
            "{MCP_CONFIG_FILENAME} must be a regular file"
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if (meta.permissions().mode() & 0o022) != 0 {
            return Err(DaemonError::BadRequest(format!(
                "{MCP_CONFIG_FILENAME} must not be group- or world-writable"
            )));
        }
    }
    let mut buf = Vec::new();
    let limit = u64::try_from(MAX_MCP_CONFIG_BYTES + 1).unwrap_or(u64::MAX);
    file.by_ref()
        .take(limit)
        .read_to_end(&mut buf)
        .map_err(|e| DaemonError::Io(format!("read {MCP_CONFIG_FILENAME}: {e}")))?;
    if buf.len() > MAX_MCP_CONFIG_BYTES {
        return Err(DaemonError::BadRequest(format!(
            "{MCP_CONFIG_FILENAME} exceeds {MAX_MCP_CONFIG_BYTES} byte cap"
        )));
    }
    let entries: Vec<McpServerConfigEntry> = serde_json::from_slice(&buf)
        .map_err(|e| DaemonError::BadRequest(format!("invalid {MCP_CONFIG_FILENAME}: {e}")))?;
    if entries.len() > MAX_MCP_SERVERS {
        return Err(DaemonError::BadRequest(format!(
            "{MCP_CONFIG_FILENAME} exceeds {MAX_MCP_SERVERS} server cap"
        )));
    }
    let mut seen = BTreeSet::new();
    for entry in &entries {
        if !is_valid_server_id(&entry.server_id) {
            return Err(DaemonError::BadRequest(format!(
                "invalid MCP server_id in {MCP_CONFIG_FILENAME}"
            )));
        }
        if !seen.insert(entry.server_id.clone()) {
            return Err(DaemonError::BadRequest(format!(
                "duplicate MCP server_id '{}' in {MCP_CONFIG_FILENAME}",
                entry.server_id
            )));
        }
        if entry.binary_path.trim().is_empty()
            || entry.binary_path.len() > MAX_MCP_PATH_BYTES
            || entry.binary_path.chars().any(char::is_control)
            || Path::new(&entry.binary_path)
                .components()
                .any(|c| matches!(c, Component::ParentDir))
        {
            return Err(DaemonError::BadRequest(format!(
                "invalid MCP binary_path for '{}'",
                entry.server_id
            )));
        }
        if entry.args.len() > MAX_MCP_ARGS
            || entry
                .args
                .iter()
                .any(|a| a.len() > MAX_MCP_ARG_BYTES || a.chars().any(char::is_control))
        {
            return Err(DaemonError::BadRequest(format!(
                "invalid MCP args for '{}'",
                entry.server_id
            )));
        }
        if entry.env_allowlist.len() > MAX_MCP_ENV_KEYS {
            return Err(DaemonError::BadRequest(format!(
                "too many env_allowlist keys for '{}'",
                entry.server_id
            )));
        }
        for key in &entry.env_allowlist {
            if key.is_empty()
                || key.len() > MAX_MCP_ENV_KEY_BYTES
                || key.contains('=')
                || key.chars().any(|c| c.is_whitespace() || c.is_control())
                || FORBIDDEN_MCP_ENV_KEYS
                    .iter()
                    .any(|banned| banned.eq_ignore_ascii_case(key))
            {
                return Err(DaemonError::BadRequest(format!(
                    "forbidden or invalid MCP env_allowlist key for '{}'",
                    entry.server_id
                )));
            }
        }
    }
    Ok(entries)
}

fn entry_binary_present(entry: &McpServerConfigEntry) -> bool {
    let path = std::path::Path::new(&entry.binary_path);
    std::fs::symlink_metadata(path)
        .map(|meta| !meta.file_type().is_symlink() && meta.file_type().is_file())
        .unwrap_or(false)
}

fn entry_to_spec(entry: &McpServerConfigEntry) -> Result<McpServerSpec, String> {
    let expected_sha256 = match &entry.expected_sha256_hex {
        Some(raw) => {
            let Some(digest) = parse_sha256_hex(raw) else {
                return Err("expected_sha256_hex must be 64 hex characters".to_owned());
            };
            Some(digest)
        }
        None => None,
    };
    Ok(McpServerSpec {
        server_id: entry.server_id.clone(),
        binary_path: entry.binary_path.clone(),
        expected_sha256,
        args: entry.args.clone(),
        env_allowlist: entry.env_allowlist.clone(),
    })
}

fn extract_tool_stubs(server_id: &str, list_result: &serde_json::Value) -> Vec<McpToolStubDto> {
    let Some(items) = list_result.get("tools").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in items.iter().take(MAX_MCP_TOOL_STUBS) {
        let Some(name_raw) = item.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let name = scrub_bounded_prefix(name_raw, MAX_MCP_NAME_BYTES);
        if name.is_empty() {
            continue;
        }
        let desc_raw = item
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let description = scrub_bounded_prefix(desc_raw, MAX_MCP_DESC_BYTES);
        out.push(McpToolStubDto {
            server_id: server_id.to_owned(),
            name,
            description,
        });
    }
    out
}

fn build_server_dto(
    entry: &McpServerConfigEntry,
    cached: Option<&CachedServerDiag>,
) -> McpServerStatusDto {
    let pinned = entry
        .expected_sha256_hex
        .as_deref()
        .and_then(parse_sha256_hex)
        .is_some();
    let binary_present = entry_binary_present(entry);
    if let Some(diag) = cached {
        return McpServerStatusDto {
            server_id: entry.server_id.clone(),
            pinned,
            binary_present,
            lifecycle: diag.lifecycle.clone(),
            tool_count: diag.tool_count,
            last_probe_ok: diag.last_probe_ok,
            last_elapsed_ms: diag.last_elapsed_ms,
            last_error: diag.last_error.clone(),
            stderr_tail: diag.stderr_tail.clone(),
        };
    }
    let lifecycle = if !pinned {
        "unpinned"
    } else if !binary_present {
        "missing"
    } else {
        "ready"
    };
    McpServerStatusDto {
        server_id: entry.server_id.clone(),
        pinned,
        binary_present,
        lifecycle: lifecycle.to_owned(),
        tool_count: 0,
        last_probe_ok: None,
        last_elapsed_ms: None,
        last_error: None,
        stderr_tail: None,
    }
}

fn collect_bounded_tools(
    entries: &[McpServerConfigEntry],
    cache: &BTreeMap<String, CachedServerDiag>,
) -> Vec<McpToolStubDto> {
    let mut tools = Vec::new();
    for entry in entries {
        if let Some(diag) = cache.get(&entry.server_id) {
            for stub in &diag.tools {
                if tools.len() >= MAX_MCP_TOOL_STUBS {
                    return tools;
                }
                tools.push(stub.clone());
            }
        }
    }
    tools
}

fn probe_single_entry(
    entry: &McpServerConfigEntry,
    host_env: &BTreeMap<String, String>,
) -> CachedServerDiag {
    let started = Instant::now();
    let spec = match entry_to_spec(entry) {
        Ok(s) => s,
        Err(msg) => {
            return CachedServerDiag {
                lifecycle: "error".to_owned(),
                tool_count: 0,
                last_probe_ok: Some(false),
                last_elapsed_ms: Some(u64::try_from(started.elapsed().as_millis()).unwrap_or(0)),
                last_error: Some(scrub_bounded_prefix(&msg, MAX_MCP_ERROR_BYTES)),
                stderr_tail: None,
                tools: Vec::new(),
            };
        }
    };
    if spec.expected_sha256.is_none() {
        return CachedServerDiag {
            lifecycle: "unpinned".to_owned(),
            tool_count: 0,
            last_probe_ok: Some(false),
            last_elapsed_ms: Some(u64::try_from(started.elapsed().as_millis()).unwrap_or(0)),
            last_error: Some("expected_sha256_hex required for live stdio spawn".to_owned()),
            stderr_tail: None,
            tools: Vec::new(),
        };
    }
    let mut client = match StdioMcpClient::spawn(&spec, host_env) {
        Ok(c) => c,
        Err(err) => {
            return CachedServerDiag {
                lifecycle: if entry_binary_present(entry) {
                    "error"
                } else {
                    "missing"
                }
                .to_owned(),
                tool_count: 0,
                last_probe_ok: Some(false),
                last_elapsed_ms: Some(u64::try_from(started.elapsed().as_millis()).unwrap_or(0)),
                last_error: Some(scrub_bounded_prefix(&err.to_string(), MAX_MCP_ERROR_BYTES)),
                stderr_tail: None,
                tools: Vec::new(),
            };
        }
    };
    let handshake = client
        .initialize("srxd", env!("CARGO_PKG_VERSION"))
        .and_then(|_| client.ping())
        .and_then(|_| client.list_tools());
    let stderr_tail = scrub_bounded_tail(&client.stderr_contents(), MAX_MCP_STDERR_TAIL_BYTES);
    let _ = client.shutdown();
    let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    match handshake {
        Ok(list_result) => {
            let tools = extract_tool_stubs(&entry.server_id, &list_result);
            let tool_count = u32::try_from(tools.len()).unwrap_or(u32::MAX);
            CachedServerDiag {
                lifecycle: "ok".to_owned(),
                tool_count,
                last_probe_ok: Some(true),
                last_elapsed_ms: Some(elapsed_ms),
                last_error: None,
                stderr_tail,
                tools,
            }
        }
        Err(err) => CachedServerDiag {
            lifecycle: "error".to_owned(),
            tool_count: 0,
            last_probe_ok: Some(false),
            last_elapsed_ms: Some(elapsed_ms),
            last_error: Some(scrub_bounded_prefix(&err.to_string(), MAX_MCP_ERROR_BYTES)),
            stderr_tail,
            tools: Vec::new(),
        },
    }
}

impl DaemonRuntime {
    /// Returns read-only MCP stdio server diagnostics and cached scrubbed tool stubs.
    pub fn handle_mcp_status(&self) -> Result<McpStatusResp, DaemonError> {
        let entries = load_mcp_entries(&self.config.state_dir)?;
        let active: BTreeSet<&str> = entries.iter().map(|e| e.server_id.as_str()).collect();
        let mut guard = self
            .mcp_state
            .lock()
            .map_err(|_| DaemonError::Io("mcp state mutex poisoned".to_owned()))?;
        guard.servers.retain(|k, _| active.contains(k.as_str()));
        let servers: Vec<McpServerStatusDto> = entries
            .iter()
            .map(|e| build_server_dto(e, guard.servers.get(&e.server_id)))
            .collect();
        let healthy_count = u32::try_from(
            servers
                .iter()
                .filter(|s| s.last_probe_ok == Some(true))
                .count(),
        )
        .unwrap_or(u32::MAX);
        let tools = collect_bounded_tools(&entries, &guard.servers);
        let total_tools = u32::try_from(tools.len()).unwrap_or(u32::MAX);
        Ok(McpStatusResp {
            protocol_version: MCP_PROTOCOL_VERSION.to_owned(),
            server_count: u32::try_from(servers.len()).unwrap_or(u32::MAX),
            healthy_count,
            total_tools,
            servers,
            tools,
            last_diagnostic: guard.last_diagnostic.clone(),
        })
    }

    /// Runs live pinned stdio MCP handshakes (`initialize`, `ping`, `tools/list`) and records audit.
    pub fn handle_mcp_probe(&self, req: McpProbeReq) -> Result<McpProbeResp, DaemonError> {
        let started = Instant::now();
        let entries = load_mcp_entries(&self.config.state_dir)?;
        let targets: Vec<&McpServerConfigEntry> = match req.server_id.as_deref() {
            Some(filter) => {
                if !is_valid_server_id(filter) {
                    return Err(DaemonError::BadRequest("invalid MCP server_id".to_owned()));
                }
                let matched: Vec<_> = entries.iter().filter(|e| e.server_id == filter).collect();
                if matched.is_empty() {
                    return Err(DaemonError::BadRequest(format!(
                        "unknown MCP server '{filter}'"
                    )));
                }
                matched
            }
            None => entries.iter().collect(),
        };
        let host_env: BTreeMap<String, String> = std::env::vars().collect();
        let mut results = Vec::with_capacity(targets.len());
        for entry in &targets {
            let diag = probe_single_entry(entry, &host_env);
            results.push((entry.server_id.clone(), diag));
        }
        let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let (servers, tools, healthy_count, ok, summary) = {
            let mut guard = self
                .mcp_state
                .lock()
                .map_err(|_| DaemonError::Io("mcp state mutex poisoned".to_owned()))?;
            let active: BTreeSet<&str> = entries.iter().map(|e| e.server_id.as_str()).collect();
            guard.servers.retain(|k, _| active.contains(k.as_str()));
            for (server_id, diag) in results {
                guard.servers.insert(server_id, diag);
            }
            let servers: Vec<McpServerStatusDto> = entries
                .iter()
                .map(|e| build_server_dto(e, guard.servers.get(&e.server_id)))
                .collect();
            let probed_ok = targets
                .iter()
                .filter(|e| {
                    guard
                        .servers
                        .get(&e.server_id)
                        .is_some_and(|d| d.last_probe_ok == Some(true))
                })
                .count();
            let healthy_count = u32::try_from(
                servers
                    .iter()
                    .filter(|s| s.last_probe_ok == Some(true))
                    .count(),
            )
            .unwrap_or(u32::MAX);
            let tools = collect_bounded_tools(&entries, &guard.servers);
            let ok = if targets.is_empty() {
                true
            } else {
                probed_ok == targets.len()
            };
            let summary = if targets.is_empty() {
                "no MCP stdio servers configured".to_owned()
            } else {
                format!(
                    "probed {}/{} healthy ({} tools, {} ms)",
                    probed_ok,
                    targets.len(),
                    tools.len(),
                    elapsed_ms
                )
            };
            guard.last_diagnostic = Some(summary.clone());
            (servers, tools, healthy_count, ok, summary)
        };
        let total_tools = u32::try_from(tools.len()).unwrap_or(u32::MAX);
        let probed_count = u32::try_from(targets.len()).unwrap_or(u32::MAX);
        self.append_worker_audit(
            "srx-mcp",
            serde_json::json!({
                "event": "mcp_probe",
                "ok": ok,
                "probed_count": probed_count,
                "healthy_count": healthy_count,
                "total_tools": total_tools,
                "elapsed_ms": elapsed_ms,
            }),
        )?;
        Ok(McpProbeResp {
            ok,
            protocol_version: MCP_PROTOCOL_VERSION.to_owned(),
            probed_count,
            healthy_count,
            total_tools,
            elapsed_ms,
            summary,
            servers,
            tools,
        })
    }
}
