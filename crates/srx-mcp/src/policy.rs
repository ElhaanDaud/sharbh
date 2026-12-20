//! Launcher guard, scope allowlists, schema pinning, `ui://` manifests, and single-hop policy routing.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_policy::{
    CedarPolicyEngine, LinearSecretMatcher, PolicyContext, PolicyEngine, PolicyRequest,
    PolicyVerdict, SecretMatcher,
};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, ConfigLayer, ContentDigest, EgressTier, SandboxTier,
    SessionId, SurfaceKind, TrustRank,
};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use thiserror::Error;

/// Maximum approximate token budget for a lazy tool stub.
pub const MAX_TOOL_STUB_TOKENS: usize = 100;

/// Typed errors emitted by `srx-mcp`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum McpError {
    #[error("unpinned launcher blocked: {reason}")]
    UnpinnedLauncher { reason: String },
    #[error("server {server_id} is outside session allowlist")]
    ServerOutOfScope { server_id: String },
    #[error("server {server_id} is not registered")]
    ServerNotFound { server_id: String },
    #[error("tool {tool_name} is not registered on server {server_id}")]
    ToolNotFound {
        server_id: String,
        tool_name: String,
    },
    #[error("resource {uri} is not registered on server {server_id}")]
    ResourceNotFound { server_id: String, uri: String },
    #[error("tool schema digest mismatch for {server_id}/{tool_name}")]
    SchemaDigestMismatch {
        server_id: String,
        tool_name: String,
    },
    #[error("policy denied MCP call: {reason}")]
    PolicyDenied { reason: String },
    #[error("invalid ui manifest: {reason}")]
    InvalidAppManifest { reason: String },
    #[error("tool stub exceeds {max_tokens} token cap: {actual_tokens}")]
    StubTooLarge {
        max_tokens: usize,
        actual_tokens: usize,
    },
    #[error("MCP transport failed: {detail}")]
    TransportFailed { detail: String },
}

/// Pinned stdio MCP server launch specification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServerSpec {
    pub server_id: String,
    pub binary_path: String,
    pub expected_sha256: Option<ContentDigest>,
    pub args: Vec<String>,
    pub env_allowlist: Vec<String>,
}

/// Approximate whitespace-based token estimate used for stub budget checks.
fn estimate_tokens(text: &str) -> usize {
    let words = text.split_whitespace().count();
    let chars = text.chars().count().div_ceil(4);
    words.max(chars)
}

/// Computes the canonical SHA-256 `ContentDigest` of a tool schema payload.
pub fn compute_schema_digest(schema_json: &str) -> ContentDigest {
    let hash = Sha256::digest(schema_json.as_bytes());
    let mut out = [0u8; 32];
    out.copy_from_slice(&hash);
    ContentDigest(out)
}

/// Rejects unpinned launchers (`npx -y`, `uvx`, `pnpx`, `bunx`, `pipx`, shell wrappers, relative paths).
pub fn validate_launcher(spec: &McpServerSpec) -> Result<(), McpError> {
    let trimmed = spec.binary_path.trim();
    if trimmed.is_empty()
        || trimmed
            .chars()
            .any(|c| c == '\0' || c.is_whitespace() || c.is_control())
    {
        return Err(McpError::UnpinnedLauncher {
            reason: "binary path is empty or contains invalid characters".to_owned(),
        });
    }
    if trimmed.ends_with('/') || trimmed.ends_with('\\') {
        return Err(McpError::UnpinnedLauncher {
            reason: "binary path cannot end with a path separator".to_owned(),
        });
    }
    if trimmed.split(['/', '\\']).any(|seg| seg == "..") {
        return Err(McpError::UnpinnedLauncher {
            reason: "binary path cannot contain parent traversal segments".to_owned(),
        });
    }
    if spec.args.iter().any(|a| a.contains('\0')) {
        return Err(McpError::UnpinnedLauncher {
            reason: "launcher argument contains NUL".to_owned(),
        });
    }

    let path = Path::new(trimmed);
    let raw_base = trimmed
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(trimmed)
        .to_ascii_lowercase();
    let base = [".exe", ".cmd", ".bat", ".ps1", ".com"]
        .iter()
        .find_map(|ext| raw_base.strip_suffix(ext))
        .unwrap_or(raw_base.as_str());

    const BANNED_LAUNCHERS: &[&str] = &["npx", "uvx", "pnpx", "bunx", "pipx"];
    if BANNED_LAUNCHERS.contains(&base) {
        return Err(McpError::UnpinnedLauncher {
            reason: format!("launcher {base} is banned; use a pinned binary path"),
        });
    }

    const BANNED_SHELLS: &[&str] = &[
        "sh",
        "bash",
        "zsh",
        "dash",
        "ash",
        "ksh",
        "fish",
        "csh",
        "tcsh",
        "nu",
        "cmd",
        "powershell",
        "pwsh",
        "wscript",
        "cscript",
        "mshta",
    ];
    if BANNED_SHELLS.contains(&base) {
        return Err(McpError::UnpinnedLauncher {
            reason: format!("shell wrapper {base} is banned for MCP spawns"),
        });
    }

    let first_subcmd = spec
        .args
        .iter()
        .find(|a| !a.starts_with('-'))
        .map(|a| a.to_ascii_lowercase());
    let banned_subcmd = matches!(
        (base, first_subcmd.as_deref()),
        ("npm", Some("exec" | "x"))
            | ("pnpm", Some("dlx" | "exec"))
            | ("yarn", Some("dlx"))
            | ("bun", Some("x"))
    );
    if banned_subcmd {
        return Err(McpError::UnpinnedLauncher {
            reason: format!("package runner subcommand for {base} is banned"),
        });
    }

    let is_windows_abs = trimmed.len() >= 3
        && trimmed.as_bytes()[0].is_ascii_alphabetic()
        && trimmed.as_bytes()[1] == b':'
        && matches!(trimmed.as_bytes()[2], b'\\' | b'/');
    if !(path.is_absolute() || is_windows_abs) && spec.expected_sha256.is_none() {
        return Err(McpError::UnpinnedLauncher {
            reason: "relative command requires a CAS SHA-256 digest".to_owned(),
        });
    }

    Ok(())
}

/// Per-mode and per-session MCP server allowlist (`U-05`, `V-AGT-11`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpScopePolicy {
    pub session_id: SessionId,
    pub mode: String,
    pub allowed_servers: Vec<String>,
    pub config_layer: ConfigLayer,
}

impl McpScopePolicy {
    /// Returns `true` when `server_id` is in the session allowlist.
    pub fn allows_server(&self, server_id: &str) -> bool {
        self.allowed_servers.iter().any(|s| s == server_id)
    }
}

/// Compact tool stub returned during lazy discovery (`50-100` tokens).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolStub {
    pub name: String,
    pub summary_stub: String,
    pub schema_digest: ContentDigest,
}

/// Full tool registration stored inside `McpRouter`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpToolEntry {
    pub stub: ToolStub,
    pub schema_json: String,
    pub action_risk: ActionRisk,
}

/// Prompt entry exposed through `prompts/list`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpPromptEntry {
    pub name: String,
    pub description: String,
    pub schema_digest: ContentDigest,
}

/// Resource entry exposed through `resources/read`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpResourceEntry {
    pub uri: String,
    pub mime_type: String,
    pub body: String,
    pub trust_rank: TrustRank,
}

/// Manifest describing an interactive MCP App (`ui://`) with a structured TUI fallback.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpAppManifest {
    pub uri: String,
    pub title: String,
    pub tui_fallback: String,
    pub schema_digest: ContentDigest,
}

/// Validates an [`McpAppManifest`]: requires `ui://` scheme, title, and non-empty TUI fallback.
pub fn validate_app_manifest(manifest: &McpAppManifest) -> Result<(), McpError> {
    let Some(rest) = manifest.uri.strip_prefix("ui://") else {
        return Err(McpError::InvalidAppManifest {
            reason: "manifest URI must start with ui://".to_owned(),
        });
    };
    if rest.is_empty()
        || rest.starts_with('/')
        || rest
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '\\' | '@'))
        || rest.split('/').any(|seg| seg == "..")
    {
        return Err(McpError::InvalidAppManifest {
            reason: "manifest URI contains invalid host or path characters".to_owned(),
        });
    }
    if manifest.title.trim().is_empty() {
        return Err(McpError::InvalidAppManifest {
            reason: "manifest title is empty".to_owned(),
        });
    }
    if manifest.tui_fallback.trim().is_empty() {
        return Err(McpError::InvalidAppManifest {
            reason: "manifest requires structured tui_fallback text".to_owned(),
        });
    }
    Ok(())
}

/// Single-hop policy evaluation permit bound to a pinned tool schema digest (`V-AGT-14`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpPolicyPermit {
    pub server_id: String,
    pub tool_name: String,
    pub schema_digest: ContentDigest,
    pub verdict: PolicyVerdict,
}

/// Scrubbed output returned by an MCP tool or resource call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpToolOutput {
    pub content: String,
    pub trust_rank: TrustRank,
    pub redacted_secrets: u32,
    pub schema_digest: ContentDigest,
}

/// Transport seam for executing an already-authorized MCP tool call.
#[async_trait]
pub trait McpTransport: Send + Sync + 'static {
    /// Invokes `tool_name` on `server_id` after policy approval.
    async fn call(
        &self,
        server_id: &str,
        tool_name: &str,
        args_json: &str,
    ) -> Result<String, McpError>;
}

struct RegisteredServer {
    _spec: McpServerSpec,
    tools: BTreeMap<String, McpToolEntry>,
    prompts: Vec<McpPromptEntry>,
    resources: BTreeMap<String, McpResourceEntry>,
    apps: BTreeMap<String, McpAppManifest>,
}

/// Pure-Rust MCP registry and single-hop policy router.
pub struct McpRouter {
    servers: BTreeMap<String, RegisteredServer>,
    policy: Box<dyn PolicyEngine>,
    secrets: LinearSecretMatcher,
    policy_eval_count: AtomicU64,
    default_autonomy: AutonomyMode,
    default_sandbox: SandboxTier,
    default_egress: EgressTier,
    default_surface: SurfaceKind,
}

impl McpRouter {
    /// Creates a router backed by the baseline `CedarPolicyEngine` and `LinearSecretMatcher`.
    pub fn with_default_policy(receipt_verifying_key: [u8; 32]) -> Result<Self, McpError> {
        let engine =
            CedarPolicyEngine::new(receipt_verifying_key).map_err(|e| McpError::PolicyDenied {
                reason: format!("failed to load baseline policy: {e}"),
            })?;
        Ok(Self::new(Box::new(engine)))
    }

    /// Creates a router backed by a custom [`PolicyEngine`].
    pub fn new(policy: Box<dyn PolicyEngine>) -> Self {
        Self {
            servers: BTreeMap::new(),
            policy,
            secrets: LinearSecretMatcher::new(),
            policy_eval_count: AtomicU64::new(0),
            default_autonomy: AutonomyMode::PairXp,
            default_sandbox: SandboxTier::Tier2OsSandbox,
            default_egress: EgressTier::AirgapLocal,
            default_surface: SurfaceKind::Cli,
        }
    }

    /// Returns total single-hop policy evaluations performed by this router.
    pub fn policy_eval_count(&self) -> u64 {
        self.policy_eval_count.load(Ordering::SeqCst)
    }

    /// Registers a pinned MCP server after validating its launcher specification (`V-AGT-08`).
    pub fn register_server(&mut self, spec: McpServerSpec) -> Result<(), McpError> {
        validate_launcher(&spec)?;
        let id = spec.server_id.clone();
        self.servers.insert(
            id,
            RegisteredServer {
                _spec: spec,
                tools: BTreeMap::new(),
                prompts: Vec::new(),
                resources: BTreeMap::new(),
                apps: BTreeMap::new(),
            },
        );
        Ok(())
    }

    /// Registers a tool and verifies its stub token budget and schema digest.
    pub fn register_tool(
        &mut self,
        server_id: &str,
        name: impl Into<String>,
        summary_stub: impl Into<String>,
        schema_json: impl Into<String>,
        action_risk: ActionRisk,
    ) -> Result<ToolStub, McpError> {
        let server = self
            .servers
            .get_mut(server_id)
            .ok_or_else(|| McpError::ServerNotFound {
                server_id: server_id.to_owned(),
            })?;
        let name = name.into();
        let summary_stub = summary_stub.into();
        let schema_json = schema_json.into();
        let actual_tokens = estimate_tokens(&summary_stub);
        if actual_tokens > MAX_TOOL_STUB_TOKENS {
            return Err(McpError::StubTooLarge {
                max_tokens: MAX_TOOL_STUB_TOKENS,
                actual_tokens,
            });
        }
        let schema_digest = compute_schema_digest(&schema_json);
        let stub = ToolStub {
            name: name.clone(),
            summary_stub,
            schema_digest,
        };
        server.tools.insert(
            name,
            McpToolEntry {
                stub: stub.clone(),
                schema_json,
                action_risk,
            },
        );
        Ok(stub)
    }

    /// Registers a prompt entry on a registered server.
    pub fn register_prompt(
        &mut self,
        server_id: &str,
        prompt: McpPromptEntry,
    ) -> Result<(), McpError> {
        let server = self
            .servers
            .get_mut(server_id)
            .ok_or_else(|| McpError::ServerNotFound {
                server_id: server_id.to_owned(),
            })?;
        server.prompts.push(prompt);
        Ok(())
    }

    /// Registers a resource entry on a registered server.
    pub fn register_resource(
        &mut self,
        server_id: &str,
        resource: McpResourceEntry,
    ) -> Result<(), McpError> {
        let server = self
            .servers
            .get_mut(server_id)
            .ok_or_else(|| McpError::ServerNotFound {
                server_id: server_id.to_owned(),
            })?;
        server.resources.insert(resource.uri.clone(), resource);
        Ok(())
    }

    /// Registers an MCP App manifest after checking `ui://` and `tui_fallback`.
    pub fn register_app_manifest(
        &mut self,
        server_id: &str,
        manifest: McpAppManifest,
    ) -> Result<(), McpError> {
        validate_app_manifest(&manifest)?;
        let server = self
            .servers
            .get_mut(server_id)
            .ok_or_else(|| McpError::ServerNotFound {
                server_id: server_id.to_owned(),
            })?;
        server.apps.insert(manifest.uri.clone(), manifest);
        Ok(())
    }

    /// Searches tool stubs strictly across servers allowed by `scope` (`V-AGT-11`).
    pub fn mcp_search(
        &self,
        scope: &McpScopePolicy,
        query: &str,
        limit: usize,
    ) -> Result<Vec<(String, ToolStub)>, McpError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let needle = query.trim().to_ascii_lowercase();
        let mut hits = Vec::new();
        for server_id in &scope.allowed_servers {
            let Some(server) = self.servers.get(server_id) else {
                continue;
            };
            for entry in server.tools.values() {
                if needle.is_empty()
                    || entry.stub.name.to_ascii_lowercase().contains(&needle)
                    || entry
                        .stub
                        .summary_stub
                        .to_ascii_lowercase()
                        .contains(&needle)
                {
                    hits.push((server_id.clone(), entry.stub.clone()));
                    if hits.len() >= limit {
                        return Ok(hits);
                    }
                }
            }
        }
        Ok(hits)
    }

    /// Lists prompts from one in-scope server (`V-AGT-11`).
    pub fn list_prompts(
        &self,
        scope: &McpScopePolicy,
        server_id: &str,
    ) -> Result<Vec<McpPromptEntry>, McpError> {
        self.ensure_in_scope(scope, server_id)?;
        let server = self
            .servers
            .get(server_id)
            .ok_or_else(|| McpError::ServerNotFound {
                server_id: server_id.to_owned(),
            })?;
        Ok(server.prompts.clone())
    }

    /// Reads one resource from an in-scope server and scrubs secret tokens.
    pub fn read_resource(
        &self,
        scope: &McpScopePolicy,
        server_id: &str,
        uri: &str,
    ) -> Result<McpToolOutput, McpError> {
        self.ensure_in_scope(scope, server_id)?;
        let server = self
            .servers
            .get(server_id)
            .ok_or_else(|| McpError::ServerNotFound {
                server_id: server_id.to_owned(),
            })?;
        let resource = server
            .resources
            .get(uri)
            .ok_or_else(|| McpError::ResourceNotFound {
                server_id: server_id.to_owned(),
                uri: uri.to_owned(),
            })?;
        let (scrubbed, redacted_secrets) = self.secrets.redact(&resource.body);
        Ok(McpToolOutput {
            content: scrubbed,
            trust_rank: resource.trust_rank,
            redacted_secrets,
            schema_digest: compute_schema_digest(uri),
        })
    }

    /// Evaluates single-hop `Cedar` policy and pins the tool schema digest (`V-AGT-11`, `V-AGT-14`).
    pub fn authorize_tool_call(
        &self,
        scope: &McpScopePolicy,
        server_id: &str,
        tool_name: &str,
        expected_digest: ContentDigest,
        human_approved: bool,
        now_ns: i64,
    ) -> Result<McpPolicyPermit, McpError> {
        self.ensure_in_scope(scope, server_id)?;
        let server = self
            .servers
            .get(server_id)
            .ok_or_else(|| McpError::ServerNotFound {
                server_id: server_id.to_owned(),
            })?;
        let entry = server
            .tools
            .get(tool_name)
            .ok_or_else(|| McpError::ToolNotFound {
                server_id: server_id.to_owned(),
                tool_name: tool_name.to_owned(),
            })?;
        let actual_digest = compute_schema_digest(&entry.schema_json);
        if actual_digest != expected_digest || entry.stub.schema_digest != expected_digest {
            return Err(McpError::SchemaDigestMismatch {
                server_id: server_id.to_owned(),
                tool_name: tool_name.to_owned(),
            });
        }

        let agent_mode = match scope.mode.trim().to_ascii_lowercase().as_str() {
            "build" => AgentMode::Build,
            "general" => AgentMode::General,
            "explore" => AgentMode::Explore,
            _ => AgentMode::Plan,
        };
        if matches!(agent_mode, AgentMode::Plan | AgentMode::Explore)
            && entry.action_risk != ActionRisk::ReadOnly
        {
            return Err(McpError::PolicyDenied {
                reason: "read-only agent mode forbids mutating MCP tool".to_owned(),
            });
        }

        let req = PolicyRequest {
            principal_type: "Agent".to_owned(),
            principal_id: hex_session(&scope.session_id),
            action: "CallMcp".to_owned(),
            resource_type: "Tool".to_owned(),
            resource_id: format!("{server_id}:{tool_name}"),
            context: PolicyContext {
                session_id: scope.session_id,
                autonomy_mode: self.default_autonomy,
                sandbox_tier: self.default_sandbox,
                egress_tier: self.default_egress,
                agent_mode,
                tainted_by_untrusted_read: false,
                action_consumes_tainted_input: false,
                target_is_pinned_llm_provider: false,
                source_trust_rank: TrustRank::ToolOutput,
                action_risk: entry.action_risk,
                human_approved,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                has_verified_tier3_override: false,
                pinned_allowlist_match: true,
                room_shared: false,
                scrubbed_clean: true,
                surface_kind: self.default_surface,
                peer_role: "Operator".to_owned(),
                peer_verified: true,
                peer_revoked: false,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                expected_source_digest: Some(expected_digest),
                declassification: None,
            },
        };

        self.policy_eval_count.fetch_add(1, Ordering::SeqCst);
        let decision = self
            .policy
            .evaluate(&req, now_ns)
            .map_err(|e| McpError::PolicyDenied {
                reason: e.to_string(),
            })?;

        match &decision.verdict {
            PolicyVerdict::Permit => Ok(McpPolicyPermit {
                server_id: server_id.to_owned(),
                tool_name: tool_name.to_owned(),
                schema_digest: expected_digest,
                verdict: decision.verdict,
            }),
            other => Err(McpError::PolicyDenied {
                reason: format!("{other:?}"),
            }),
        }
    }

    /// Invokes a tool once using a verified [`McpPolicyPermit`] and scrubs output secrets.
    pub async fn call_tool<T: McpTransport>(
        &self,
        transport: &T,
        permit: &McpPolicyPermit,
        args_json: &str,
    ) -> Result<McpToolOutput, McpError> {
        if permit.verdict != PolicyVerdict::Permit {
            return Err(McpError::PolicyDenied {
                reason: "permit does not grant execution".to_owned(),
            });
        }
        let server =
            self.servers
                .get(&permit.server_id)
                .ok_or_else(|| McpError::ServerNotFound {
                    server_id: permit.server_id.clone(),
                })?;
        let entry = server
            .tools
            .get(&permit.tool_name)
            .ok_or_else(|| McpError::ToolNotFound {
                server_id: permit.server_id.clone(),
                tool_name: permit.tool_name.clone(),
            })?;
        if compute_schema_digest(&entry.schema_json) != permit.schema_digest {
            return Err(McpError::SchemaDigestMismatch {
                server_id: permit.server_id.clone(),
                tool_name: permit.tool_name.clone(),
            });
        }
        serde_json::from_str::<serde_json::Value>(args_json).map_err(|_| {
            McpError::TransportFailed {
                detail: "invalid JSON arguments".to_owned(),
            }
        })?;
        let raw = transport
            .call(&permit.server_id, &permit.tool_name, args_json)
            .await?;
        let (content, redacted_secrets) = self.secrets.redact(&raw);
        Ok(McpToolOutput {
            content,
            trust_rank: TrustRank::ToolOutput,
            redacted_secrets,
            schema_digest: permit.schema_digest,
        })
    }

    /// Lists registered `ui://` app manifests for an in-scope server.
    pub fn list_app_manifests(
        &self,
        scope: &McpScopePolicy,
        server_id: &str,
    ) -> Result<Vec<McpAppManifest>, McpError> {
        self.ensure_in_scope(scope, server_id)?;
        let server = self
            .servers
            .get(server_id)
            .ok_or_else(|| McpError::ServerNotFound {
                server_id: server_id.to_owned(),
            })?;
        Ok(server.apps.values().cloned().collect())
    }

    fn ensure_in_scope(&self, scope: &McpScopePolicy, server_id: &str) -> Result<(), McpError> {
        if !scope.allows_server(server_id) {
            return Err(McpError::ServerOutOfScope {
                server_id: server_id.to_owned(),
            });
        }
        Ok(())
    }
}

fn hex_session(session_id: &SessionId) -> String {
    let mut out = String::with_capacity(32);
    for b in session_id.0 {
        out.push_str(&format!("{b:02x}"));
    }
    out
}
