//! Parallel `<150 ms` loopback engine probe with HTTP fingerprinting (`V-LLM-13`).

use crate::RuntimeClass;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::Instant;

/// Default loopback ports that [`LocalEndpointProbe`] probes in parallel.
pub const DEFAULT_PROBE_PORTS: &[(&str, u16)] = &[
    ("ollama", 11434),
    ("llama-server", 8080),
    ("lm-studio", 1234),
    ("vllm", 8000),
    ("sglang", 30000),
    ("docker-model-runner", 12434),
    ("ktransformers", 10002),
];

/// Maximum probe timeout in milliseconds (`V-LLM-13`).
pub const MAX_PROBE_BUDGET_MS: u64 = 150;
/// Default HTTP timeout in milliseconds for loopback engine calls.
pub const DEFAULT_HTTP_TIMEOUT_MS: u64 = 30_000;
/// Maximum HTTP response body size in bytes (`16 MiB`).
pub const MAX_HTTP_RESPONSE_BYTES: u64 = 16 * 1024 * 1024;
/// Maximum size in bytes for HTTP response headers (`64 KiB`).
pub const MAX_HTTP_HEADER_BYTES: usize = 64 * 1024;
/// Maximum number of HTTP response header lines.
pub const MAX_HTTP_HEADER_COUNT: usize = 128;
/// Maximum custom probe targets accepted by [`LocalEndpointProbe::with_targets`].
pub const MAX_PROBE_TARGETS: usize = 64;

const MAX_PROBE_BODY_BYTES: usize = 256 * 1024;

/// One local engine discovered and fingerprinted on loopback.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveredLocalEngine {
    pub engine: String,
    pub host: String,
    pub port: u16,
    pub latency_ms: u32,
    pub runtime_class: RuntimeClass,
}

/// Parallel loopback probe across local inference runners within `150 ms`.
#[derive(Clone, Debug)]
pub struct LocalEndpointProbe {
    timeout_ms: u64,
    targets: Vec<(String, u16)>,
}

impl Default for LocalEndpointProbe {
    fn default() -> Self {
        Self::new(MAX_PROBE_BUDGET_MS)
    }
}

impl LocalEndpointProbe {
    /// Creates a probe for the standard loopback engine ports (`8080` probed once).
    pub fn new(timeout_ms: u64) -> Self {
        Self {
            timeout_ms: timeout_ms.min(MAX_PROBE_BUDGET_MS),
            targets: DEFAULT_PROBE_PORTS
                .iter()
                .map(|(name, port)| ((*name).to_owned(), *port))
                .collect(),
        }
    }

    /// Creates a probe targeting custom loopback `(engine, port)` entries for tests.
    pub fn with_targets(timeout_ms: u64, targets: Vec<(String, u16)>) -> Self {
        Self {
            timeout_ms: timeout_ms.min(MAX_PROBE_BUDGET_MS),
            targets: targets
                .into_iter()
                .filter(|(_, port)| *port > 0)
                .take(MAX_PROBE_TARGETS)
                .collect(),
        }
    }

    /// Probes all configured loopback ports across `127.0.0.1` and `[::1]` within `timeout_ms`.
    pub async fn probe_all(&self) -> Vec<DiscoveredLocalEngine> {
        let timeout = Duration::from_millis(self.timeout_ms);
        let mut handles = Vec::with_capacity(self.targets.len() * 2);
        for (name, port) in &self.targets {
            for ip in [
                IpAddr::V4(Ipv4Addr::LOCALHOST),
                IpAddr::V6(Ipv6Addr::LOCALHOST),
            ] {
                let name = name.clone();
                let port = *port;
                handles.push(tokio::spawn(async move {
                    let start = Instant::now();
                    let engine_opt =
                        tokio::time::timeout(timeout, fingerprint_endpoint(ip, port, &name))
                            .await
                            .ok()
                            .flatten();
                    engine_opt.map(|engine| DiscoveredLocalEngine {
                        engine,
                        host: ip.to_string(),
                        port,
                        latency_ms: start.elapsed().as_millis().min(u32::MAX as u128) as u32,
                        runtime_class: RuntimeClass::DiscoveredBestEffort,
                    })
                }));
            }
        }

        let mut raw = Vec::new();
        for handle in handles {
            if let Ok(Some(engine)) = handle.await {
                raw.push(engine);
            }
        }
        // Deduplicate dual-stack listeners per port; IPv4 `127.0.0.1` wins.
        raw.sort_by_key(|e| (e.port, if e.host == "127.0.0.1" { 0u8 } else { 1u8 }));
        let mut seen_ports = BTreeSet::new();
        let mut out = Vec::new();
        for entry in raw {
            if seen_ports.insert(entry.port) {
                out.push(entry);
            }
        }
        out
    }
}

async fn fingerprint_endpoint(ip: IpAddr, port: u16, target_name: &str) -> Option<String> {
    let lower = target_name.to_ascii_lowercase();
    if port == 11434 || lower.contains("ollama") {
        let (status, body) = http_get_bounded(ip, port, "/api/tags").await?;
        if status != 200 {
            return None;
        }
        let val: serde_json::Value = serde_json::from_slice(&body).ok()?;
        let models = val.get("models")?.as_array()?;
        let has_local = models.iter().any(|m| {
            if m.get("remote_host").is_some_and(|v| !v.is_null()) {
                return false;
            }
            let Some(name) = m.get("name").and_then(|v| v.as_str()) else {
                return false;
            };
            !name.ends_with(":cloud") && !name.ends_with(":latest-cloud")
        });
        return has_local.then(|| "ollama".to_owned());
    }

    if port == 8080
        || lower.contains("llama")
        || lower.contains("mlx-lm")
        || lower.contains("mlx_lm")
        || lower.contains("ramalama")
    {
        if let Some((status, body)) = http_get_bounded(ip, port, "/health").await
            && status == 200
            && let Ok(val) = serde_json::from_slice::<serde_json::Value>(&body)
            && val.get("status").is_some()
        {
            return Some("llama-server".to_owned());
        }
        let (status, body) = http_get_bounded(ip, port, "/v1/models").await?;
        if status != 200 {
            return None;
        }
        let val: serde_json::Value = serde_json::from_slice(&body).ok()?;
        let data = val.get("data")?.as_array()?;
        return detect_owned_by_runner(data, &["omlx", "vllm-mlx", "mlx-lm", "ramalama"]);
    }

    if port == 1234 || lower.contains("lm-studio") || lower.contains("lmstudio") {
        let (status, body) = http_get_bounded(ip, port, "/v1/models").await?;
        if status != 200 {
            return None;
        }
        let val: serde_json::Value = serde_json::from_slice(&body).ok()?;
        return val
            .get("data")
            .is_some_and(serde_json::Value::is_array)
            .then(|| "lm-studio".to_owned());
    }

    if port == 8000 || lower.contains("vllm") || lower.contains("omlx") {
        let (status, body) = http_get_bounded(ip, port, "/v1/models").await?;
        if status != 200 {
            return None;
        }
        let val: serde_json::Value = serde_json::from_slice(&body).ok()?;
        let data = val.get("data")?.as_array()?;
        if let Some(runner) = detect_owned_by_runner(data, &["omlx", "vllm-mlx", "mlx-lm"]) {
            return Some(runner);
        }
        if lower.contains("omlx") {
            return Some("omlx".to_owned());
        }
        if lower.contains("vllm-mlx") {
            return Some("vllm-mlx".to_owned());
        }
        return Some("vllm".to_owned());
    }

    if port == 30000 || lower.contains("sglang") {
        let (status, body) = http_get_bounded(ip, port, "/v1/models").await?;
        if status != 200 {
            return None;
        }
        let val: serde_json::Value = serde_json::from_slice(&body).ok()?;
        return val
            .get("data")
            .is_some_and(serde_json::Value::is_array)
            .then(|| "sglang".to_owned());
    }

    if port == 12434
        || lower.contains("docker-model-runner")
        || lower.contains("docker")
        || lower.contains("dmr")
    {
        for path in ["/engines/llama.cpp/v1/models", "/engines/v1/models"] {
            if let Some((status, body)) = http_get_bounded(ip, port, path).await
                && status == 200
                && let Ok(val) = serde_json::from_slice::<serde_json::Value>(&body)
                && val.get("data").is_some_and(serde_json::Value::is_array)
            {
                return Some("docker-model-runner".to_owned());
            }
        }
        return None;
    }

    if port == 10002 || lower.contains("ktransformers") {
        let (status, body) = http_get_bounded(ip, port, "/v1/models").await?;
        if status != 200 {
            return None;
        }
        let val: serde_json::Value = serde_json::from_slice(&body).ok()?;
        return val
            .get("data")
            .is_some_and(serde_json::Value::is_array)
            .then(|| "ktransformers".to_owned());
    }

    None
}

fn detect_owned_by_runner(data: &[serde_json::Value], candidates: &[&str]) -> Option<String> {
    for candidate in candidates {
        if data.iter().any(|item| {
            item.get("owned_by")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|owner| owner.eq_ignore_ascii_case(candidate))
        }) {
            return Some((*candidate).to_owned());
        }
    }
    None
}

async fn http_get_bounded(ip: IpAddr, port: u16, path: &str) -> Option<(u16, Vec<u8>)> {
    let addr = SocketAddr::new(ip, port);
    let mut stream = TcpStream::connect(addr).await.ok()?;
    let host_hdr = match ip {
        IpAddr::V4(v4) => format!("{v4}:{port}"),
        IpAddr::V6(v6) => format!("[{v6}]:{port}"),
    };
    let req = format!("GET {path} HTTP/1.0\r\nHost: {host_hdr}\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).await.ok()?;

    let mut raw = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let n = stream.read(&mut chunk).await.ok()?;
        if n == 0 {
            break;
        }
        let remaining = MAX_PROBE_BODY_BYTES.saturating_sub(raw.len());
        if remaining == 0 {
            return None;
        }
        raw.extend_from_slice(&chunk[..n.min(remaining)]);
    }

    let split = raw.windows(4).position(|w| w == b"\r\n\r\n")?;
    if split > MAX_HTTP_HEADER_BYTES {
        return None;
    }
    let head = std::str::from_utf8(&raw[..split]).ok()?;
    if head.lines().count() > MAX_HTTP_HEADER_COUNT {
        return None;
    }
    let status_line = head.lines().next()?;
    let status: u16 = status_line.split_whitespace().nth(1)?.parse().ok()?;
    let is_chunked = head.lines().any(|line| {
        line.split_once(':').is_some_and(|(k, v)| {
            k.trim().eq_ignore_ascii_case("transfer-encoding")
                && v.to_ascii_lowercase().contains("chunked")
        })
    });
    let body_bytes = &raw[split + 4..];
    let body = if is_chunked {
        decode_simple_chunked(body_bytes)?
    } else {
        body_bytes.to_vec()
    };
    Some((status, body))
}

fn decode_simple_chunked(data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < data.len() {
        let line_end = data[pos..].windows(2).position(|w| w == b"\r\n")? + pos;
        let size_str = std::str::from_utf8(&data[pos..line_end]).ok()?.trim();
        let size_hex = size_str.split(';').next()?.trim();
        let len = usize::from_str_radix(size_hex, 16).ok()?;
        pos = line_end + 2;
        if len == 0 {
            return Some(out);
        }
        let end = pos.checked_add(len)?;
        if end > data.len() || out.len().saturating_add(len) > MAX_PROBE_BODY_BYTES {
            return None;
        }
        out.extend_from_slice(&data[pos..end]);
        pos = end;
        if data.get(pos..pos + 2) != Some(b"\r\n") {
            return None;
        }
        pos += 2;
    }
    None
}
