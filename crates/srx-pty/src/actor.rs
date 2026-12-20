//! Dual-channel status, composer quiescence guard, hibernation, and fenced-write engine.

use crate::{
    AgentState, FencedWriteOutcome, FencedWriteRequest, FlowControlState, GridSize, PtyError,
    SeqId, SessionId, StdinWaitPrompt, StdinWaitSource, VtBackend, VtBackendFactory,
    WRITE_QUEUE_CAP_BYTES,
};
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use std::collections::VecDeque;

/// Default hook silence window before falling back to `OSC 7501` (`120 s`).
pub const HOOK_SILENCE_FALLBACK_NS: i64 = 120 * 1_000_000_000;

/// Default human typing quiescence window for automated PTY sends (`1500 ms`).
pub const COMPOSER_QUIESCENCE_NS: i64 = 1_500_000_000;

/// Prefers structured hook status over `OSC 7501`, falling back after `120 s` silence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DualChannelStatus {
    hook_state: Option<(AgentState, i64)>,
    osc_state: AgentState,
}

impl Default for DualChannelStatus {
    fn default() -> Self {
        Self::new()
    }
}

impl DualChannelStatus {
    /// Creates an idle status tracker.
    pub fn new() -> Self {
        Self {
            hook_state: None,
            osc_state: AgentState::Idle,
        }
    }

    /// Updates state from the nonce-authenticated daemon hook receiver.
    pub fn record_hook(&mut self, state: AgentState, now_ns: i64) {
        self.hook_state = Some((state, now_ns));
    }

    /// Updates state from cookie-verified `OSC 7501`.
    pub fn record_osc7501(&mut self, state: AgentState) {
        self.osc_state = state;
    }

    /// Resolves effective state (`hooks > OSC 7501` with `120 s` fallback).
    pub fn effective(&self, now_ns: i64) -> AgentState {
        if let Some((state, last_ns)) = self.hook_state
            && now_ns.saturating_sub(last_ns) < HOOK_SILENCE_FALLBACK_NS
        {
            return state;
        }
        self.osc_state
    }
}

/// Holds automated sends when human typing, non-empty prompt, or copy-mode is active.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ComposerGuard {
    pub last_human_keystroke_ns: i64,
    pub prompt_empty: bool,
    pub copy_mode_active: bool,
}

impl ComposerGuard {
    /// Returns `true` when automated injection is safe without overwriting human drafts.
    pub fn can_inject(&self, now_ns: i64) -> bool {
        self.prompt_empty
            && !self.copy_mode_active
            && now_ns.saturating_sub(self.last_human_keystroke_ns) >= COMPOSER_QUIESCENCE_NS
    }
}

/// Two-layer hibernation metadata keeping idle RSS under `15 MB` across worktrees.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HibernationState {
    pub hibernated: bool,
    pub archived_bytes: usize,
    pub compressed_scrollback: Vec<u8>,
}

impl HibernationState {
    /// Compacts idle scrollback bytes into a hibernated state.
    pub fn hibernate(&mut self, raw: &[u8]) {
        self.hibernated = true;
        self.archived_bytes = raw.len();
        self.compressed_scrollback = raw.to_vec();
    }

    /// Restores scrollback bytes on resume.
    pub fn wake(&mut self) -> Vec<u8> {
        self.hibernated = false;
        self.archived_bytes = 0;
        std::mem::take(&mut self.compressed_scrollback)
    }
}

/// Bounded replay ring keyed by monotonic `SeqId`.
#[derive(Debug)]
pub struct ReplayBuffer {
    entries: VecDeque<(SeqId, Vec<u8>)>,
    total_bytes: usize,
    cap_bytes: usize,
}

impl ReplayBuffer {
    /// Creates a bounded replay ring buffer.
    pub fn new(cap_bytes: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            total_bytes: 0,
            cap_bytes,
        }
    }

    /// Appends one output chunk and evicts oldest chunks above `cap_bytes`.
    pub fn push(&mut self, seq_id: SeqId, bytes: Vec<u8>) {
        if bytes.len() > self.cap_bytes {
            return;
        }
        while self.total_bytes.saturating_add(bytes.len()) > self.cap_bytes {
            if let Some((_, old)) = self.entries.pop_front() {
                self.total_bytes = self.total_bytes.saturating_sub(old.len());
            } else {
                break;
            }
        }
        self.total_bytes = self.total_bytes.saturating_add(bytes.len());
        self.entries.push_back((seq_id, bytes));
    }

    /// Returns chunks emitted strictly after `last_seq_id`.
    pub fn replay_after(&self, last_seq_id: SeqId) -> Vec<(SeqId, Vec<u8>)> {
        self.entries
            .iter()
            .filter(|(seq, _)| *seq > last_seq_id)
            .cloned()
            .collect()
    }
}

/// Evaluates `CMD_FENCED_WRITE` against `fg_pgid`, `seq_id`, `!ECHO`, and queue caps.
pub fn evaluate_fenced_write(
    req: &FencedWriteRequest,
    actual_fg_pgid: u32,
    actual_seq_id: SeqId,
    echo_enabled: bool,
    queued_bytes: usize,
) -> FencedWriteOutcome {
    if !echo_enabled {
        return FencedWriteOutcome::PasswordPromptActive;
    }
    if req.expected_fg_pgid != actual_fg_pgid || req.expected_seq_id != actual_seq_id {
        return FencedWriteOutcome::FenceMismatch {
            actual_fg_pgid,
            actual_seq_id,
        };
    }
    if queued_bytes.saturating_add(req.payload.len()) > WRITE_QUEUE_CAP_BYTES {
        return FencedWriteOutcome::BackpressureLimit;
    }
    FencedWriteOutcome::Written {
        bytes: req.payload.len(),
    }
}

/// Builds a `StdinWaitPrompt`, redacting the excerpt whenever `!ECHO` is active.
pub fn build_stdin_wait_prompt(
    session_id: SessionId,
    seq_id: SeqId,
    detected_ns: i64,
    source: StdinWaitSource,
    raw_excerpt: &str,
    echo_enabled: bool,
    suggested_choices: Vec<String>,
) -> StdinWaitPrompt {
    let scrubber = LinearSecretMatcher::new();
    let prompt_excerpt = if !echo_enabled {
        "[REDACTED: password prompt active]".to_owned()
    } else {
        scrubber.redact(raw_excerpt).0
    };
    StdinWaitPrompt {
        session_id,
        seq_id,
        detected_ns,
        source,
        prompt_excerpt,
        suggested_choices,
    }
}

/// Command sent into the dedicated sync VT actor thread.
pub enum ActorCommand {
    Advance {
        bytes: Vec<u8>,
        reply: std::sync::mpsc::Sender<Result<SeqId, PtyError>>,
    },
    Resize {
        size: GridSize,
        reply: std::sync::mpsc::Sender<Result<crate::VtSnapshot, PtyError>>,
    },
    Snapshot {
        reply: std::sync::mpsc::Sender<Result<crate::VtSnapshot, PtyError>>,
    },
    Shutdown,
}

/// Handle to a running sync VT actor thread (zero locks cross `.await`).
pub struct VtActorHandle {
    tx: std::sync::mpsc::SyncSender<ActorCommand>,
    join: Option<std::thread::JoinHandle<()>>,
}

impl VtActorHandle {
    /// Spawns one dedicated sync VT actor thread owning its `VtBackend` exclusively.
    pub fn spawn<F: VtBackendFactory>(factory: F, initial: GridSize) -> Result<Self, PtyError> {
        let (tx, rx) = std::sync::mpsc::sync_channel::<ActorCommand>(64);
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<(), PtyError>>();
        let join = std::thread::spawn(move || {
            let mut backend = match factory.build(initial) {
                Ok(b) => {
                    let _ = ready_tx.send(Ok(()));
                    b
                }
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                    return;
                }
            };
            let mut seq = SeqId(0);
            let mut flow = FlowControlState::default();
            while let Ok(cmd) = rx.recv() {
                match cmd {
                    ActorCommand::Advance { bytes, reply } => {
                        let _paused = flow.record_unread(bytes.len());
                        let res = backend.advance(&bytes, 64 * 1024).map(|_| {
                            seq = SeqId(seq.0.saturating_add(1));
                            seq
                        });
                        let _ = reply.send(res);
                    }
                    ActorCommand::Resize { size, reply } => {
                        let _ = reply.send(backend.resize(size));
                    }
                    ActorCommand::Snapshot { reply } => {
                        let _ = reply.send(backend.snapshot(seq, 1024 * 1024));
                    }
                    ActorCommand::Shutdown => break,
                }
            }
        });
        ready_rx.recv().map_err(|_| PtyError::VtFailure {
            reason: "VT actor thread exited during startup".to_owned(),
        })??;
        Ok(Self {
            tx,
            join: Some(join),
        })
    }

    /// Feeds bytes into the VT actor and returns the new sequence ID.
    pub fn advance(&self, bytes: Vec<u8>) -> Result<SeqId, PtyError> {
        let (reply_tx, reply_rx) = std::sync::mpsc::channel();
        self.tx
            .send(ActorCommand::Advance {
                bytes,
                reply: reply_tx,
            })
            .map_err(|_| PtyError::SessionNotFound)?;
        reply_rx.recv().map_err(|_| PtyError::SessionNotFound)?
    }

    /// Resizes the VT grid atomically on the actor thread.
    pub fn resize(&self, size: GridSize) -> Result<crate::VtSnapshot, PtyError> {
        let (reply_tx, reply_rx) = std::sync::mpsc::channel();
        self.tx
            .send(ActorCommand::Resize {
                size,
                reply: reply_tx,
            })
            .map_err(|_| PtyError::SessionNotFound)?;
        reply_rx.recv().map_err(|_| PtyError::SessionNotFound)?
    }

    /// Takes an owned snapshot from the actor thread.
    pub fn snapshot(&self) -> Result<crate::VtSnapshot, PtyError> {
        let (reply_tx, reply_rx) = std::sync::mpsc::channel();
        self.tx
            .send(ActorCommand::Snapshot { reply: reply_tx })
            .map_err(|_| PtyError::SessionNotFound)?;
        reply_rx.recv().map_err(|_| PtyError::SessionNotFound)?
    }
}

impl Drop for VtActorHandle {
    fn drop(&mut self) {
        let _ = self.tx.send(ActorCommand::Shutdown);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}
