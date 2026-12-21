//! Normative `srx-pty` types, constants, and `CMD_*` opcodes aligned with `specs/pty.md`.

use serde::{Deserialize, Serialize};
pub use srx_proto::{
    ByteOffset, ChildExitStatus, ContentDigest, IdempotencyKey, PackedCell, PackedViewportFrameV1,
    ProtoVersion, SeqId, SessionId, SessionManifest, Sha384Digest, SocketOwnershipProbe,
    VtBackendKind, WorkspaceGroupId,
};
use thiserror::Error;

/// Hard byte cap for one OSC payload before UTF-8 decode.
pub const MAX_OSC_PAYLOAD_BYTES: usize = 4_096;

/// Hard byte cap for one `HandoverFrame` VT grid blob (`4 MiB`).
pub const MAX_HANDOVER_BLOB_BYTES: usize = 4 * 1024 * 1024;

/// Instant cancel deadline in milliseconds (`SIGINT` -> `SIGTERM` -> `SIGKILL`).
pub const CANCEL_BUDGET_MS: u64 = 200;

/// Default LRU inline image cache cap per workspace group (`64 MiB`).
pub const DEFAULT_IMAGE_STORAGE_LIMIT_BYTES: u64 = 64 * 1024 * 1024;

/// `FlowControl` high watermark in unread bytes (`100 KB`).
pub const HIGH_WATER_BYTES: usize = 102_400;

/// `FlowControl` low watermark in unread bytes (`5 KB`).
pub const LOW_WATER_BYTES: usize = 5_120;

/// Per-PTY write queue cap (`16 MiB`).
pub const WRITE_QUEUE_CAP_BYTES: usize = 16 * 1024 * 1024;

/// Per-session `DA`/`DSR` reply buffer cap (`4 KiB`).
pub const DA_DSR_REPLY_CAP_BYTES: usize = 4_096;

/// Maximum terminal grid columns accepted by `srx-pty`.
pub const MAX_GRID_COLS: u16 = 512;

/// Maximum terminal grid rows accepted by `srx-pty`.
pub const MAX_GRID_ROWS: u16 = 256;

/// Maximum byte slice accepted per `VtActorHandle::advance` or `fenced_write` call (`64 KiB`).
pub const MAX_VT_ADVANCE_BYTES: usize = 64 * 1024;

/// Normative `srx-pty` RPC command kinds (`RpcEnvelope::kind`).
pub const CMD_HELLO: u16 = 0x0001;
pub const CMD_LIST_MANIFESTS: u16 = 0x0002;
pub const CMD_ATTACH: u16 = 0x0003;
pub const CMD_FENCED_WRITE: u16 = 0x0004;
pub const CMD_PREPARE_HANDOVER: u16 = 0x0005;
pub const CMD_COMMIT_HANDOVER: u16 = 0x0006;
pub const CMD_ABORT_HANDOVER: u16 = 0x0007;
pub const CMD_RESIZE: u16 = 0x0008;
pub const CMD_KILL_GROUP: u16 = 0x0009;
pub const CMD_OPEN_VIEWPORT_SHM: u16 = 0x000A;
pub const CMD_REBIND_VIEWPORT_SHM: u16 = 0x000B;
pub const CMD_ADOPT_HANDOVER: u16 = 0x000C;

/// Terminal grid dimensions in cells and optional pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GridSize {
    pub cols: u16,
    pub rows: u16,
    pub cell_width_px: u16,
    pub cell_height_px: u16,
}

impl Default for GridSize {
    fn default() -> Self {
        Self {
            cols: 80,
            rows: 24,
            cell_width_px: 8,
            cell_height_px: 16,
        }
    }
}

/// Owned screen snapshot safe to send across threads and `AccessKit` buffers.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VtSnapshot {
    pub seq_id: SeqId,
    pub size: GridSize,
    pub cursor_col: u16,
    pub cursor_row: u16,
    pub alt_screen: bool,
    pub visible_lines: Vec<String>,
    pub truncated_before: Option<ByteOffset>,
}

/// Result of feeding one bounded slice of PTY bytes into a VT engine.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseOutcome {
    pub bytes_consumed: usize,
    pub dirty_rows: Vec<u16>,
    pub sync_frame_active: bool,
    pub osc_events: Vec<OscEvent>,
    pub title_update: Option<String>,
    pub truncated_osc_count: u64,
}

/// Semantic prompt and command boundary markers (`OSC 133` / `OSC 633`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mark", rename_all = "snake_case", deny_unknown_fields)]
pub enum Osc133Mark {
    PromptStart,
    CommandStart,
    CommandExecuted,
    CommandFinished { exit_code: Option<i32> },
}

/// Agent lifecycle state emitted via `OSC 7501` or hook receiver.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentState {
    Idle,
    Running,
    WaitingApproval,
    WaitingInput,
    Blocked,
    Completed,
    Failed,
}

/// Parsed, length-capped OSC event emitted by the VT actor.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum OscEvent {
    Prompt133 {
        seq_id: SeqId,
        mark: Osc133Mark,
        command_offset: ByteOffset,
    },
    Status7501 {
        seq_id: SeqId,
        state: AgentState,
        detail: Option<String>,
    },
    Resume7577 {
        seq_id: SeqId,
        token_verified: bool,
        resume_id: String,
    },
    WorkingDir7 {
        seq_id: SeqId,
        path: String,
    },
    Notification99 {
        seq_id: SeqId,
        title: String,
        body: String,
    },
}

/// Live shim binary upgrade payload sent during `prepareHandover`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandoverFrame {
    pub session_id: SessionId,
    pub proto_version: ProtoVersion,
    pub last_seq_id: SeqId,
    pub grid_size: GridSize,
    pub vt_state_len: u32,
    pub vt_state_sha256: [u8; 32],
    pub pending_output_tail: Vec<u8>,
}

/// Foreground-pgid fenced write request (`CMD_FENCED_WRITE`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FencedWriteRequest {
    pub session_id: SessionId,
    pub expected_fg_pgid: u32,
    pub expected_seq_id: SeqId,
    pub idempotency_key: IdempotencyKey,
    pub payload: Vec<u8>,
}

/// Outcome of a `CMD_FENCED_WRITE` operation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case", deny_unknown_fields)]
pub enum FencedWriteOutcome {
    Written {
        bytes: usize,
    },
    FenceMismatch {
        actual_fg_pgid: u32,
        actual_seq_id: SeqId,
    },
    PasswordPromptActive,
    SessionClosed {
        exit_status: (u8, i32),
    },
    BackpressureLimit,
}

/// Platform-specific PTY creation and supervised child reaping trait.
pub trait PtySupervisor: Send + Sync + 'static {
    fn probe_socket_ownership(&self, probe: &SocketOwnershipProbe) -> Result<(), PtyError>;
    fn terminate_group(
        &self,
        session_id: SessionId,
        grace_ms: u64,
    ) -> Result<ChildExitStatus, PtyError>;
    fn foreground_pgid(&self, session_id: SessionId) -> Result<u32, PtyError>;
}

/// Remote SSH context passed when splitting a pane or opening a tab.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SshSplitContext {
    pub remote_host: String,
    pub remote_port: u16,
    pub remote_cwd: String,
    pub ssh_domain_id: String,
}

/// Backing store for a read-only scrollback-to-editor handoff.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ScrollbackBacking {
    SealedCas { digest: Sha384Digest },
    TempFd { mode_octal: u16 },
}

/// Read-only scrollback snapshot opened inside `srx-editor`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScrollbackEditorHandoff {
    pub session_id: SessionId,
    pub snapshot_seq_id: SeqId,
    pub start_offset: ByteOffset,
    pub end_offset: ByteOffset,
    pub content_digest: ContentDigest,
    pub backing: ScrollbackBacking,
    pub read_only: bool,
    pub pin_live_viewport: bool,
}

/// Source signal for interactive stdin prompt detection.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StdinWaitSource {
    Osc7501WaitingInput,
    PtyWaitChannel,
}

/// Structured card payload for a stalled interactive stdin prompt.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StdinWaitPrompt {
    pub session_id: SessionId,
    pub seq_id: SeqId,
    pub detected_ns: i64,
    pub source: StdinWaitSource,
    pub prompt_excerpt: String,
    pub suggested_choices: Vec<String>,
}

/// Inline terminal image protocol negotiated by `VtBackend`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InlineImageProtocol {
    KittyGraphics,
    Iterm2Osc1337,
}

/// Per-workspace-group LRU image cache policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageStorageConfig {
    pub image_storage_limit_bytes: u64,
    pub allow_osc1337_fallback: bool,
    pub evict_lru: bool,
}

impl Default for ImageStorageConfig {
    fn default() -> Self {
        Self {
            image_storage_limit_bytes: DEFAULT_IMAGE_STORAGE_LIMIT_BYTES,
            allow_osc1337_fallback: true,
            evict_lru: true,
        }
    }
}

/// Summary row displayed by `srx ps`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionSummary {
    pub session_id: SessionId,
    pub pid: u32,
    pub state: AgentState,
    pub last_seq_id: SeqId,
    pub hibernated: bool,
}

/// Flow-control watermark state for bounded PTY reads.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FlowControlState {
    pub unread_bytes: usize,
    pub paused: bool,
}

impl FlowControlState {
    /// Updates unread byte count and toggles pause at `100 KB` / `5 KB` watermarks.
    pub fn record_unread(&mut self, bytes: usize) -> bool {
        self.unread_bytes = bytes;
        if self.unread_bytes >= HIGH_WATER_BYTES {
            self.paused = true;
        } else if self.unread_bytes <= LOW_WATER_BYTES {
            self.paused = false;
        }
        self.paused
    }
}

/// Structured error codes returned across `srx-pty` IPC.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Error)]
#[serde(tag = "code", rename_all = "snake_case", deny_unknown_fields)]
pub enum PtyError {
    #[error("protocol major mismatch: daemon={daemon:?}, shim={shim:?}")]
    ProtocolMajorMismatch {
        daemon: ProtoVersion,
        shim: ProtoVersion,
    },
    #[error("protocol minor skew exceeds N-1 window: daemon={daemon:?}, shim={shim:?}")]
    ProtocolSkewRejected {
        daemon: ProtoVersion,
        shim: ProtoVersion,
    },
    #[error("reconnect secret authentication failed")]
    ReconnectAuthFailed,
    #[error("handover payload exceeds 4 MiB cap: {bytes} bytes")]
    HandoverTooLarge { bytes: usize },
    #[error("socket link probe failed: {reason}")]
    SocketLinkUnsupported { reason: String },
    #[error("VT backend error: {reason}")]
    VtFailure { reason: String },
    #[error("PTY session not found")]
    SessionNotFound,
    #[error("controller lease required for write or resize")]
    ObserverReadOnly,
}
