#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Event-sourced pure-Rust agent loop, CAS checkpoints, hash-anchored edits, and taint lanes.

pub mod cas;
pub mod contract;
pub mod edit;
pub mod goal;
#[cfg(unix)]
pub mod ipc;
pub mod loop_exec;
pub mod prompt;
pub mod runtime;
pub mod types;
pub mod usage;

pub use cas::{
    CheckpointLedger, DEFAULT_MAX_CAS_BYTES, FileTurnCheckpoint, MemoryCasStore, sha256_blob,
};
pub use contract::{ContractError, SrxContract, TOOL_ENVELOPE_DELIM, split_tool_envelope};
pub use edit::{
    EditFallbackMode, FreshAnchor, HashAnchorOutcome, HashAnchoredEdit, apply_hash_anchored_edit,
    compute_line_anchor, fresh_anchors,
};
pub use goal::{
    AgentSessionSnapshot, BtwOutcome, CompactionReport, GoalHaltReason, GoalRunOutcome,
    GoalStartRequest, MAX_FILE_HISTORY_DIGESTS, MAX_SNAPSHOT_FILE_BYTES, MAX_TOOL_CALLS_PER_TURN,
    ModeTransitionAuthority, ModeTransitionRecord, READ_ONLY_TOOLS,
    SESSION_SNAPSHOT_SCHEMA_VERSION, SteerHandle, TranscriptEntry, is_context_overflow_error,
};
#[cfg(unix)]
pub use ipc::{AgentIpcClient, default_worker_sock};
pub use loop_exec::{
    AgentLoopConfig, AgentLoopRunner, AgentRunOutcome, AgentToolCall, AgentTurnEvent,
    BuiltinWorkspaceTools, extract_tool_calls,
};
pub use prompt::{
    AssembledPrompt, BtwResponse, BtwRunner, CrossAgentDiscovery, DiscoveredProfile,
    InstructionPayload, MAX_INLINE_SKILL_STUBS, MAX_INLINE_SKILL_TOKENS, MINIMAL_HELLO_TAX_TOKENS,
    PromptAssembler, RuleLoader, ScopedRule, SkillStub, TaintLane, TaintTracker, approx_tokens,
    cached_secret_matcher,
};
#[cfg(unix)]
pub use runtime::dispatch_intent;
pub use runtime::{
    COUNCIL_COLD_AUDIT_RESERVE_PCT, COUNCIL_LOCAL_MAX_LENSES, COUNCIL_LOCAL_MAX_SEATS,
    COUNCIL_MAX_ROUNDS, CompactionGuard, CouncilConfig, CouncilFirewallOutcome, CouncilRuntime,
    CouncilSeatDraft, ForgeOriginPolicy, GoalLoopGuard, HyperplanOutcome, HyperplanRequest,
    HyperplanRuntime, InboxMessage, LoopThrashGuard, LoopThrashSnapshot, MAX_EDIT_REVERT_CYCLES,
    MAX_FAILURE_DIGEST_SUMMARY_BYTES, MAX_IDENTICAL_ERRORS, OVERFLOW_RETRY_FACTORS,
    ObserverInspectionGuard, ObserverInspectionRequest, ReportDraftGuard, ReportRoute,
    ScoutArtifact, SessionInbox, Stage2AuditInput, ToolExecJournal, UnifiedLoopDriver,
    UnifiedLoopSnapshot, UnifiedLoopStepOutcome, V01_GOAL_MAX_ROUNDS, V01_GOAL_MAX_STALLS,
    V02_LOOP_MAX_GENERATIONS, execute_hyperplan_worker, execute_loop_tick_worker,
    execute_work_wave_worker,
};
pub use types::{
    AccountHandle, AccountProfileStore, AccountProvider, AcpClient, AcpEvent, AgentError,
    BlobDigest, BrowserSnapshotRef, ByoExecutionTier, CacheMissReason, CacheRetention, CancelToken,
    CasStore, CommandRunner, CreatedIssue, DefaultPreCompressHook, FencedSessionPivot, ForgeKind,
    ForgeProvider, GrammarConstraint, InboxMode, IssueSummary, IssueTrackerProvider, LlmError,
    LlmRequest, LlmTransport, LlmUsage, LoopbackProxyTransport, MapCompleteness, MapNodeSummary,
    MapProvider, MapQueryRequest, MapQueryResponse, McpBridge, McpScopePolicy, ModelIntent,
    OSC7501_FALLBACK_WINDOW_MS, OnnxProvider, PivotSource, PreCompressHook, PreCompressSnapshot,
    PromptBudget, PullRequestSummary, QuotaTracker, QuotaWindow, RedactedSessionId, RepoInspector,
    RuleApplyMode, StreamChunk, SwarmRoleDescriptor, SwarmRoleId, SwarmRoleRegistry,
    ToolExecRecord, ToolExecState, ToolProvider, ToolResult, ToolStub, WireProtocol,
};
pub use usage::{
    MAX_USAGE_LINE_BYTES, MAX_USAGE_LINES, MAX_USAGE_LOG_BYTES, MAX_USAGE_SUMMARY_BYTES,
    ParsedUsageEvent, UsageParseReport, UsageSourceTool, UsageTotals, parse_usage_log_file,
    parse_usage_log_str,
};
