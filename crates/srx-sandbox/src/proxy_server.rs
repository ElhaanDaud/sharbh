//! `current_thread` Tokio `ScopedReverseProxy` and opt-in ECDSA P-256 local-CA helper.

use crate::broker::is_bidi_or_invisible_control;
use crate::ssrf::{match_pinned_allowlist_by_host_path, split_authority_host_port};
use crate::{
    DEFAULT_MAX_BODY_BYTES, EgressProxy, ProxyConfig, ProxyMode, ProxySession, SandboxError,
    StreamingSecretScrubber, match_pinned_allowlist, parse_and_check_host_ip,
    strip_anti_spoof_headers,
};
use bytes::Bytes;
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Incoming;
use hyper::header::{CONNECTION, CONTENT_LENGTH, HOST};
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use rcgen::{BasicConstraints, CertificateParams, DnType, IsCa, KeyPair, PKCS_ECDSA_P256_SHA256};
use serde::Deserialize;
use srx_policy::{
    ContentDigest, DeclassificationReceipt, ScrubStatus, verify_declassification_receipt,
};
use srx_proto::{EgressTier, SessionId};
use std::collections::BTreeMap;
use std::io::Write;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const RECEIPT_HEADER: &str = "x-srx-declassification-receipt";

/// Maximum accepted length of a base64url-encoded `X-Srx-Declassification-Receipt` header.
pub const MAX_RECEIPT_B64_BYTES: usize = 16 * 1024;

/// Maximum active entries retained in the proxy receipt replay cache.
pub const MAX_CONSUMED_RECEIPTS: usize = 65_536;

/// Maximum concurrent sessions retained by [`ScopedProxySupervisor`].
pub const MAX_PROXY_SESSIONS: usize = 256;

const MAX_CONCURRENT_PROXY_CONNS: usize = 256;
const UPSTREAM_IO_TIMEOUT: Duration = Duration::from_secs(30);

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const fn unix_o_nofollow() -> i32 {
    0x0100
}

#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )),
    any(target_arch = "aarch64", target_arch = "arm")
))]
const fn unix_o_nofollow() -> i32 {
    0o100000
}

#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )),
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const fn unix_o_nofollow() -> i32 {
    0o400000
}

/// Startup JSON configuration for Phase 1 `srx-proxy` loopback forwarding.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProxyRunConfig {
    pub proxy: ProxyConfig,
    pub upstream_base_url: String,
}

/// Strictly decodes an exact 64-character lowercase or uppercase hex string into `[u8; 32]`.
pub fn decode_hex_32(hex: &str) -> Result<[u8; 32], SandboxError> {
    let bytes = hex.as_bytes();
    if bytes.len() != 64 {
        return Err(SandboxError::PolicyDenied(
            "expected 64-character hex public key".into(),
        ));
    }
    let mut out = [0u8; 32];
    for (i, chunk) in bytes.as_chunks::<2>().0.iter().enumerate() {
        let hi = hex_nibble(chunk[0])?;
        let lo = hex_nibble(chunk[1])?;
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8, SandboxError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(SandboxError::PolicyDenied("invalid hex character".into())),
    }
}

/// Strict inline RFC 4648 base64url decoder (accepts optional `=` padding).
pub fn decode_base64url_strict(input: &str) -> Result<Vec<u8>, SandboxError> {
    if input.is_empty() {
        return Err(SandboxError::PolicyDenied("empty receipt header".into()));
    }
    let raw = input.as_bytes();
    let trimmed = raw
        .strip_suffix(b"==")
        .or_else(|| raw.strip_suffix(b"="))
        .unwrap_or(raw);
    if trimmed.contains(&b'=') || trimmed.len() % 4 == 1 {
        return Err(SandboxError::PolicyDenied(
            "invalid base64url padding".into(),
        ));
    }
    if raw.len() != trimmed.len() && !raw.len().is_multiple_of(4) {
        return Err(SandboxError::PolicyDenied(
            "invalid base64url padded length".into(),
        ));
    }
    let mut out = Vec::with_capacity((trimmed.len() * 3) / 4);
    let mut idx = 0usize;
    while idx < trimmed.len() {
        let rem = trimmed.len() - idx;
        let a = b64url_val(trimmed[idx])?;
        let b = b64url_val(trimmed[idx + 1])?;
        out.push((a << 2) | (b >> 4));
        if rem >= 3 {
            let c = b64url_val(trimmed[idx + 2])?;
            out.push(((b & 0x0F) << 4) | (c >> 2));
            if rem >= 4 {
                let d = b64url_val(trimmed[idx + 3])?;
                out.push(((c & 0x03) << 6) | d);
            } else if (c & 0x03) != 0 {
                return Err(SandboxError::PolicyDenied(
                    "non-zero trailing base64url bits".into(),
                ));
            }
        } else if (b & 0x0F) != 0 {
            return Err(SandboxError::PolicyDenied(
                "non-zero trailing base64url bits".into(),
            ));
        }
        idx += 4;
    }
    Ok(out)
}

fn b64url_val(b: u8) -> Result<u8, SandboxError> {
    match b {
        b'A'..=b'Z' => Ok(b - b'A'),
        b'a'..=b'z' => Ok(b - b'a' + 26),
        b'0'..=b'9' => Ok(b - b'0' + 52),
        b'-' => Ok(62),
        b'_' => Ok(63),
        _ => Err(SandboxError::PolicyDenied(
            "invalid base64url character".into(),
        )),
    }
}

/// Strictly parses `http://(127.0.0.1|[::1]):<nonzero-u16>` (optional trailing `/`).
pub fn parse_upstream_loopback_addr(raw: &str) -> Result<SocketAddr, SandboxError> {
    let trimmed = raw.strip_suffix('/').unwrap_or(raw);
    let Some(authority) = trimmed.strip_prefix("http://") else {
        return Err(SandboxError::PolicyDenied(
            "upstream_base_url must use http:// loopback".into(),
        ));
    };
    if authority.contains(['@', '/', '?', '#']) {
        return Err(SandboxError::PolicyDenied(
            "upstream_base_url must not contain userinfo, path, query, or fragment".into(),
        ));
    }
    let addr: SocketAddr = authority.parse().map_err(|_| {
        SandboxError::PolicyDenied(
            "upstream_base_url must be 127.0.0.1:<port> or [::1]:<port>".into(),
        )
    })?;
    if !addr.ip().is_loopback() || addr.port() == 0 {
        return Err(SandboxError::PolicyDenied(
            "upstream_base_url must be loopback with non-zero port".into(),
        ));
    }
    Ok(addr)
}

/// Verifies the signed `DeclassificationReceipt`, wire body digest, scope, TTL, and replay cache.
pub fn verify_proxy_receipt(
    receipt_b64: Option<&str>,
    body_bytes: &[u8],
    pubkey: &[u8; 32],
    expected_scope: &str,
    consumed: &Mutex<BTreeMap<[u8; 16], i64>>,
    now_ns: i64,
) -> Result<(), SandboxError> {
    let Some(b64) = receipt_b64 else {
        return Err(SandboxError::PolicyDenied(
            "missing X-Srx-Declassification-Receipt header".into(),
        ));
    };
    if *pubkey == [0u8; 32] {
        return Err(SandboxError::PolicyDenied(
            "all-zero receipt verification public key rejected".into(),
        ));
    }
    if b64.len() > MAX_RECEIPT_B64_BYTES {
        return Err(SandboxError::PolicyDenied(
            "declassification receipt header exceeds size limit".into(),
        ));
    }
    let json_bytes = decode_base64url_strict(b64)?;
    let receipt: DeclassificationReceipt = serde_json::from_slice(&json_bytes).map_err(|e| {
        SandboxError::PolicyDenied(format!("invalid declassification receipt JSON: {e}"))
    })?;
    let digest = ContentDigest(*blake3::hash(body_bytes).as_bytes());
    verify_declassification_receipt(&receipt, pubkey, &digest, expected_scope, now_ns)
        .map_err(|e| SandboxError::PolicyDenied(format!("receipt rejected: {e}")))?;

    let mut guard = consumed
        .lock()
        .map_err(|_| SandboxError::HelperSpawnFailed("receipt replay map poisoned".into()))?;
    guard.retain(|_, exp| *exp > now_ns);
    if guard.contains_key(&receipt.receipt_id) {
        return Err(SandboxError::PolicyDenied(
            "replayed declassification receipt_id".into(),
        ));
    }
    if guard.len() >= MAX_CONSUMED_RECEIPTS {
        return Err(SandboxError::PolicyDenied(
            "receipt replay cache capacity exceeded".into(),
        ));
    }
    guard.insert(receipt.receipt_id, receipt.expires_ns);
    Ok(())
}

type ProxyBody = BoxBody<Bytes, hyper::Error>;

fn full_status_response(status: StatusCode, msg: &str) -> Response<ProxyBody> {
    let body = Full::new(Bytes::copy_from_slice(msg.as_bytes()))
        .map_err(|never| match never {})
        .boxed();
    Response::builder()
        .status(status)
        .header(CONTENT_LENGTH, msg.len())
        .body(body)
        .unwrap_or_else(|_| Response::new(Full::new(Bytes::new()).map_err(|n| match n {}).boxed()))
}

struct ProxyState {
    cfg: ProxyConfig,
    upstream: SocketAddr,
    pubkey: [u8; 32],
    consumed: Mutex<BTreeMap<[u8; 16], i64>>,
}

fn system_now_ns() -> i64 {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(dur.as_nanos()).unwrap_or(i64::MAX)
}

async fn handle_proxy_request(
    req: Request<Incoming>,
    state: Arc<ProxyState>,
) -> Result<Response<ProxyBody>, hyper::Error> {
    let host_headers: Vec<&str> = req
        .headers()
        .get_all(HOST)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .collect();
    if host_headers.len() != 1 || req.headers().get_all(HOST).iter().count() != 1 {
        return Ok(full_status_response(
            StatusCode::FORBIDDEN,
            "expected exactly one valid Host header",
        ));
    }
    let raw_host = host_headers[0];
    let (host_part, _port) = match split_authority_host_port(raw_host) {
        Ok(hp) => hp,
        Err(err) => {
            return Ok(full_status_response(
                StatusCode::FORBIDDEN,
                &err.to_string(),
            ));
        }
    };
    let host = host_part.to_ascii_lowercase();

    for (name, val) in req.headers() {
        let lower = name.as_str().to_ascii_lowercase();
        let is_sensitive = matches!(
            lower.as_str(),
            "host"
                | "content-length"
                | "transfer-encoding"
                | "connection"
                | "proxy-authorization"
                | "proxy-connection"
                | "upgrade"
                | "srx.policy_applied"
                | "srx.telemetry_role"
        ) || lower.starts_with("x-srx-");
        if is_sensitive && val.to_str().is_err() {
            return Ok(full_status_response(
                StatusCode::FORBIDDEN,
                "non-UTF-8 sensitive header rejected",
            ));
        }
    }

    let receipt_count = req.headers().get_all(RECEIPT_HEADER).iter().count();
    if receipt_count > 1 {
        return Ok(full_status_response(
            StatusCode::FORBIDDEN,
            "duplicate X-Srx-Declassification-Receipt header",
        ));
    }
    let saved_receipt: Option<String> = match req.headers().get(RECEIPT_HEADER) {
        Some(v) => match v.to_str() {
            Ok(s) => Some(s.to_owned()),
            Err(_) => {
                return Ok(full_status_response(
                    StatusCode::FORBIDDEN,
                    "non-UTF-8 receipt header",
                ));
            }
        },
        None => None,
    };

    let raw_path = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str().to_owned())
        .unwrap_or_else(|| "/".to_owned());
    let Some(matched_rule) =
        match_pinned_allowlist_by_host_path(&host, &raw_path, &state.cfg.allowlist)
    else {
        return Ok(full_status_response(
            StatusCode::FORBIDDEN,
            "target not in pinned allowlist",
        ));
    };
    let scheme = matched_rule.scheme.to_ascii_lowercase();
    let clean_path = raw_path.split(['?', '#']).next().unwrap_or(&raw_path);
    let expected_scope = if host.contains(':') {
        format!("{scheme}://[{host}]{clean_path}")
    } else {
        format!("{scheme}://{host}{clean_path}")
    };

    let max_body = if state.cfg.max_body_bytes == 0 {
        DEFAULT_MAX_BODY_BYTES
    } else {
        state.cfg.max_body_bytes
    };
    let max_usize = usize::try_from(max_body).unwrap_or(usize::MAX);

    let (parts, body) = req.into_parts();
    let mut header_vec: Vec<(String, String)> = parts
        .headers
        .iter()
        .filter_map(|(k, v)| {
            v.to_str()
                .ok()
                .map(|s| (k.as_str().to_owned(), s.to_owned()))
        })
        .collect();

    if let Err(err) =
        validate_proxy_request(&state.cfg, &scheme, &host, &raw_path, 0, &mut header_vec)
    {
        let status = match err {
            SandboxError::BodyTooLarge { .. } => StatusCode::PAYLOAD_TOO_LARGE,
            _ => StatusCode::FORBIDDEN,
        };
        return Ok(full_status_response(status, &err.to_string()));
    }

    let body_bytes = match Limited::new(body, max_usize).collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(_) => {
            return Ok(full_status_response(
                StatusCode::PAYLOAD_TOO_LARGE,
                "request body exceeds max_body_bytes",
            ));
        }
    };

    let now_ns = system_now_ns();
    if let Err(err) = verify_proxy_receipt(
        saved_receipt.as_deref(),
        &body_bytes,
        &state.pubkey,
        &expected_scope,
        &state.consumed,
        now_ns,
    ) {
        return Ok(full_status_response(
            StatusCode::FORBIDDEN,
            &err.to_string(),
        ));
    }

    let stream = match tokio::time::timeout(
        UPSTREAM_IO_TIMEOUT,
        tokio::net::TcpStream::connect(state.upstream),
    )
    .await
    {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => {
            return Ok(full_status_response(
                StatusCode::BAD_GATEWAY,
                &format!("upstream connect failed: {e}"),
            ));
        }
        Err(_) => {
            return Ok(full_status_response(
                StatusCode::GATEWAY_TIMEOUT,
                "upstream connect timed out",
            ));
        }
    };
    let io = TokioIo::new(stream);
    let (mut sender, conn) = match tokio::time::timeout(
        UPSTREAM_IO_TIMEOUT,
        hyper::client::conn::http1::handshake(io),
    )
    .await
    {
        Ok(Ok(pair)) => pair,
        Ok(Err(e)) => {
            return Ok(full_status_response(
                StatusCode::BAD_GATEWAY,
                &format!("upstream handshake failed: {e}"),
            ));
        }
        Err(_) => {
            return Ok(full_status_response(
                StatusCode::GATEWAY_TIMEOUT,
                "upstream handshake timed out",
            ));
        }
    };
    tokio::spawn(async move {
        let _ = conn.await;
    });

    let mut connection_nominated: Vec<String> = Vec::new();
    for (name, val) in &header_vec {
        if name.eq_ignore_ascii_case(CONNECTION.as_str()) {
            for tok in val.split(',') {
                let norm = tok.trim().to_ascii_lowercase();
                if !norm.is_empty() && !connection_nominated.contains(&norm) {
                    connection_nominated.push(norm);
                }
            }
        }
    }

    let mut out_builder = Request::builder().method(parts.method).uri(raw_path);
    for (name, val) in header_vec {
        let lower = name.to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "connection"
                | "keep-alive"
                | "proxy-authenticate"
                | "proxy-authorization"
                | "te"
                | "trailer"
                | "trailers"
                | "transfer-encoding"
                | "upgrade"
                | "proxy-connection"
                | "content-length"
        ) || connection_nominated.iter().any(|h| h == &lower)
        {
            continue;
        }
        out_builder = out_builder.header(name, val);
    }
    out_builder = out_builder.header(CONTENT_LENGTH, body_bytes.len());
    let out_req = match out_builder.body(
        Full::new(body_bytes)
            .map_err(|never| match never {})
            .boxed(),
    ) {
        Ok(r) => r,
        Err(e) => {
            return Ok(full_status_response(
                StatusCode::BAD_REQUEST,
                &format!("build upstream request failed: {e}"),
            ));
        }
    };

    match tokio::time::timeout(UPSTREAM_IO_TIMEOUT, sender.send_request(out_req)).await {
        Ok(Ok(resp)) => Ok(resp.map(|b| b.boxed())),
        Ok(Err(e)) => Ok(full_status_response(
            StatusCode::BAD_GATEWAY,
            &format!("upstream request failed: {e}"),
        )),
        Err(_) => Ok(full_status_response(
            StatusCode::GATEWAY_TIMEOUT,
            "upstream request timed out",
        )),
    }
}

/// Runs the Phase 1 loopback `hyper 1.x` HTTP/1.1 reverse proxy on `127.0.0.1:0`.
pub async fn run_loopback_proxy(
    run_cfg: ProxyRunConfig,
    pubkey: [u8; 32],
    on_bound: impl FnOnce(SocketAddr),
) -> Result<(), SandboxError> {
    if pubkey == [0u8; 32] {
        return Err(SandboxError::PolicyDenied(
            "all-zero receipt verification public key rejected".into(),
        ));
    }
    let upstream = parse_upstream_loopback_addr(&run_cfg.upstream_base_url)?;
    let listener =
        ScopedProxySupervisor::bind_loopback(SocketAddr::from(([127, 0, 0, 1], 0))).await?;
    let local_addr = listener
        .local_addr()
        .map_err(|e| SandboxError::HelperSpawnFailed(format!("proxy local_addr failed: {e}")))?;
    on_bound(local_addr);

    let state = Arc::new(ProxyState {
        cfg: run_cfg.proxy,
        upstream,
        pubkey,
        consumed: Mutex::new(BTreeMap::new()),
    });
    let conn_limit = Arc::new(tokio::sync::Semaphore::new(MAX_CONCURRENT_PROXY_CONNS));

    loop {
        let (stream, _) = listener
            .accept()
            .await
            .map_err(|e| SandboxError::HelperSpawnFailed(format!("proxy accept failed: {e}")))?;
        let Ok(permit) = Arc::clone(&conn_limit).acquire_owned().await else {
            return Ok(());
        };
        let io = TokioIo::new(stream);
        let st = Arc::clone(&state);
        tokio::spawn(async move {
            let _permit = permit;
            let svc = service_fn(move |req| {
                let st_inner = Arc::clone(&st);
                handle_proxy_request(req, st_inner)
            });
            let _ = hyper::server::conn::http1::Builder::new()
                .serve_connection(io, svc)
                .await;
        });
    }
}

static CA_FILE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Ephemeral ECDSA P-256 local CA generated solely for explicit `OptInLocalCaMitm` sessions.
pub struct EphemeralSessionCa {
    pub cert_pem: String,
    key_pem: zeroize::Zeroizing<String>,
}

impl EphemeralSessionCa {
    /// Generates a fresh ECDSA P-256 CA certificate in memory using `ring`.
    pub fn generate(common_name: &str) -> Result<Self, SandboxError> {
        if common_name.is_empty()
            || common_name.len() > 128
            || common_name.chars().any(is_bidi_or_invisible_control)
        {
            return Err(SandboxError::PolicyDenied(
                "invalid ephemeral CA common name".to_owned(),
            ));
        }
        let mut params = CertificateParams::new(Vec::<String>::new())
            .map_err(|e| SandboxError::HelperSpawnFailed(format!("CA params failed: {e}")))?;
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        params
            .distinguished_name
            .push(DnType::CommonName, common_name);
        let key_pair = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)
            .map_err(|e| SandboxError::HelperSpawnFailed(format!("CA keygen failed: {e}")))?;
        let cert = params
            .self_signed(&key_pair)
            .map_err(|e| SandboxError::HelperSpawnFailed(format!("CA self-sign failed: {e}")))?;
        Ok(Self {
            cert_pem: cert.pem(),
            key_pem: zeroize::Zeroizing::new(key_pair.serialize_pem()),
        })
    }

    /// Returns whether a private key exists without exposing key bytes.
    pub fn has_key(&self) -> bool {
        !self.key_pem.is_empty()
    }
}

/// Validates a proxy request envelope before upstream forwarding.
pub fn validate_proxy_request(
    cfg: &ProxyConfig,
    scheme: &str,
    host: &str,
    path: &str,
    body_len: u64,
    headers: &mut Vec<(String, String)>,
) -> Result<(), SandboxError> {
    if cfg.egress_tier == EgressTier::AirgapLocal {
        return Err(SandboxError::PolicyDenied(
            "egress blocked in AirgapLocal".to_owned(),
        ));
    }
    let max_body = if cfg.max_body_bytes == 0 {
        DEFAULT_MAX_BODY_BYTES
    } else {
        cfg.max_body_bytes
    };
    if body_len > max_body {
        return Err(SandboxError::BodyTooLarge {
            actual: body_len,
            limit: max_body,
        });
    }
    strip_anti_spoof_headers(headers);
    let _ = parse_and_check_host_ip(host, cfg.egress_tier, false)?;
    if match_pinned_allowlist(scheme, host, path, &cfg.allowlist).is_none() {
        return Err(SandboxError::PolicyDenied(format!(
            "unlisted proxy target {scheme}://{host}{path}"
        )));
    }
    Ok(())
}

/// Validates a TLS handshake alert under `OptInLocalCaMitm` mode (never opens blind `CONNECT`).
pub fn handle_mitm_handshake_outcome(
    mode: ProxyMode,
    client_rejected_ca: bool,
) -> Result<(), SandboxError> {
    if mode == ProxyMode::OptInLocalCaMitm && client_rejected_ca {
        return Err(SandboxError::CaRejectedByClient);
    }
    Ok(())
}

/// Scrubs a response body chunk and reports whether a secret pattern matched.
pub fn scrub_response_chunk(chunk: &[u8]) -> ScrubStatus {
    let mut scrubber = StreamingSecretScrubber::new();
    scrubber.push_chunk(chunk)
}

/// Builds a `rustls::ClientConfig` pinned to `webpki-roots` using the `ring` provider.
pub fn build_rustls_client_config() -> Result<rustls::ClientConfig, SandboxError> {
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    // `deny.toml` pins `ring` over `aws-lc-rs` in default builds.
    #[allow(deprecated)]
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| SandboxError::HelperSpawnFailed(format!("rustls versions failed: {e}")))?
        .with_root_certificates(roots)
        .with_no_client_auth()
        .pipe_ok()
}

/// Builds a TLS 1.3-only `rustls::ClientConfig` for PQC-enforcing outbound connections (`ADR-0010`).
pub fn build_pqc_strict_rustls_client_config() -> Result<rustls::ClientConfig, SandboxError> {
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    // `deny.toml` pins `ring` over `aws-lc-rs` in default builds.
    #[allow(deprecated)]
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| SandboxError::HelperSpawnFailed(format!("rustls TLS 1.3 failed: {e}")))?
        .with_root_certificates(roots)
        .with_no_client_auth()
        .pipe_ok()
}

trait PipeOk: Sized {
    fn pipe_ok(self) -> Result<Self, SandboxError> {
        Ok(self)
    }
}
impl PipeOk for rustls::ClientConfig {}

/// In-process session registry implementing `EgressProxy`.
pub struct ScopedProxySupervisor {
    sessions: Mutex<BTreeMap<[u8; 16], ProxySession>>,
}

impl Default for ScopedProxySupervisor {
    fn default() -> Self {
        Self::new()
    }
}

impl ScopedProxySupervisor {
    /// Creates an empty supervisor map.
    pub fn new() -> Self {
        Self {
            sessions: Mutex::new(BTreeMap::new()),
        }
    }

    /// Binds an ephemeral loopback listener address for one session.
    pub async fn bind_loopback(addr: SocketAddr) -> Result<tokio::net::TcpListener, SandboxError> {
        if !addr.ip().is_loopback() {
            return Err(SandboxError::SsrfBlocked {
                target_ip: addr.ip().to_string(),
                rule: "proxy_listen_must_be_loopback".to_owned(),
            });
        }
        tokio::net::TcpListener::bind(addr)
            .await
            .map_err(|e| SandboxError::HelperSpawnFailed(format!("proxy bind failed: {e}")))
    }
}

impl EgressProxy for ScopedProxySupervisor {
    fn start_session(&self, cfg: &ProxyConfig) -> Result<ProxySession, SandboxError> {
        if cfg.session_id.0 == [0u8; 16] {
            return Err(SandboxError::PolicyDenied(
                "all-zero proxy session_id rejected".into(),
            ));
        }
        {
            let guard = self
                .sessions
                .lock()
                .map_err(|_| SandboxError::HelperSpawnFailed("proxy map lock poisoned".into()))?;
            if !guard.contains_key(&cfg.session_id.0) && guard.len() >= MAX_PROXY_SESSIONS {
                return Err(SandboxError::PolicyDenied(format!(
                    "proxy session table cap ({MAX_PROXY_SESSIONS}) reached"
                )));
            }
        }
        let ca_cert_path = match cfg.mode {
            ProxyMode::ScopedReverseProxy => None,
            ProxyMode::OptInLocalCaMitm => {
                let ca = EphemeralSessionCa::generate("srx-session-ca")?;
                let seq = CA_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
                let path = std::env::temp_dir().join(format!(
                    "srx-ca-{}-{seq}-{}.pem",
                    std::process::id(),
                    blake3::hash(&cfg.session_id.0).to_hex()
                ));
                let mut opts = std::fs::OpenOptions::new();
                opts.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    opts.custom_flags(unix_o_nofollow()).mode(0o600);
                }
                let mut file = opts.open(&path).map_err(|e| {
                    SandboxError::HelperSpawnFailed(format!("CA create failed: {e}"))
                })?;
                if let Err(e) = file.write_all(ca.cert_pem.as_bytes()) {
                    drop(file);
                    let _ = std::fs::remove_file(&path);
                    return Err(SandboxError::HelperSpawnFailed(format!(
                        "CA write failed: {e}"
                    )));
                }
                Some(path.to_string_lossy().into_owned())
            }
        };
        let session = ProxySession {
            session_id: cfg.session_id,
            listen_addr: "127.0.0.1:0".to_owned(),
            ca_cert_path,
        };
        let mut guard = self
            .sessions
            .lock()
            .map_err(|_| SandboxError::HelperSpawnFailed("proxy map lock poisoned".into()))?;
        guard.insert(cfg.session_id.0, session.clone());
        Ok(session)
    }

    fn stop_session(&self, session_id: SessionId) -> Result<(), SandboxError> {
        let removed = {
            let mut guard = self
                .sessions
                .lock()
                .map_err(|_| SandboxError::HelperSpawnFailed("proxy map lock poisoned".into()))?;
            guard.remove(&session_id.0)
        };
        if let Some(session) = removed
            && let Some(path) = session.ca_cert_path
        {
            let _ = std::fs::remove_file(path);
        }
        Ok(())
    }
}
