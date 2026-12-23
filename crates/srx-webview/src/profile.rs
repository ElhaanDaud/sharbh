//! Profile isolation, `PreviewProxy` routing (`INV-GUI-07`), and `@eN` `frame_epoch` refs (`FF-095`, `FF-097`).

use crate::ipc::MAX_IPC_FRAME_BYTES;
use crate::preview::{
    LinkPreviewRequest, extract_url_host, extract_url_origin, is_loopback_host_or_ip,
    validate_link_preview_request,
};
use crate::types::{
    BrowserProfileId, ElementRef, MAX_ACCESSIBLE_NAME_BYTES, MAX_USER_AGENT_BYTES, WebviewAction,
    WebviewError, WebviewHost, WebviewPolicy, parse_element_handle_index,
};
use async_trait::async_trait;
use srx_kit::SurfaceError;
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::EgressTier;
use srx_sandbox::{LoopbackPreviewProxy, PreviewProxy};
use std::collections::BTreeMap;
use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Maximum `@eN` elements snapshotted in one request.
pub const MAX_SNAPSHOT_REFS: usize = 512;
/// Maximum isolated browser profiles retained inside one [`IsolatedWebviewEngine`].
pub const MAX_WEBVIEW_PROFILES: usize = 64;
/// Maximum cookie or storage entries retained per profile.
pub const MAX_PROFILE_KV_ENTRIES: usize = 512;
/// Maximum byte length for one profile cookie/storage key or value.
pub const MAX_PROFILE_KV_BYTES: usize = 4_096;

/// Partitioned on-disk directories for one isolated [`BrowserProfileId`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileStorageLayout {
    pub root_dir: PathBuf,
    pub cookies_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub storage_dir: PathBuf,
}

impl ProfileStorageLayout {
    /// Creates strictly isolated `0700` cookies, cache, and storage directories for `profile`.
    pub fn ensure(base_dir: &Path, profile: &BrowserProfileId) -> Result<Self, WebviewError> {
        let validated = BrowserProfileId::parse(profile.as_str())?;
        reject_symlink_or_non_dir(base_dir)?;
        let root_dir = base_dir.join(validated.as_str());
        let cookies_dir = root_dir.join("cookies");
        let cache_dir = root_dir.join("cache");
        let storage_dir = root_dir.join("storage");
        for dir in [&root_dir, &cookies_dir, &cache_dir, &storage_dir] {
            reject_symlink_or_non_dir(dir)?;
            fs::create_dir_all(dir).map_err(|e| {
                WebviewError::Storage(format!("create profile dir {} failed: {e}", dir.display()))
            })?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                reject_symlink_or_non_dir(dir)?;
                let perms = fs::Permissions::from_mode(0o700);
                fs::set_permissions(dir, perms).map_err(|e| {
                    WebviewError::Storage(format!("chmod 0700 {} failed: {e}", dir.display()))
                })?;
            }
        }
        Ok(Self {
            root_dir,
            cookies_dir,
            cache_dir,
            storage_dir,
        })
    }
}

fn reject_symlink_or_non_dir(path: &Path) -> Result<(), WebviewError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Err(WebviewError::Storage(format!(
            "refusing symlink path: {}",
            path.display()
        ))),
        Ok(meta) if !meta.file_type().is_dir() => Err(WebviewError::Storage(format!(
            "refusing non-directory path: {}",
            path.display()
        ))),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(WebviewError::Storage(format!(
            "stat {} failed: {e}",
            path.display()
        ))),
    }
}

fn sanitize_label(raw: &str, max_bytes: usize) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() && !crate::is_invisible_format(*c))
        .collect();
    let matcher = LinearSecretMatcher::new();
    let (redacted, _) = matcher.redact(&cleaned);
    let trimmed = redacted.trim();
    if trimmed.len() <= max_bytes {
        return trimmed.to_owned();
    }
    let mut end = max_bytes;
    while !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    trimmed[..end].to_owned()
}

/// Seeded DOM element descriptor stored inside one profile frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameElementSpec {
    pub role: String,
    pub accessible_name: String,
}

#[derive(Debug)]
struct ProfileState {
    policy: WebviewPolicy,
    frame_epoch: u64,
    last_nav_ns: Option<i64>,
    active_url: Option<String>,
    active_origin: Option<String>,
    cookies: BTreeMap<String, String>,
    storage: BTreeMap<String, String>,
    elements: Vec<ElementRef>,
}

/// Pure-Rust isolated browser engine enforcing profile partitions, `PreviewProxy`, and `@eN` epochs.
pub struct IsolatedWebviewEngine {
    preview_proxy: Option<Arc<LoopbackPreviewProxy>>,
    profiles: Mutex<BTreeMap<String, ProfileState>>,
    egress_tier: EgressTier,
    allow_lan_rfc1918: bool,
}

impl Default for IsolatedWebviewEngine {
    fn default() -> Self {
        Self::new(None, EgressTier::AirgapLocal, false)
    }
}

impl IsolatedWebviewEngine {
    /// Creates a new isolated engine wired to an optional [`LoopbackPreviewProxy`].
    pub fn new(
        preview_proxy: Option<Arc<LoopbackPreviewProxy>>,
        egress_tier: EgressTier,
        allow_lan_rfc1918: bool,
    ) -> Self {
        Self {
            preview_proxy,
            profiles: Mutex::new(BTreeMap::new()),
            egress_tier,
            allow_lan_rfc1918,
        }
    }

    fn lock_profiles(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, BTreeMap<String, ProfileState>>, WebviewError> {
        self.profiles
            .lock()
            .map_err(|_| WebviewError::Storage("profile map lock poisoned".to_owned()))
    }

    fn validate_policy(policy: &WebviewPolicy) -> Result<(), WebviewError> {
        let _ = BrowserProfileId::parse(policy.profile.as_str())?;
        if let Some(ref ua) = policy.user_agent_override
            && (ua.trim().is_empty()
                || ua.len() > MAX_USER_AGENT_BYTES
                || ua
                    .chars()
                    .any(|c| c.is_control() || crate::is_bidi_override(c)))
        {
            return Err(WebviewError::InvalidUserAgent(
                "user agent must be 1..=256 printable bytes".to_owned(),
            ));
        }
        Ok(())
    }

    fn validate_navigation_url(
        &self,
        policy: &WebviewPolicy,
        url: &str,
        resolved_ips: &[IpAddr],
        now_ns: i64,
    ) -> Result<String, WebviewError> {
        let origin = extract_url_origin(url)?;
        let host = extract_url_host(url)?;
        let lower_host = host.trim_end_matches('.').to_ascii_lowercase();

        if lower_host.ends_with(".localhost") || is_loopback_host_or_ip(&lower_host) {
            if !LoopbackPreviewProxy::is_valid_flat_localhost(&lower_host) {
                return Err(WebviewError::PreviewProxyRequired(url.to_owned()));
            }
            let Some(ref proxy) = self.preview_proxy else {
                return Err(WebviewError::PreviewProxyRequired(url.to_owned()));
            };
            let routes = proxy
                .list_routes(now_ns)
                .map_err(|e| WebviewError::Storage(e.to_string()))?;
            let registered = routes
                .iter()
                .any(|r| r.loopback_host.eq_ignore_ascii_case(&lower_host));
            if !registered {
                return Err(WebviewError::PreviewProxyRequired(url.to_owned()));
            }
            return Ok(origin);
        }

        if policy.preview_proxy_only {
            return Err(WebviewError::PreviewProxyRequired(url.to_owned()));
        }

        if resolved_ips.len() > crate::preview::MAX_RESOLVED_IPS {
            return Err(WebviewError::SsrfDenied {
                target: url.to_owned(),
                rule: format!(
                    "resolved_ips_exceeded_max_{}",
                    crate::preview::MAX_RESOLVED_IPS
                ),
            });
        }
        let req = LinkPreviewRequest {
            url: url.to_owned(),
            resolved_ips: resolved_ips.to_vec(),
            egress_tier: self.egress_tier,
            allow_lan_rfc1918: self.allow_lan_rfc1918,
            redirect_hops: Vec::new(),
        };
        let _pinned = validate_link_preview_request(&req, self.preview_proxy.as_deref(), now_ns)?;
        Ok(origin)
    }

    /// Registers or updates an isolated profile.
    pub fn open_profile_sync(&self, policy: WebviewPolicy) -> Result<(), WebviewError> {
        Self::validate_policy(&policy)?;
        let mut profiles = self.lock_profiles()?;
        let key = policy.profile.as_str().to_owned();
        if let Some(existing) = profiles.get_mut(&key) {
            existing.policy = policy;
        } else {
            if profiles.len() >= MAX_WEBVIEW_PROFILES {
                return Err(WebviewError::Storage(format!(
                    "webview profile limit reached ({MAX_WEBVIEW_PROFILES})"
                )));
            }
            profiles.insert(
                key,
                ProfileState {
                    policy,
                    frame_epoch: 1,
                    last_nav_ns: None,
                    active_url: None,
                    active_origin: None,
                    cookies: BTreeMap::new(),
                    storage: BTreeMap::new(),
                    elements: Vec::new(),
                },
            );
        }
        Ok(())
    }

    /// Navigates `profile` to `url`, validates `PreviewProxy`/SSRF rules, increments `frame_epoch`,
    /// and binds new `@e1..@eN` elements to the new epoch.
    pub fn navigate(
        &self,
        profile: &BrowserProfileId,
        url: &str,
        resolved_ips: &[IpAddr],
        elements: &[FrameElementSpec],
        now_ns: i64,
    ) -> Result<u64, WebviewError> {
        let mut profiles = self.lock_profiles()?;
        let state = profiles
            .get_mut(profile.as_str())
            .ok_or_else(|| WebviewError::ProfileNotFound(profile.as_str().to_owned()))?;
        let origin = self.validate_navigation_url(&state.policy, url, resolved_ips, now_ns)?;
        state.frame_epoch = state.frame_epoch.saturating_add(1);
        let epoch = state.frame_epoch;
        state.last_nav_ns = Some(now_ns);
        state.active_url = Some(url.to_owned());
        state.active_origin = Some(origin);
        state.elements = elements
            .iter()
            .take(MAX_SNAPSHOT_REFS)
            .enumerate()
            .map(|(i, spec)| ElementRef {
                handle: format!("@e{}", i + 1),
                frame_epoch: epoch,
                role: sanitize_label(&spec.role, 64),
                accessible_name: sanitize_label(&spec.accessible_name, MAX_ACCESSIBLE_NAME_BYTES),
            })
            .collect();
        Ok(epoch)
    }

    /// Sets one profile-local cookie without leaking to any other profile.
    pub fn set_cookie(
        &self,
        profile: &BrowserProfileId,
        name: &str,
        value: &str,
    ) -> Result<(), WebviewError> {
        if name.is_empty()
            || name.len() > MAX_PROFILE_KV_BYTES
            || value.len() > MAX_PROFILE_KV_BYTES
            || name.chars().any(|c| {
                c.is_control()
                    || c.is_whitespace()
                    || crate::is_bidi_override(c)
                    || matches!(c, ';' | '=')
            })
            || value
                .chars()
                .any(|c| c.is_control() || crate::is_bidi_override(c))
        {
            return Err(WebviewError::Storage(format!(
                "cookie name/value must be <= {MAX_PROFILE_KV_BYTES} bytes without control, BiDi, or delimiter chars"
            )));
        }
        let mut profiles = self.lock_profiles()?;
        let state = profiles
            .get_mut(profile.as_str())
            .ok_or_else(|| WebviewError::ProfileNotFound(profile.as_str().to_owned()))?;
        if !state.cookies.contains_key(name) && state.cookies.len() >= MAX_PROFILE_KV_ENTRIES {
            return Err(WebviewError::Storage(format!(
                "profile cookie limit reached ({MAX_PROFILE_KV_ENTRIES})"
            )));
        }
        state.cookies.insert(name.to_owned(), value.to_owned());
        Ok(())
    }

    /// Reads one profile-local cookie.
    pub fn get_cookie(
        &self,
        profile: &BrowserProfileId,
        name: &str,
    ) -> Result<Option<String>, WebviewError> {
        let profiles = self.lock_profiles()?;
        let state = profiles
            .get(profile.as_str())
            .ok_or_else(|| WebviewError::ProfileNotFound(profile.as_str().to_owned()))?;
        Ok(state.cookies.get(name).cloned())
    }

    /// Sets one profile-local storage entry without leaking to any other profile.
    pub fn set_storage(
        &self,
        profile: &BrowserProfileId,
        key: &str,
        value: &str,
    ) -> Result<(), WebviewError> {
        if key.is_empty()
            || key.len() > MAX_PROFILE_KV_BYTES
            || value.len() > MAX_PROFILE_KV_BYTES
            || key
                .chars()
                .any(|c| c.is_control() || crate::is_bidi_override(c))
            || value
                .chars()
                .any(|c| c.is_control() || crate::is_bidi_override(c))
        {
            return Err(WebviewError::Storage(format!(
                "storage key/value must be <= {MAX_PROFILE_KV_BYTES} bytes without control or BiDi chars"
            )));
        }
        let mut profiles = self.lock_profiles()?;
        let state = profiles
            .get_mut(profile.as_str())
            .ok_or_else(|| WebviewError::ProfileNotFound(profile.as_str().to_owned()))?;
        if !state.storage.contains_key(key) && state.storage.len() >= MAX_PROFILE_KV_ENTRIES {
            return Err(WebviewError::Storage(format!(
                "profile storage limit reached ({MAX_PROFILE_KV_ENTRIES})"
            )));
        }
        state.storage.insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    /// Reads one profile-local storage entry.
    pub fn get_storage(
        &self,
        profile: &BrowserProfileId,
        key: &str,
    ) -> Result<Option<String>, WebviewError> {
        let profiles = self.lock_profiles()?;
        let state = profiles
            .get(profile.as_str())
            .ok_or_else(|| WebviewError::ProfileNotFound(profile.as_str().to_owned()))?;
        Ok(state.storage.get(key).cloned())
    }

    /// Returns the current monotonic `frame_epoch` for `profile`.
    pub fn frame_epoch(&self, profile: &BrowserProfileId) -> Result<u64, WebviewError> {
        let profiles = self.lock_profiles()?;
        let state = profiles
            .get(profile.as_str())
            .ok_or_else(|| WebviewError::ProfileNotFound(profile.as_str().to_owned()))?;
        Ok(state.frame_epoch)
    }

    /// Snapshots bounded `@eN` accessibility references for `profile`.
    pub fn snapshot_refs_sync(
        &self,
        profile: &BrowserProfileId,
        max_tokens: u32,
    ) -> Result<Vec<ElementRef>, WebviewError> {
        let profiles = self.lock_profiles()?;
        let state = profiles
            .get(profile.as_str())
            .ok_or_else(|| WebviewError::ProfileNotFound(profile.as_str().to_owned()))?;
        let budget = usize::try_from(max_tokens).unwrap_or(MAX_SNAPSHOT_REFS);
        let max_items = (budget / 8).clamp(1, MAX_SNAPSHOT_REFS);
        Ok(state.elements.iter().take(max_items).cloned().collect())
    }

    /// Validates `frame_epoch`, `@eN` handle, and cross-origin/upload approval gates before acting.
    pub fn invoke_ref_sync(
        &self,
        profile: &BrowserProfileId,
        target: &ElementRef,
        action_json: &str,
    ) -> Result<String, WebviewError> {
        let _idx = parse_element_handle_index(&target.handle)?;
        if action_json.len() > MAX_IPC_FRAME_BYTES {
            return Err(WebviewError::Ipc(format!(
                "action JSON exceeds {MAX_IPC_FRAME_BYTES} bytes"
            )));
        }
        let action: WebviewAction = serde_json::from_str(action_json)
            .map_err(|e| WebviewError::Ipc(format!("invalid webview action JSON: {e}")))?;

        let profiles = self.lock_profiles()?;
        let state = profiles
            .get(profile.as_str())
            .ok_or_else(|| WebviewError::ProfileNotFound(profile.as_str().to_owned()))?;

        if target.frame_epoch != state.frame_epoch {
            return Err(WebviewError::StaleElementEpoch {
                expected: state.frame_epoch,
                got: target.frame_epoch,
            });
        }
        if !state.elements.iter().any(|e| e.handle == target.handle) {
            return Err(WebviewError::ElementNotFound(target.handle.clone()));
        }

        match action {
            WebviewAction::Click => Ok(format!("clicked {}@{}", target.handle, target.frame_epoch)),
            WebviewAction::TypeText { text } => {
                let sanitized = sanitize_label(&text, MAX_ACCESSIBLE_NAME_BYTES);
                Ok(format!(
                    "typed {} bytes into {}@{}",
                    sanitized.len(),
                    target.handle,
                    target.frame_epoch
                ))
            }
            WebviewAction::SubmitForm {
                target_origin,
                user_approved,
            } => {
                let normalized_target = extract_url_origin(&target_origin)?;
                let same_origin = state
                    .active_origin
                    .as_deref()
                    .is_some_and(|active| active.eq_ignore_ascii_case(&normalized_target));
                if !same_origin && !user_approved {
                    return Err(WebviewError::ApprovalRequired(format!(
                        "cross-origin form submit to {normalized_target}"
                    )));
                }
                Ok(format!(
                    "submitted {} to {normalized_target}",
                    target.handle
                ))
            }
            WebviewAction::FileUpload {
                file_name,
                target_origin,
                user_approved,
            } => {
                if file_name.is_empty()
                    || file_name.len() > 255
                    || file_name == "."
                    || file_name.trim() != file_name
                    || file_name.contains('/')
                    || file_name.contains('\\')
                    || file_name.contains("..")
                    || file_name
                        .chars()
                        .any(|c| c.is_control() || crate::is_invisible_format(c))
                {
                    return Err(WebviewError::Ipc(
                        "invalid file_name for FileUpload".to_owned(),
                    ));
                }
                let normalized_target = extract_url_origin(&target_origin)?;
                if !user_approved {
                    return Err(WebviewError::ApprovalRequired(format!(
                        "file upload '{file_name}' to {normalized_target}"
                    )));
                }
                Ok(format!(
                    "uploaded {} bytes name via {}",
                    file_name.len(),
                    target.handle
                ))
            }
            WebviewAction::Navigate { url } => {
                let _ = extract_url_origin(&url)?;
                let host = extract_url_host(&url)?;
                let lower_host = host.trim_end_matches('.').to_ascii_lowercase();
                let is_local =
                    lower_host.ends_with(".localhost") || is_loopback_host_or_ip(&lower_host);
                if is_local {
                    if !LoopbackPreviewProxy::is_valid_flat_localhost(&lower_host) {
                        return Err(WebviewError::PreviewProxyRequired(url));
                    }
                    let Some(ref proxy) = self.preview_proxy else {
                        return Err(WebviewError::PreviewProxyRequired(url));
                    };
                    let routes = proxy
                        .list_routes(state.last_nav_ns.unwrap_or(0))
                        .map_err(|e| WebviewError::Storage(e.to_string()))?;
                    if !routes
                        .iter()
                        .any(|r| r.loopback_host.eq_ignore_ascii_case(&lower_host))
                    {
                        return Err(WebviewError::PreviewProxyRequired(url));
                    }
                    return Ok(format!("navigate requested via {}", target.handle));
                }
                if state.policy.preview_proxy_only {
                    return Err(WebviewError::PreviewProxyRequired(url));
                }
                if self.egress_tier == EgressTier::AirgapLocal {
                    return Err(WebviewError::SsrfDenied {
                        target: url,
                        rule: "airgap_local_denied".to_owned(),
                    });
                }
                if let Ok(literal_ip) = lower_host.parse::<IpAddr>() {
                    srx_sandbox::check_ip_allowed(
                        literal_ip,
                        self.egress_tier,
                        self.allow_lan_rfc1918,
                    )
                    .map_err(|e| WebviewError::SsrfDenied {
                        target: literal_ip.to_string(),
                        rule: e.to_string(),
                    })?;
                }
                Ok(format!("navigate requested via {}", target.handle))
            }
        }
    }
}

#[async_trait]
impl WebviewHost for IsolatedWebviewEngine {
    async fn open_profile(&self, policy: WebviewPolicy) -> Result<(), SurfaceError> {
        self.open_profile_sync(policy).map_err(SurfaceError::from)
    }

    async fn snapshot_refs(
        &self,
        profile: &BrowserProfileId,
        max_tokens: u32,
    ) -> Result<Vec<ElementRef>, SurfaceError> {
        self.snapshot_refs_sync(profile, max_tokens)
            .map_err(SurfaceError::from)
    }

    async fn invoke_ref(
        &self,
        profile: &BrowserProfileId,
        target: &ElementRef,
        action_json: &str,
    ) -> Result<(), SurfaceError> {
        let _ = self
            .invoke_ref_sync(profile, target, action_json)
            .map_err(SurfaceError::from)?;
        Ok(())
    }
}
