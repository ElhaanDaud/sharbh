//! Core `srx-agent` traits, zero-dependency seams, and canonical identity types.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use srx_kernel::ConfigLayer;
use srx_policy::PolicyVerdict;
use srx_proto::{
    ActionRisk, ApprovalReceipt, ChangeId, ContentDigest, IdempotencyKey, ReportDraft, SessionId,
    Sha256Digest, TrustRank,
};
use std::fmt;
use thiserror::Error;

pub use srx_llm::{AccountHandle, BlobDigest, CacheRetention};

/// Redacted log wrapper around `srx_proto::SessionId`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RedactedSessionId(pub SessionId);

impl fmt::Debug for RedactedSessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SessionId([redacted-16b])")
    }
}

/// Turn admission mode for operator messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InboxMode {
    Steer,
    Queue,
}

/// Token budget for system prompt assembly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PromptBudget {
    Minimal,
    Full,
}

/// Execution tier for native and optional BYO CLI agents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ByoExecutionTier {
    NativeCedar,
    ByoProxyInjected,
    ByoOAuthEscrow,
}

/// Signal source that authorizes a [`FencedSessionPivot`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PivotSource {
    Hook,
    Osc7501Fallback,
}

/// Fallback window (`120 s`) before `OSC 7501` idle detection authorizes a pivot.
pub const OSC7501_FALLBACK_WINDOW_MS: u64 = 120_000;

/// Fenced pivot record that moves between Chat-UI and interactive `srx-pty --resume`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FencedSessionPivot {
    pub provider_session_id: String,
    pub tier: ByoExecutionTier,
    pub source: PivotSource,
    pub idle_fence_confirmed: bool,
    pub elapsed_since_output_ms: u64,
}

impl FencedSessionPivot {
    /// Checks whether the session may pivot safely at a turn boundary.
    pub fn can_pivot(&self) -> bool {
        if !self.idle_fence_confirmed || self.provider_session_id.trim().is_empty() {
            return false;
        }
        match self.source {
            PivotSource::Hook => true,
            PivotSource::Osc7501Fallback => {
                self.elapsed_since_output_ms >= OSC7501_FALLBACK_WINDOW_MS
            }
        }
    }
}

/// Three-value tool response aligned with lossless CAS compaction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolResult {
    pub output_summary: String,
    pub cas_hash: Option<BlobDigest>,
    pub raw_byte_len: u64,
    pub trust_rank: TrustRank,
    pub metadata_json: String,
}

/// Delta-only disk-backed browser snapshot handle (`W-07`, `V-AGT-09`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowserSnapshotRef {
    pub snapshot_id: ContentDigest,
    pub delta_from: Option<ContentDigest>,
    pub element_refs_digest: ContentDigest,
    pub inline_token_cap: u32,
}

impl BrowserSnapshotRef {
    pub const DEFAULT_INLINE_TOKEN_CAP: u32 = 1500;
}

/// Four-mode scope rule for `AGENTS.md` and `.srx/rules/*.md` (`U-02`, `V-AGT-10`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum RuleApplyMode {
    AlwaysApply,
    GlobMatch { globs: Vec<String> },
    Relevance,
    Manual,
}

/// Per-mode and per-session MCP server allowlist (`U-05`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpScopePolicy {
    pub session_id: SessionId,
    pub mode: String,
    pub allowed_servers: Vec<String>,
    pub config_layer: ConfigLayer,
}

/// Compact tool stub for lazy discovery (`50-100` tokens).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolStub {
    pub name: String,
    pub summary_stub: String,
    pub schema_digest: BlobDigest,
}

/// Deterministic invariant snapshot captured before compaction (`U-06`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreCompressSnapshot {
    pub session_id: SessionId,
    pub snapshot_digest: ContentDigest,
    pub invariants: Vec<String>,
    pub open_task_ids: Vec<String>,
    pub captured_ns: i64,
}

/// Outbound `ACP` event that separates stable `v1` calls from draft `v2` extensions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum AcpEvent {
    V1TextDelta {
        seq: u64,
        text: String,
    },
    V1DiffPreview {
        seq: u64,
        change_id: ChangeId,
        unified_diff: String,
    },
    V2PlanUpdate {
        seq: u64,
        dag_json: String,
    },
    V2SubagentState {
        seq: u64,
        child_session: SessionId,
        state: String,
    },
}

/// Supported account providers that switch opaque handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AccountProvider {
    Claude,
    Codex,
    OpenCode,
    Agy,
    Devin,
    CursorApiKey,
    GrokApiKey,
}

/// Snapshot that tracks rate limits and quotas from response headers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuotaWindow {
    pub provider_id: String,
    pub remaining_requests: Option<u64>,
    pub remaining_tokens: Option<u64>,
    pub reset_credits: Option<u64>,
    pub reset_at_ns: i64,
}

/// Supported git forge ecosystems (`V-AGT-23`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ForgeKind {
    GitHub,
    GitLab,
    BitbucketCloud,
    AzureDevOps,
    Gitea,
}

/// Summary of one pull request returned by a [`ForgeProvider`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestSummary {
    pub number: u64,
    pub title: String,
    pub head_ref: String,
    pub base_ref: String,
    pub state: String,
}

/// Summary of one open issue returned by a [`ForgeProvider`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IssueSummary {
    pub number: u64,
    pub title: String,
    pub state: String,
    pub url: String,
}

/// Result when a [`ForgeProvider`] creates one issue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatedIssue {
    pub number: u64,
    pub url: String,
}

/// Typed errors emitted by `srx-agent`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum AgentError {
    #[error("stale hash anchor at line {line}")]
    StaleAnchor { line: u32 },
    #[error("policy denied action: {reason}")]
    PolicyDenied { reason: String },
    #[error("cas blob not found")]
    CasNotFound,
    #[error("prompt budget exceeded: {tokens} tokens")]
    PromptBudgetExceeded { tokens: u32 },
    #[error("compaction spiral limit reached: {count}")]
    CompactionSpiral { count: u8 },
    #[error("goal loop halted: {reason}")]
    GoalHalted { reason: String },
    #[error("loop thrash detected: {reason}")]
    LoopThrash { reason: String },
    #[error("foreign origin redirect blocked: {target}")]
    OriginMismatch { target: String },
    #[error("digest mismatch for report confirmation")]
    DigestMismatch,
    #[error("secret detected in outbound payload")]
    SecretBlocked,
    #[error("checkpoint not found for turn {turn_id}")]
    CheckpointNotFound { turn_id: u64 },
}

/// Zero-dependency seam for tool execution backends (`design/roadmap.md` Section 3.3).
#[async_trait]
pub trait ToolProvider: Send + Sync + 'static {
    async fn execute(&self, tool_name: &str, args_json: &str) -> Result<ToolResult, AgentError>;
}

/// Zero-dependency seam for repository inspection backends.
#[async_trait]
pub trait RepoInspector: Send + Sync + 'static {
    async fn read_head_file(&self, rel_path: &str) -> Result<Option<String>, AgentError>;
}

/// Zero-dependency seam for read-only issue trackers.
#[async_trait]
pub trait IssueTrackerProvider: Send + Sync + 'static {
    async fn search_issues(&self, query: &str, limit: u16)
    -> Result<Vec<IssueSummary>, AgentError>;
}

/// Zero-dependency seam that keeps `srx-onnx` and `ort` out of `srx-agent`.
#[async_trait]
pub trait OnnxProvider: Send + Sync + 'static {
    async fn embed(&self, text: &str) -> Result<Vec<f32>, AgentError>;
}

/// Lossless byte-span reader exposed to the agent loop.
#[async_trait]
pub trait CasStore: Send + Sync + 'static {
    async fn put(&self, bytes: &[u8]) -> Result<BlobDigest, AgentError>;
    async fn read_cas_span(
        &self,
        hash: BlobDigest,
        offset: u64,
        len: u32,
    ) -> Result<Vec<u8>, AgentError>;
}

/// Deterministic pre-compaction lifecycle hook (`U-06`).
#[async_trait]
pub trait PreCompressHook: Send + Sync + 'static {
    async fn snapshot_before_compress(
        &self,
        session_id: SessionId,
        invariants: Vec<String>,
        open_task_ids: Vec<String>,
    ) -> Result<PreCompressSnapshot, AgentError>;
}

#[async_trait]
impl PreCompressHook for std::sync::Arc<dyn PreCompressHook> {
    async fn snapshot_before_compress(
        &self,
        session_id: SessionId,
        invariants: Vec<String>,
        open_task_ids: Vec<String>,
    ) -> Result<PreCompressSnapshot, AgentError> {
        (**self)
            .snapshot_before_compress(session_id, invariants, open_task_ids)
            .await
    }
}

/// Default deterministic [`PreCompressHook`] that hashes JCS-encoded invariants and open tasks.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultPreCompressHook;

#[async_trait]
impl PreCompressHook for DefaultPreCompressHook {
    async fn snapshot_before_compress(
        &self,
        session_id: SessionId,
        invariants: Vec<String>,
        open_task_ids: Vec<String>,
    ) -> Result<PreCompressSnapshot, AgentError> {
        let jcs = srx_kernel::to_jcs(&serde_json::json!({
            "session_id": session_id,
            "invariants": invariants,
            "open_task_ids": open_task_ids,
        }))
        .map_err(|e| AgentError::PolicyDenied {
            reason: format!("pre-compress jcs failed: {e}"),
        })?;
        let snapshot_digest = crate::sha256_blob(jcs.as_bytes()).0;
        let captured_ns = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
            .unwrap_or(0);
        Ok(PreCompressSnapshot {
            session_id,
            snapshot_digest,
            invariants,
            open_task_ids,
            captured_ns,
        })
    }
}

/// Sandboxed command execution boundary for built-in workspace tools.
pub trait CommandRunner: Send + Sync + 'static {
    /// Executes `program` with `args` inside `cwd` under the requested sandbox and egress tier.
    #[allow(clippy::too_many_arguments)]
    fn run(
        &self,
        program: &str,
        args: &[String],
        cwd: &std::path::Path,
        sandbox: srx_proto::SandboxTier,
        egress: srx_proto::EgressTier,
        max_output_bytes: usize,
        timeout: std::time::Duration,
    ) -> Result<String, String>;
}

/// Isolation trait that wraps `srx-mcp` behind `AgentPolicyGate` (`U-05`).
#[async_trait]
pub trait McpBridge: Send + Sync + 'static {
    async fn list_tool_stubs(&self, server_id: &str) -> Result<Vec<ToolStub>, AgentError>;
    async fn mcp_search(
        &self,
        scope: &McpScopePolicy,
        query: &str,
        limit: usize,
        policy_applied: bool,
    ) -> Result<Vec<ToolStub>, AgentError>;
    async fn list_prompts(
        &self,
        scope: &McpScopePolicy,
        server_id: &str,
        policy_applied: bool,
    ) -> Result<Vec<ToolStub>, AgentError>;
    async fn read_resource(
        &self,
        scope: &McpScopePolicy,
        server_id: &str,
        uri: &str,
        policy_applied: bool,
    ) -> Result<ToolResult, AgentError>;
    async fn call_tool(
        &self,
        server_id: &str,
        tool_name: &str,
        args_json: &str,
        policy_applied: bool,
    ) -> Result<ToolResult, AgentError>;
}

/// Outbound contract that speaks `ACP v1` core and isolated `v2` extensions.
#[async_trait]
pub trait AcpClient: Send + Sync + 'static {
    async fn emit_update(&self, session: SessionId, event: AcpEvent) -> Result<(), AgentError>;
    async fn request_approval(
        &self,
        session: SessionId,
        risk: ActionRisk,
        summary: String,
    ) -> Result<PolicyVerdict, AgentError>;
}

/// Opaque account handle store (zero plaintext secret reads).
#[async_trait]
pub trait AccountProfileStore: Send + Sync + 'static {
    async fn list_handles(
        &self,
        provider: AccountProvider,
    ) -> Result<Vec<AccountHandle>, AgentError>;
    async fn activate_handle(
        &self,
        provider: AccountProvider,
        handle: &AccountHandle,
    ) -> Result<(), AgentError>;
}

/// Rate-limit header tracker.
pub trait QuotaTracker: Send + Sync {
    fn record_headers(&self, provider_id: &str, headers: &[(String, String)], now_ns: i64);
    fn snapshot(&self, provider_id: &str) -> Option<QuotaWindow>;
}

/// Unified five-forge interface invoked strictly through host `srx-proxy`.
#[async_trait]
pub trait ForgeProvider: Send + Sync + 'static {
    async fn negotiate_version(
        &self,
        policy: &crate::ForgeOriginPolicy,
    ) -> Result<String, AgentError>;
    async fn fetch_pull_request(
        &self,
        repo: &str,
        number: u64,
    ) -> Result<PullRequestSummary, AgentError>;
    async fn merge_stack_through(
        &self,
        stack_id: &str,
        receipt: &ApprovalReceipt,
    ) -> Result<(), AgentError>;
    async fn search_open_issues(
        &self,
        repo: &str,
        query: &str,
        limit: u16,
    ) -> Result<Vec<IssueSummary>, AgentError>;
    async fn create_issue(
        &self,
        repo: &str,
        draft: &ReportDraft,
        confirmed_sha256: &Sha256Digest,
    ) -> Result<CreatedIssue, AgentError>;
}

/// Journal entry state for crash-safe tool reconciliation (`V-AGT-20`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolExecState {
    Dispatched,
    Completed { digest: ContentDigest },
    Reconciled { note: String },
}

/// One row inside [`crate::ToolExecJournal`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolExecRecord {
    pub idempotency_key: IdempotencyKey,
    pub tool_name: String,
    pub state: ToolExecState,
}

/// Closed `6 + 2` role identifiers for functional swarms (`Observer` and `Council` default off).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SwarmRoleId {
    Coordinator,
    Planner,
    Explorer,
    Builder,
    Verifier,
    Reviewer,
    Observer,
    Council,
}

/// Descriptor for one built-in or opt-in functional swarm role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwarmRoleDescriptor {
    pub id: SwarmRoleId,
    pub name: &'static str,
    pub summary: &'static str,
    pub opt_in: bool,
    pub read_only: bool,
    pub enabled: bool,
}

/// Registry that holds the 6 built-in functional roles and 2 disabled-by-default opt-ins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwarmRoleRegistry {
    roles: Vec<SwarmRoleDescriptor>,
}

impl Default for SwarmRoleRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl SwarmRoleRegistry {
    /// Creates the default registry with 6 built-in roles enabled and opt-ins disabled.
    pub fn new() -> Self {
        Self::with_toggles(false, false)
    }

    /// Creates a registry that applies `UserGlobalSwarmConfig` opt-in toggles.
    pub fn with_toggles(observer: bool, council: bool) -> Self {
        let roles = vec![
            SwarmRoleDescriptor {
                id: SwarmRoleId::Coordinator,
                name: "Coordinator",
                summary: "Sequences tasks, budgets, and human approval gates.",
                opt_in: false,
                read_only: false,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Planner,
                name: "Planner",
                summary: "Produces read-only PlanProposalBatch DAGs.",
                opt_in: false,
                read_only: true,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Explorer,
                name: "Explorer",
                summary: "Gathers bounded local or public scout briefs.",
                opt_in: false,
                read_only: true,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Builder,
                name: "Builder",
                summary: "Applies isolated worktree edits within assigned globs.",
                opt_in: false,
                read_only: false,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Verifier,
                name: "Verifier",
                summary: "Runs deterministic build, test, and negative-detector checks.",
                opt_in: false,
                read_only: true,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Reviewer,
                name: "Reviewer",
                summary: "Performs blind cold audit against sanitized briefs and diffs.",
                opt_in: false,
                read_only: true,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Observer,
                name: "Observer",
                summary: "Optional read-only telemetry watcher (disabled by default).",
                opt_in: true,
                read_only: true,
                enabled: observer,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Council,
                name: "Council",
                summary: "Optional bounded multi-round critique (v0.2.0, disabled by default).",
                opt_in: true,
                read_only: true,
                enabled: council,
            },
        ];
        Self { roles }
    }

    /// Returns all currently enabled roles.
    pub fn active_roles(&self) -> Vec<&SwarmRoleDescriptor> {
        self.roles.iter().filter(|r| r.enabled).collect()
    }

    /// Returns extra Zone 0 token cost contributed by enabled opt-in roles (`0` when disabled).
    pub fn zone0_role_tokens(&self) -> u32 {
        self.roles
            .iter()
            .filter(|r| r.opt_in && r.enabled)
            .map(|r| crate::approx_tokens(r.name) + crate::approx_tokens(r.summary))
            .sum()
    }

    /// Looks up one role descriptor by identifier.
    pub fn get(&self, id: SwarmRoleId) -> Option<&SwarmRoleDescriptor> {
        self.roles.iter().find(|r| r.id == id)
    }
}

/// Mirror completeness state returned over IPC from `0F` `srx-index` (`0x0800..=0x08FF`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MapCompleteness {
    Complete,
    Partial,
    Stale,
}

/// IPC request envelope sent to `srx-index` with no link to `srx-index` or `tree-sitter`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapQueryRequest {
    pub rpc_kind: u16,
    pub query: String,
    pub symbol: Option<String>,
    pub max_depth: u8,
}

impl MapQueryRequest {
    /// Constructs a canonical read-only `/map` query for `INDEX_RANGE_START` (`0x0800`).
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            rpc_kind: srx_proto::rpc_kind::INDEX_RANGE_START,
            query: query.into(),
            symbol: None,
            max_depth: 2,
        }
    }
}

/// Compact symbol node returned over the `MapProvider` IPC seam.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapNodeSummary {
    pub symbol_id: String,
    pub kind: String,
    pub file_id: String,
    pub line: u32,
}

/// IPC response returned by [`MapProvider`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapQueryResponse {
    pub completeness: MapCompleteness,
    pub nodes: Vec<MapNodeSummary>,
    pub edges: Vec<(String, String, String)>,
    pub cas_overflow: bool,
    pub offline_capable: bool,
}

/// Zero-dependency IPC seam to `0F` `srx-index` (`0x0800..=0x08FF`).
#[async_trait]
pub trait MapProvider: Send + Sync + 'static {
    async fn query_map(&self, req: &MapQueryRequest) -> Result<MapQueryResponse, AgentError>;
}
