//! Bounded pure-Rust NDJSON stdio transport and pinned subprocess client for MCP `2025-03-26`.

use crate::manager::{MAX_STDERR_RING_BYTES, StderrRingBuffer};
use crate::policy::{
    McpError, McpServerSpec, is_blocked_mcp_env_key, scrub_mcp_text, validate_launcher,
};
use crate::wire::{
    JsonRpcControlRequest, JsonRpcRequest, JsonRpcResponse, MAX_JSON_NESTING_DEPTH,
    MAX_JSONRPC_FRAME_BYTES, McpControlMethod, McpMethod, decode_response_frame,
    encode_control_request_frame, encode_request_frame,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

/// Supported MCP wire protocol revision.
pub const MCP_PROTOCOL_VERSION: &str = "2025-03-26";

const MIN_FRAME_LIMIT_BYTES: usize = 64;
const HASH_CHUNK_BYTES: usize = 8 * 1024;
const STDERR_CHUNK_BYTES: usize = 4 * 1024;
const MAX_STDIO_BINARY_BYTES: u64 = 256 * 1024 * 1024;

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
pub(crate) const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
pub(crate) const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
pub(crate) const UNIX_O_NOFOLLOW: i32 = 0o400000;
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
pub(crate) const UNIX_O_NOFOLLOW: i32 = 0;

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
pub(crate) const UNIX_O_NONBLOCK: i32 = 0x0004;
#[cfg(target_os = "linux")]
pub(crate) const UNIX_O_NONBLOCK: i32 = 0o4000;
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
pub(crate) const UNIX_O_NONBLOCK: i32 = 0;

pub(crate) fn ct_eq_32(a: &[u8], b: &[u8; 32]) -> bool {
    if a.len() != 32 {
        return false;
    }
    let mut diff = 0u8;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    std::hint::black_box(diff) == 0
}

fn drain_line_remainder<R: BufRead>(reader: &mut R, max_drain: usize) {
    let mut drained = 0usize;
    while drained < max_drain {
        let buf = loop {
            match reader.fill_buf() {
                Ok(b) => break b,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => return,
            }
        };
        if buf.is_empty() {
            break;
        }
        let newline_pos = buf.iter().position(|&b| b == b'\n');
        let available = match newline_pos {
            Some(idx) => idx + 1,
            None => buf.len(),
        };
        let remaining = max_drain.saturating_sub(drained);
        let take = available.min(remaining);
        let saw_newline = newline_pos.is_some_and(|idx| idx < remaining);
        reader.consume(take);
        drained = drained.saturating_add(take);
        if saw_newline {
            break;
        }
    }
}

/// Reads one newline-delimited JSON frame without allocating past `max_bytes + 1`.
pub fn read_bounded_ndjson_line<R: BufRead>(
    reader: &mut R,
    max_bytes: usize,
) -> Result<Option<Vec<u8>>, McpError> {
    if max_bytes == 0 {
        return Err(McpError::FrameInvalid {
            reason: "NDJSON frame byte cap must be >= 1".to_owned(),
        });
    }
    let limit = max_bytes.min(MAX_JSONRPC_FRAME_BYTES);
    let mut out = Vec::new();
    loop {
        let buf = loop {
            match reader.fill_buf() {
                Ok(b) => break b,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => {
                    return Err(McpError::TransportFailed {
                        detail: format!("failed reading NDJSON frame: {e}"),
                    });
                }
            }
        };
        if buf.is_empty() {
            if out.is_empty() {
                return Ok(None);
            }
            return Ok(Some(out));
        }
        let newline_pos = buf.iter().position(|&b| b == b'\n');
        let take = match newline_pos {
            Some(idx) => idx + 1,
            None => buf.len(),
        };
        let chunk = &buf[..take];
        if chunk.contains(&0) {
            reader.consume(take);
            if newline_pos.is_none() {
                drain_line_remainder(reader, MAX_JSONRPC_FRAME_BYTES);
            }
            return Err(McpError::FrameInvalid {
                reason: "NDJSON frame contains embedded NUL byte".to_owned(),
            });
        }
        if out.len().saturating_add(take) > limit {
            reader.consume(take);
            if newline_pos.is_none() {
                drain_line_remainder(reader, MAX_JSONRPC_FRAME_BYTES);
            }
            return Err(McpError::FrameInvalid {
                reason: format!("NDJSON frame exceeds {limit} byte cap"),
            });
        }
        out.extend_from_slice(chunk);
        reader.consume(take);
        if newline_pos.is_some() {
            return Ok(Some(out));
        }
    }
}

/// Blocks outbound JSON payloads that carry secret tokens in keys or values.
pub fn check_outbound_json_secrets(value: &Value) -> Result<(), McpError> {
    let mut stack: Vec<(&Value, usize)> = vec![(value, 0)];
    while let Some((node, depth)) = stack.pop() {
        if depth > MAX_JSON_NESTING_DEPTH {
            return Err(McpError::FrameInvalid {
                reason: format!("JSON depth exceeds {MAX_JSON_NESTING_DEPTH}"),
            });
        }
        match node {
            Value::String(s) => {
                let (_, count) = scrub_mcp_text(s);
                if count > 0 {
                    return Err(McpError::SecretEgressBlocked {
                        reason: "outbound MCP payload contains secret material".to_owned(),
                    });
                }
            }
            Value::Array(items) => {
                for item in items {
                    stack.push((item, depth + 1));
                }
            }
            Value::Object(map) => {
                for (key, val) in map {
                    let (_, count) = scrub_mcp_text(key);
                    if count > 0 {
                        return Err(McpError::SecretEgressBlocked {
                            reason: "outbound MCP payload key contains secret material".to_owned(),
                        });
                    }
                    stack.push((val, depth + 1));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// Redacts secret patterns inside every object key and string value of `value` in place.
pub fn scrub_inbound_json_value(value: &mut Value) -> u32 {
    let mut total = 0u32;
    let mut stack: Vec<(&mut Value, usize)> = vec![(value, 0)];
    while let Some((node, depth)) = stack.pop() {
        if depth > MAX_JSON_NESTING_DEPTH {
            *node = Value::String(crate::policy::REDACTED_ENCODED_SECRET.to_owned());
            total = total.saturating_add(1);
            continue;
        }
        match node {
            Value::String(s) => {
                let (clean, count) = scrub_mcp_text(s);
                if count > 0 {
                    *s = clean;
                    total = total.saturating_add(count);
                }
            }
            Value::Array(items) => {
                for item in items {
                    stack.push((item, depth + 1));
                }
            }
            Value::Object(map) => {
                let needs_key_rebuild = map.keys().any(|k| scrub_mcp_text(k).1 > 0);
                if needs_key_rebuild {
                    let old = std::mem::take(map);
                    for (k, v) in old {
                        let (clean_key, count) = scrub_mcp_text(&k);
                        total = total.saturating_add(count);
                        map.insert(clean_key, v);
                    }
                }
                for val in map.values_mut() {
                    stack.push((val, depth + 1));
                }
            }
            _ => {}
        }
    }
    total
}

/// Validates launcher hygiene, rejects symlinks/non-regular files, and verifies pinned SHA-256.
pub fn verify_pinned_stdio_binary(spec: &McpServerSpec) -> Result<PathBuf, McpError> {
    validate_launcher(spec)?;
    let Some(expected) = spec.expected_sha256 else {
        return Err(McpError::BinaryNotPinned {
            server_id: spec.server_id.clone(),
            reason: "expected_sha256 digest is required for live stdio spawn".to_owned(),
        });
    };
    if expected.0 == [0u8; 32] {
        return Err(McpError::BinaryNotPinned {
            server_id: spec.server_id.clone(),
            reason: "expected_sha256 digest must not be all-zero".to_owned(),
        });
    }
    let path = PathBuf::from(&spec.binary_path);
    let meta = fs::symlink_metadata(&path).map_err(|e| McpError::UnpinnedLauncher {
        reason: format!("cannot stat binary '{}': {e}", spec.binary_path),
    })?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(McpError::UnpinnedLauncher {
            reason: format!(
                "binary '{}' must be a regular non-symlink file",
                spec.binary_path
            ),
        });
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode();
        if mode & 0o002 != 0 {
            return Err(McpError::UnpinnedLauncher {
                reason: format!("binary '{}' must not be world-writable", spec.binary_path),
            });
        }
        if mode & 0o111 == 0 {
            return Err(McpError::UnpinnedLauncher {
                reason: format!("binary '{}' must be executable", spec.binary_path),
            });
        }
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
    }
    let mut file = opts.open(&path).map_err(|e| McpError::UnpinnedLauncher {
        reason: format!("cannot open binary '{}': {e}", spec.binary_path),
    })?;
    let file_meta = file.metadata().map_err(|e| McpError::UnpinnedLauncher {
        reason: format!("cannot inspect opened binary '{}': {e}", spec.binary_path),
    })?;
    if !file_meta.file_type().is_file() {
        return Err(McpError::UnpinnedLauncher {
            reason: format!("opened binary '{}' is not a regular file", spec.binary_path),
        });
    }
    if file_meta.len() > MAX_STDIO_BINARY_BYTES {
        return Err(McpError::UnpinnedLauncher {
            reason: format!(
                "binary '{}' exceeds {MAX_STDIO_BINARY_BYTES} byte limit",
                spec.binary_path
            ),
        });
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (file_meta.dev(), file_meta.ino()) != (meta.dev(), meta.ino()) {
            return Err(McpError::UnpinnedLauncher {
                reason: format!(
                    "binary '{}' changed between stat and open",
                    spec.binary_path
                ),
            });
        }
    }
    let mut hasher = Sha256::new();
    let mut buf = [0u8; HASH_CHUNK_BYTES];
    let mut total: u64 = 0;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| McpError::UnpinnedLauncher {
                reason: format!("cannot read binary '{}': {e}", spec.binary_path),
            })?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if total > MAX_STDIO_BINARY_BYTES {
            return Err(McpError::UnpinnedLauncher {
                reason: format!(
                    "binary '{}' exceeds {MAX_STDIO_BINARY_BYTES} byte limit",
                    spec.binary_path
                ),
            });
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    if !ct_eq_32(digest.as_slice(), &expected.0) {
        return Err(McpError::BinaryDigestMismatch {
            server_id: spec.server_id.clone(),
        });
    }
    Ok(path)
}

fn scrub_response(resp: &mut JsonRpcResponse) {
    if let Some(ref mut result) = resp.result {
        let _ = scrub_inbound_json_value(result);
    }
    if let Some(ref mut err) = resp.error {
        let (clean, _) = scrub_mcp_text(&err.message);
        err.message = clean;
        if let Some(ref mut data) = err.data {
            let _ = scrub_inbound_json_value(data);
        }
    }
}

/// Bounded synchronous NDJSON JSON-RPC 2.0 transport over any `BufRead` + `Write` pair.
pub struct StdioMcpTransport<R: BufRead, W: Write> {
    reader: R,
    writer: W,
    next_id: u64,
    max_frame_bytes: usize,
}

impl<R: BufRead, W: Write> StdioMcpTransport<R, W> {
    /// Creates a new transport with `next_id = 1` and the `4 MiB` default frame cap.
    pub fn new(reader: R, writer: W) -> Self {
        Self {
            reader,
            writer,
            next_id: 1,
            max_frame_bytes: MAX_JSONRPC_FRAME_BYTES,
        }
    }

    /// Overrides the per-frame NDJSON byte cap (clamped to `64..=MAX_JSONRPC_FRAME_BYTES`).
    pub fn with_max_frame_bytes(mut self, max_bytes: usize) -> Self {
        self.max_frame_bytes = max_bytes.clamp(MIN_FRAME_LIMIT_BYTES, MAX_JSONRPC_FRAME_BYTES);
        self
    }

    fn alloc_id(&mut self) -> Result<u64, McpError> {
        let id = self.next_id;
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or_else(|| McpError::FrameInvalid {
                reason: "JSON-RPC request id counter exhausted".to_owned(),
            })?;
        Ok(id)
    }

    fn write_and_read_response(
        &mut self,
        id: u64,
        frame: &[u8],
    ) -> Result<JsonRpcResponse, McpError> {
        self.writer
            .write_all(frame)
            .and_then(|()| self.writer.flush())
            .map_err(|e| McpError::TransportFailed {
                detail: format!("failed writing MCP request frame: {e}"),
            })?;
        let line =
            read_bounded_ndjson_line(&mut self.reader, self.max_frame_bytes)?.ok_or_else(|| {
                McpError::TransportFailed {
                    detail: "MCP server closed stdout before sending response".to_owned(),
                }
            })?;
        let mut resp = decode_response_frame(&line)?;
        if resp.id != id {
            return Err(McpError::FrameInvalid {
                reason: format!("response id {} does not match request id {id}", resp.id),
            });
        }
        scrub_response(&mut resp);
        Ok(resp)
    }

    /// Sends a standard [`McpMethod`] request and returns the scrubbed, id-verified response.
    pub fn send_request(
        &mut self,
        method: McpMethod,
        params: Value,
    ) -> Result<JsonRpcResponse, McpError> {
        check_outbound_json_secrets(&params)?;
        let id = self.alloc_id()?;
        let req = JsonRpcRequest::new(id, method, params);
        let frame = encode_request_frame(&req)?;
        self.write_and_read_response(id, &frame)
    }

    /// Sends a lifecycle or discovery [`McpControlMethod`] request and returns its scrubbed response.
    pub fn send_control(
        &mut self,
        method: McpControlMethod,
        params: Value,
    ) -> Result<JsonRpcResponse, McpError> {
        check_outbound_json_secrets(&params)?;
        let id = self.alloc_id()?;
        let req = JsonRpcControlRequest::request(id, method, params);
        let frame = encode_control_request_frame(&req)?;
        self.write_and_read_response(id, &frame)
    }

    /// Sends a fire-and-forget JSON-RPC 2.0 notification (`id` omitted).
    pub fn send_notification(
        &mut self,
        method: McpControlMethod,
        params: Value,
    ) -> Result<(), McpError> {
        check_outbound_json_secrets(&params)?;
        let req = JsonRpcControlRequest::notification(method, params);
        let frame = encode_control_request_frame(&req)?;
        self.writer
            .write_all(&frame)
            .and_then(|()| self.writer.flush())
            .map_err(|e| McpError::TransportFailed {
                detail: format!("failed writing MCP notification frame: {e}"),
            })
    }

    /// Runs the MCP `2025-03-26` `initialize` + `notifications/initialized` handshake.
    pub fn initialize(
        &mut self,
        client_name: &str,
        client_version: &str,
    ) -> Result<Value, McpError> {
        let params = json!({
            "protocolVersion": MCP_PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": {
                "name": client_name,
                "version": client_version,
            }
        });
        let resp = self.send_control(McpControlMethod::Initialize, params)?;
        if let Some(err) = resp.error {
            return Err(McpError::TransportFailed {
                detail: format!("MCP initialize failed ({}): {}", err.code, err.message),
            });
        }
        self.send_notification(McpControlMethod::NotificationsInitialized, json!({}))?;
        Ok(resp.result.unwrap_or(Value::Null))
    }

    /// Sends `ping` and verifies no JSON-RPC error was returned.
    pub fn ping(&mut self) -> Result<(), McpError> {
        let resp = self.send_control(McpControlMethod::Ping, json!({}))?;
        if let Some(err) = resp.error {
            return Err(McpError::TransportFailed {
                detail: format!("MCP ping failed ({}): {}", err.code, err.message),
            });
        }
        Ok(())
    }

    /// Invokes `tools/list` and returns the scrubbed result payload.
    pub fn list_tools(&mut self) -> Result<Value, McpError> {
        let resp = self.send_request(McpMethod::ToolsList, json!({}))?;
        if let Some(err) = resp.error {
            return Err(McpError::TransportFailed {
                detail: format!("MCP tools/list failed ({}): {}", err.code, err.message),
            });
        }
        Ok(resp.result.unwrap_or(Value::Null))
    }

    /// Invokes `tools/call` for `name` with outbound secret blocking and inbound scrubbing.
    pub fn call_tool(&mut self, name: &str, arguments: Value) -> Result<JsonRpcResponse, McpError> {
        self.send_request(
            McpMethod::ToolsCall,
            json!({
                "name": name,
                "arguments": arguments,
            }),
        )
    }
}

/// Live pinned stdio MCP subprocess client with scrubbed env and bounded stderr ring draining.
pub struct StdioMcpClient {
    server_id: String,
    child: Child,
    transport: Option<StdioMcpTransport<BufReader<ChildStdout>, ChildStdin>>,
    stderr_ring: Arc<Mutex<StderrRingBuffer>>,
    stderr_thread: Option<JoinHandle<()>>,
}

impl StdioMcpClient {
    /// Verifies binary pinning and spawns a clean-environment stdio MCP child process.
    pub fn spawn(
        spec: &McpServerSpec,
        host_env: &BTreeMap<String, String>,
    ) -> Result<Self, McpError> {
        let bin_path = verify_pinned_stdio_binary(spec)?;
        for arg in &spec.args {
            if arg.contains('\0') {
                return Err(McpError::UnpinnedLauncher {
                    reason: "MCP spawn argument contains NUL byte".to_owned(),
                });
            }
        }
        let mut clean_env = BTreeMap::new();
        for key in &spec.env_allowlist {
            if key.is_empty()
                || key.contains('=')
                || key.chars().any(|c| c == '\0' || c.is_control())
            {
                return Err(McpError::UnpinnedLauncher {
                    reason: "environment key is empty or contains invalid characters".to_owned(),
                });
            }
            if is_blocked_mcp_env_key(key) {
                return Err(McpError::UnpinnedLauncher {
                    reason: format!("environment key {key} is blocked for MCP spawns"),
                });
            }
            if let Some(val) = host_env.get(key) {
                if val.contains('\0') {
                    return Err(McpError::UnpinnedLauncher {
                        reason: format!("environment value for {key} contains NUL byte"),
                    });
                }
                let (_, found) = scrub_mcp_text(val);
                if found > 0 {
                    return Err(McpError::SecretEgressBlocked {
                        reason: format!("environment value for {key} contains secret material"),
                    });
                }
                clean_env.insert(key.clone(), val.clone());
            }
        }
        let clean_env = srx_sandbox::scrub_child_env(&clean_env);
        let mut child = Command::new(&bin_path)
            .args(&spec.args)
            .env_clear()
            .envs(&clean_env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| McpError::TransportFailed {
                detail: format!("failed spawning MCP server '{}': {e}", spec.server_id),
            })?;
        let Some(stdin) = child.stdin.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(McpError::TransportFailed {
                detail: "MCP child stdin pipe unavailable".to_owned(),
            });
        };
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(McpError::TransportFailed {
                detail: "MCP child stdout pipe unavailable".to_owned(),
            });
        };
        let stderr_ring = Arc::new(Mutex::new(StderrRingBuffer::new(MAX_STDERR_RING_BYTES)));
        let stderr_thread = child.stderr.take().map(|mut stderr| {
            let ring = Arc::clone(&stderr_ring);
            thread::spawn(move || {
                let mut buf = [0u8; STDERR_CHUNK_BYTES];
                loop {
                    match stderr.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            let text = String::from_utf8_lossy(&buf[..n]);
                            if let Ok(mut guard) = ring.lock() {
                                guard.push_scrubbed(&text);
                            }
                        }
                    }
                }
            })
        });
        Ok(Self {
            server_id: spec.server_id.clone(),
            child,
            transport: Some(StdioMcpTransport::new(BufReader::new(stdout), stdin)),
            stderr_ring,
            stderr_thread,
        })
    }

    /// Returns the registered MCP server identifier.
    pub fn server_id(&self) -> &str {
        &self.server_id
    }

    fn transport_mut(
        &mut self,
    ) -> Result<&mut StdioMcpTransport<BufReader<ChildStdout>, ChildStdin>, McpError> {
        self.transport
            .as_mut()
            .ok_or_else(|| McpError::TransportFailed {
                detail: format!("MCP transport closed for '{}'", self.server_id),
            })
    }

    /// Runs the MCP `2025-03-26` initialization handshake against the child process.
    pub fn initialize(
        &mut self,
        client_name: &str,
        client_version: &str,
    ) -> Result<Value, McpError> {
        self.transport_mut()?
            .initialize(client_name, client_version)
    }

    /// Sends `ping` to the child process.
    pub fn ping(&mut self) -> Result<(), McpError> {
        self.transport_mut()?.ping()
    }

    /// Lists tools exposed by the child process.
    pub fn list_tools(&mut self) -> Result<Value, McpError> {
        self.transport_mut()?.list_tools()
    }

    /// Calls a tool on the child process.
    pub fn call_tool(&mut self, name: &str, arguments: Value) -> Result<JsonRpcResponse, McpError> {
        self.transport_mut()?.call_tool(name, arguments)
    }

    /// Sends an arbitrary [`McpMethod`] request to the child process.
    pub fn send_request(
        &mut self,
        method: McpMethod,
        params: Value,
    ) -> Result<JsonRpcResponse, McpError> {
        self.transport_mut()?.send_request(method, params)
    }

    /// Sends an arbitrary [`McpControlMethod`] request to the child process.
    pub fn send_control(
        &mut self,
        method: McpControlMethod,
        params: Value,
    ) -> Result<JsonRpcResponse, McpError> {
        self.transport_mut()?.send_control(method, params)
    }

    /// Returns the secret-scrubbed bounded stderr buffer contents.
    pub fn stderr_contents(&self) -> String {
        self.stderr_ring
            .lock()
            .map(|g| g.contents())
            .unwrap_or_default()
    }

    /// Closes stdin, terminates the child if still running, reaps it, and joins stderr draining.
    pub fn shutdown(mut self) -> Result<Option<i32>, McpError> {
        let _ = self.transport.take();
        let status = match self.child.try_wait() {
            Ok(Some(st)) => st,
            Ok(None) => {
                let _ = self.child.kill();
                self.child.wait().map_err(|e| McpError::TransportFailed {
                    detail: format!("failed reaping MCP server '{}': {e}", self.server_id),
                })?
            }
            Err(e) => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                return Err(McpError::TransportFailed {
                    detail: format!("failed polling MCP server '{}': {e}", self.server_id),
                });
            }
        };
        if let Some(handle) = self.stderr_thread.take() {
            let _ = handle.join();
        }
        Ok(status.code())
    }
}

impl Drop for StdioMcpClient {
    fn drop(&mut self) {
        let _ = self.transport.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(handle) = self.stderr_thread.take() {
            let _ = handle.join();
        }
    }
}
