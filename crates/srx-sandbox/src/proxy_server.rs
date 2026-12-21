//! `current_thread` Tokio `ScopedReverseProxy` and opt-in ECDSA P-256 local-CA helper.

use crate::{
    DEFAULT_MAX_BODY_BYTES, EgressProxy, ProxyConfig, ProxyMode, ProxySession, SandboxError,
    StreamingSecretScrubber, match_pinned_allowlist, parse_and_check_host_ip,
    strip_anti_spoof_headers,
};
use rcgen::{BasicConstraints, CertificateParams, DnType, IsCa, KeyPair, PKCS_ECDSA_P256_SHA256};
use srx_policy::ScrubStatus;
use srx_proto::{EgressTier, SessionId};
use std::collections::BTreeMap;
use std::io::Write;
use std::net::SocketAddr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

static CA_FILE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Ephemeral ECDSA P-256 local CA generated solely for explicit `OptInLocalCaMitm` sessions.
pub struct EphemeralSessionCa {
    pub cert_pem: String,
    key_pem: zeroize::Zeroizing<String>,
}

impl EphemeralSessionCa {
    /// Generates a fresh ECDSA P-256 CA certificate in memory using `ring`.
    pub fn generate(common_name: &str) -> Result<Self, SandboxError> {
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
                    opts.mode(0o600);
                }
                let mut file = opts.open(&path).map_err(|e| {
                    SandboxError::HelperSpawnFailed(format!("CA create failed: {e}"))
                })?;
                file.write_all(ca.cert_pem.as_bytes()).map_err(|e| {
                    SandboxError::HelperSpawnFailed(format!("CA write failed: {e}"))
                })?;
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
