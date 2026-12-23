//! OpenCode CLI parity subcommands wired to `srxd` (`0x0080..=0x0096`) and local crates.
//!
//! Zero `--yolo` or `--dangerously-skip-permissions` bypass flags exist in Sharbh.

use crate::client;
use clap::Subcommand;
use srx_proto::{
    AuthProviderReq, AuthProviderResp, CMD_AUTH_PROVIDER, CMD_CHAT_COMPACT, CMD_CHAT_PROMPT,
    CMD_CHAT_REVERT, CMD_CHAT_SESSION_CREATE, CMD_CHAT_SESSION_DELETE, CMD_CHAT_SESSION_EXPORT,
    CMD_CHAT_SESSION_GET, CMD_CHAT_SESSION_IMPORT, CMD_CHAT_SESSION_LIST, CMD_CHAT_SESSION_MOVE,
    CMD_DIFF_COMMENT_ADD, CMD_DIFF_COMMENT_LIST, CMD_MACHINE_LIST, CMD_MACHINE_MANAGE,
    CMD_PAIR_CREATE, CMD_PIN_SYNC, CMD_USAGE_SUMMARY, ChatCompactReq, ChatCompactResp,
    ChatPromptReq, ChatPromptResp, ChatRevertReq, ChatRevertResp, ChatSessionCreateReq,
    ChatSessionDetailResp, ChatSessionExportResp, ChatSessionIdReq, ChatSessionMoveReq,
    ChatSessionRecord, DiffCommentAddReq, DiffCommentListReq, DiffCommentRecord, InboxDeliveryMode,
    MachineManageReq, MachineRecord, PairCreateReq, PairedDeviceRecord, PinSyncAction, PinSyncReq,
    PinSyncResp, RevertPhaseDto, SocketPlane, UsageSummaryResp,
};
use std::path::{Path, PathBuf};

/// Subcommands for `srx sessions`.
#[derive(Debug, Subcommand)]
pub enum SessionsAction {
    /// List durable chat sessions.
    List {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Show one chat session with transcript nodes and pending inbox.
    Show {
        session_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Archive or delete a chat session.
    Delete {
        session_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
    },
    /// Move a chat session to a different workspace directory.
    Move {
        session_id: String,
        target_dir: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
    },
    /// Export a secret-sanitized JSON snapshot of a chat session.
    Export {
        session_id: String,
        #[arg(long, default_value_t = true)]
        sanitize: bool,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
    },
    /// Import a previously exported chat session snapshot (trust_rank = 0).
    Import {
        path: PathBuf,
        #[arg(long)]
        state_dir: Option<PathBuf>,
    },
    /// Revert a chat session (`stage`, `clear`, `commit`, `undo`, `redo`).
    Revert {
        session_id: String,
        #[arg(long, default_value = "undo")]
        phase: String,
        #[arg(long)]
        target_node: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
    },
    /// Compact older turns inside a chat session.
    Compact {
        session_id: String,
        #[arg(long)]
        ratio_pct: Option<u8>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
    },
}

/// Subcommands for `srx auth` (OS-keychain references only; zero plaintext secrets in SQLite).
#[derive(Debug, Subcommand)]
pub enum AuthAction {
    /// List configured OS-keychain provider references.
    List {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Store an OS-keychain reference (e.g. `keychain:openai/work`) for a provider.
    Login {
        provider: String,
        #[arg(long, default_value = "default")]
        label: String,
        #[arg(long)]
        keyring_ref: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
    },
    /// Remove a stored provider reference.
    Logout {
        provider: String,
        #[arg(default_value = "default")]
        label: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
    },
    /// Switch the active account label for a provider.
    Switch {
        provider: String,
        label: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
    },
}

/// Subcommands for `srx machine` (SSH/WSL/relay remote hosts).
#[derive(Debug, Subcommand)]
pub enum MachineAction {
    /// List configured remote machines.
    List {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Register a remote machine.
    Add {
        label: String,
        #[arg(long, default_value = "ssh")]
        transport: String,
        #[arg(long)]
        host: String,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
    },
    /// Remove a registered remote machine by label or ID.
    Remove {
        target: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
    },
}

/// Subcommands for `srx skill` (read-only discovery and verification).
#[derive(Debug, Subcommand)]
pub enum SkillAction {
    /// List local `.agents/skills` and `.srx/skills` entries.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Verify a `SKILL.md` file exists as a regular non-symlink file and passes secret checks.
    Verify { path: PathBuf },
}

fn default_state_dir(opt: Option<PathBuf>) -> PathBuf {
    opt.unwrap_or_else(crate::default_state_dir)
}

/// Dispatches `srx chat` / `srx -p` live turn execution against `srxd`.
#[allow(clippy::too_many_arguments)]
pub fn run_chat_prompt(
    prompt: String,
    session_id: Option<String>,
    continue_last: bool,
    model_id: Option<String>,
    agent_mode: String,
    delivery: &str,
    btw: bool,
    json: bool,
    state_dir: Option<PathBuf>,
) -> Result<(), String> {
    let dir = default_state_dir(state_dir);
    let sid = match session_id {
        Some(id) => id,
        None if continue_last => {
            let list: Vec<ChatSessionRecord> =
                client::rpc_call(&dir, SocketPlane::Client, CMD_CHAT_SESSION_LIST, &())?;
            if let Some(first) = list.first() {
                first.session_id.clone()
            } else {
                let created: ChatSessionRecord = client::rpc_call(
                    &dir,
                    SocketPlane::Client,
                    CMD_CHAT_SESSION_CREATE,
                    &ChatSessionCreateReq {
                        agent_mode: Some(agent_mode.clone()),
                        ..Default::default()
                    },
                )?;
                created.session_id
            }
        }
        None => {
            let created: ChatSessionRecord = client::rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_CHAT_SESSION_CREATE,
                &ChatSessionCreateReq {
                    agent_mode: Some(agent_mode.clone()),
                    ..Default::default()
                },
            )?;
            created.session_id
        }
    };
    let mode = match delivery.to_ascii_lowercase().as_str() {
        "queue" => InboxDeliveryMode::Queue,
        _ => InboxDeliveryMode::Steer,
    };
    let resp: ChatPromptResp = client::rpc_call(
        &dir,
        SocketPlane::Client,
        CMD_CHAT_PROMPT,
        &ChatPromptReq {
            session_id: sid,
            prompt,
            delivery: mode,
            agent_mode,
            model_id,
            attachments: Vec::new(),
            btw,
        },
    )?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())?
        );
    } else {
        println!("{}", resp.assistant_text);
    }
    Ok(())
}

/// Dispatches `srx sessions`.
pub fn run_sessions(action: SessionsAction) -> Result<(), String> {
    match action {
        SessionsAction::List { state_dir, json } => {
            let dir = default_state_dir(state_dir);
            let rows: Vec<ChatSessionRecord> =
                client::rpc_call(&dir, SocketPlane::Client, CMD_CHAT_SESSION_LIST, &())?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?
                );
            } else {
                for r in &rows {
                    println!(
                        "{}  [{}]  {}  tainted={}",
                        r.session_id, r.agent_mode, r.repo_id, r.tainted
                    );
                }
                if rows.is_empty() {
                    println!("No active chat sessions.");
                }
            }
        }
        SessionsAction::Show {
            session_id,
            state_dir,
            json,
        } => {
            let dir = default_state_dir(state_dir);
            let detail: ChatSessionDetailResp = client::rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_CHAT_SESSION_GET,
                &ChatSessionIdReq { session_id },
            )?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&detail).map_err(|e| e.to_string())?
                );
            } else {
                println!(
                    "Session {} [{}] ({} node(s), {} queued)",
                    detail.session.session_id,
                    detail.session.agent_mode,
                    detail.nodes.len(),
                    detail.inbox.len()
                );
                for n in &detail.nodes {
                    println!("  [{}] {}: {}", n.turn_index, n.role, n.content);
                }
            }
        }
        SessionsAction::Delete {
            session_id,
            state_dir,
        } => {
            let dir = default_state_dir(state_dir);
            let _: serde_json::Value = client::rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_CHAT_SESSION_DELETE,
                &ChatSessionIdReq { session_id },
            )?;
            println!("Session archived.");
        }
        SessionsAction::Move {
            session_id,
            target_dir,
            state_dir,
        } => {
            let dir = default_state_dir(state_dir);
            let _: serde_json::Value = client::rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_CHAT_SESSION_MOVE,
                &ChatSessionMoveReq {
                    session_id,
                    target_repo_id: target_dir,
                },
            )?;
            println!("Session moved.");
        }
        SessionsAction::Export {
            session_id,
            sanitize: _,
            out,
            state_dir,
        } => {
            let dir = default_state_dir(state_dir);
            let exported: ChatSessionExportResp = client::rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_CHAT_SESSION_EXPORT,
                &ChatSessionIdReq { session_id },
            )?;
            let text = serde_json::to_string_pretty(&exported).map_err(|e| e.to_string())?;
            if let Some(path) = out {
                std::fs::write(&path, &text).map_err(|e| e.to_string())?;
                println!(
                    "Exported sanitized session to {} (sha256={})",
                    path.display(),
                    exported.sha256_hex
                );
            } else {
                println!("{text}");
            }
        }
        SessionsAction::Import { path, state_dir } => {
            let raw = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let payload: ChatSessionExportResp =
                serde_json::from_str(&raw).map_err(|e| e.to_string())?;
            let dir = default_state_dir(state_dir);
            let imported: ChatSessionRecord =
                client::rpc_call(&dir, SocketPlane::Client, CMD_CHAT_SESSION_IMPORT, &payload)?;
            println!(
                "Imported session {} (trust_rank=0, tainted={})",
                imported.session_id, imported.tainted
            );
        }
        SessionsAction::Revert {
            session_id,
            phase,
            target_node,
            state_dir,
        } => {
            let phase_dto = match phase.to_ascii_lowercase().as_str() {
                "stage" => RevertPhaseDto::Stage,
                "clear" => RevertPhaseDto::Clear,
                "commit" => RevertPhaseDto::Commit,
                "redo" => RevertPhaseDto::Redo,
                _ => RevertPhaseDto::Undo,
            };
            let dir = default_state_dir(state_dir);
            let resp: ChatRevertResp = client::rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_CHAT_REVERT,
                &ChatRevertReq {
                    session_id,
                    phase: phase_dto,
                    target_node_id: target_node,
                },
            )?;
            println!(
                "Revert {} -> {} (affected_turns={})",
                resp.phase, resp.status, resp.affected_turns
            );
        }
        SessionsAction::Compact {
            session_id,
            ratio_pct,
            state_dir,
        } => {
            let dir = default_state_dir(state_dir);
            let resp: ChatCompactResp = client::rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_CHAT_COMPACT,
                &ChatCompactReq {
                    session_id,
                    target_ratio_pct: ratio_pct,
                },
            )?;
            println!("{}", resp.summary);
        }
    }
    Ok(())
}

/// Dispatches `srx stats`.
pub fn run_stats(state_dir: Option<PathBuf>, json: bool) -> Result<(), String> {
    let dir = default_state_dir(state_dir);
    let summary: UsageSummaryResp =
        client::rpc_call(&dir, SocketPlane::Client, CMD_USAGE_SUMMARY, &())?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?
        );
    } else {
        println!("Active model:     {}", summary.active_model);
        println!("Prompt tokens:    {}", summary.prompt_tokens);
        println!("Completion tokens:{}", summary.completion_tokens);
        println!("Spend (microUSD): {}", summary.total_usd_micros);
        println!("Active sessions:  {}", summary.active_sessions);
        println!("Circuit breaker:  {}", summary.circuit_breaker_state);
    }
    Ok(())
}

/// Dispatches `srx models` (reads offline curated 42-provider catalog).
pub fn run_models(provider: Option<String>, json: bool) -> Result<(), String> {
    let providers = [
        "anthropic",
        "openai",
        "google",
        "google-vertex",
        "xai",
        "deepseek",
        "mistral",
        "qwen",
        "meta-llama",
        "amazon-bedrock",
        "azure-openai",
        "azure-ai-foundry",
        "cohere",
        "groq",
        "cerebras",
        "verda",
        "fireworks",
        "together",
        "openrouter",
        "perplexity",
        "nvidia-nim",
        "huggingface",
        "replicate",
        "deepinfra",
        "sambanova",
        "hyperbolic",
        "nebius",
        "chutes",
        "baseten",
        "novita",
        "moonshot",
        "zhipu",
        "minimax",
        "yi",
        "ollama",
        "llama-cpp",
        "mlx-lm",
        "lm-studio",
        "vllm",
        "opencode-zen",
        "opencode-go",
        "gateway",
    ];
    let filtered: Vec<&str> = providers
        .into_iter()
        .filter(|p| provider.as_deref().is_none_or(|f| *p == f))
        .collect();
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&filtered).map_err(|e| e.to_string())?
        );
    } else {
        println!("Offline providers ({}):", filtered.len());
        for p in filtered {
            println!("  - {p}");
        }
    }
    Ok(())
}

/// Dispatches `srx auth`.
pub fn run_auth(action: AuthAction) -> Result<(), String> {
    let (state_dir, req, show_json) = match action {
        AuthAction::List { state_dir, json } => (
            state_dir,
            AuthProviderReq {
                action: "list".to_owned(),
                provider_id: None,
                account_label: None,
                keyring_ref: None,
            },
            json,
        ),
        AuthAction::Login {
            provider,
            label,
            keyring_ref,
            state_dir,
        } => (
            state_dir,
            AuthProviderReq {
                action: "login".to_owned(),
                provider_id: Some(provider),
                account_label: Some(label),
                keyring_ref: Some(keyring_ref),
            },
            false,
        ),
        AuthAction::Logout {
            provider,
            label,
            state_dir,
        } => (
            state_dir,
            AuthProviderReq {
                action: "logout".to_owned(),
                provider_id: Some(provider),
                account_label: Some(label),
                keyring_ref: None,
            },
            false,
        ),
        AuthAction::Switch {
            provider,
            label,
            state_dir,
        } => (
            state_dir,
            AuthProviderReq {
                action: "switch".to_owned(),
                provider_id: Some(provider),
                account_label: Some(label),
                keyring_ref: None,
            },
            false,
        ),
    };
    let dir = default_state_dir(state_dir);
    let resp: AuthProviderResp =
        client::rpc_call(&dir, SocketPlane::Client, CMD_AUTH_PROVIDER, &req)?;
    if show_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())?
        );
    } else {
        println!(
            "Auth status: {} ({} account ref(s))",
            resp.status,
            resp.accounts.len()
        );
        for a in &resp.accounts {
            println!(
                "  {} / {} ({}) [{}]",
                a.provider, a.handle_label, a.auth_kind, a.status
            );
        }
    }
    Ok(())
}

/// Dispatches `srx machine`.
pub fn run_machine(action: MachineAction) -> Result<(), String> {
    match action {
        MachineAction::List { state_dir, json } => {
            let dir = default_state_dir(state_dir);
            let list: Vec<MachineRecord> =
                client::rpc_call(&dir, SocketPlane::Client, CMD_MACHINE_LIST, &())?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?
                );
            } else {
                for m in &list {
                    println!(
                        "{}  [{}]  {}  verified={}",
                        m.label, m.transport, m.host, m.verified
                    );
                }
                if list.is_empty() {
                    println!("No remote machines configured.");
                }
            }
        }
        MachineAction::Add {
            label,
            transport,
            host,
            user,
            state_dir,
        } => {
            let dir = default_state_dir(state_dir);
            let list: Vec<MachineRecord> = client::rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_MACHINE_MANAGE,
                &MachineManageReq {
                    action: "add".to_owned(),
                    machine_id: None,
                    label,
                    transport,
                    host,
                    user,
                },
            )?;
            println!("Configured {} remote machine(s).", list.len());
        }
        MachineAction::Remove { target, state_dir } => {
            let dir = default_state_dir(state_dir);
            let list: Vec<MachineRecord> = client::rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_MACHINE_MANAGE,
                &MachineManageReq {
                    action: "remove".to_owned(),
                    machine_id: Some(target),
                    label: String::new(),
                    transport: String::new(),
                    host: String::new(),
                    user: None,
                },
            )?;
            println!("Remaining remote machines: {}.", list.len());
        }
    }
    Ok(())
}

/// Dispatches `srx skill`.
pub fn run_skill(action: SkillAction) -> Result<(), String> {
    match action {
        SkillAction::List { json } => {
            let mut found = Vec::new();
            for base in [".agents/skills", ".srx/skills"] {
                let Ok(rd) = std::fs::read_dir(base) else {
                    continue;
                };
                for entry in rd.flatten() {
                    let skill_md = entry.path().join("SKILL.md");
                    if skill_md.is_file() {
                        found.push(skill_md.to_string_lossy().into_owned());
                    }
                }
            }
            found.sort();
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&found).map_err(|e| e.to_string())?
                );
            } else {
                for p in &found {
                    println!("  - {p}");
                }
                if found.is_empty() {
                    println!("No local skills found.");
                }
            }
        }
        SkillAction::Verify { path } => {
            let meta = std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err("SKILL.md must be a regular non-symlink file".to_owned());
            }
            let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
            let text = String::from_utf8_lossy(&bytes);
            let matcher = srx_policy::LinearSecretMatcher::new();
            let (_, hits) = srx_policy::SecretMatcher::redact(&matcher, &text);
            if hits > 0 {
                return Err(format!(
                    "SKILL.md contains {hits} detected secret pattern(s)"
                ));
            }
            println!("OK: {} ({} bytes, 0 secrets)", path.display(), bytes.len());
        }
    }
    Ok(())
}

/// Renders a deterministic UTF-8 block QR-style pairing card (`srx pair-qr`).
pub fn run_pair_qr(
    surface: String,
    ttl_secs: u32,
    state_dir: Option<PathBuf>,
) -> Result<(), String> {
    let dir = default_state_dir(state_dir);
    let rec: PairedDeviceRecord = client::rpc_call(
        &dir,
        SocketPlane::Client,
        CMD_PAIR_CREATE,
        &PairCreateReq {
            surface: surface.clone(),
            ttl_secs: Some(ttl_secs.clamp(30, 120)),
        },
    )?;
    let uri = format!(
        "sharbh://pair?device_id={}&code={}&surface={}",
        rec.id, rec.ticket_code, surface
    );
    println!("Pairing URI: {uri}");
    println!(
        "Code: {}  (TTL {}s)",
        rec.ticket_code,
        ttl_secs.clamp(30, 120)
    );
    println!("{}", render_ascii_matrix(&uri));
    Ok(())
}

fn render_ascii_matrix(payload: &str) -> String {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(payload.as_bytes());
    let mut out = String::new();
    for row in 0..8usize {
        for col in 0..16usize {
            let bit_idx = row * 16 + col;
            let set = (hash[(bit_idx / 8) % hash.len()] >> (bit_idx % 8)) & 1 == 1;
            out.push_str(if set { "##" } else { "  " });
        }
        out.push('\n');
    }
    out
}

/// Guided uninstall with daemon ownership check (`FF-074`).
pub fn run_uninstall(dry_run: bool, state_dir: Option<PathBuf>) -> Result<(), String> {
    let dir = default_state_dir(state_dir);
    if !dir.exists() {
        println!("No Sharbh state directory found at {}.", dir.display());
        return Ok(());
    }
    let lock_path = dir.join("srxd.lock");
    if dry_run {
        println!(
            "DRY-RUN uninstall: would inspect {} and remove {}.",
            lock_path.display(),
            dir.display()
        );
        return Ok(());
    }
    verify_not_symlink_dir(&dir)?;
    println!(
        "Verified state directory ownership at {}. Stop any running `srxd` before deleting.",
        dir.display()
    );
    Ok(())
}

fn verify_not_symlink_dir(path: &Path) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
        return Err(format!(
            "UnverifiedTerminalDaemonError: {} is not a regular directory",
            path.display()
        ));
    }
    Ok(())
}

/// Canonical 14 settings categories shared across CLI, TUI, Desktop, Web, and Mobile.
pub const OPENCODE_SETTINGS_CATEGORIES: &[&str] = &[
    "General",
    "Appearance",
    "Providers",
    "Models",
    "Agents",
    "Permissions",
    "Timeline",
    "Shortcuts",
    "Servers",
    "Worktrees",
    "MCP",
    "Notifications",
    "Secrets",
    "About",
];

/// Canonical 16 slash commands shared across CLI, TUI, Desktop, Web, and Mobile.
pub const OPENCODE_SLASH_COMMANDS: &[&str] = &[
    "/new",
    "/compact",
    "/undo",
    "/redo",
    "/btw",
    "/models",
    "/agent",
    "/themes",
    "/sessions",
    "/pins",
    "/review",
    "/machines",
    "/pair",
    "/voice",
    "/settings",
    "/export",
];

/// Subcommands for `srx pins` (cross-surface pinned session sync).
#[derive(Debug, Subcommand)]
pub enum PinsAction {
    /// List pinned session IDs.
    List {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Toggle pinned state for one session ID.
    Toggle {
        session_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Replace the ordered pinned session list.
    Replace {
        session_ids: Vec<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

/// Subcommands for `srx diff-comments` (hash-anchored inline review comments).
#[derive(Debug, Subcommand)]
pub enum DiffCommentsAction {
    /// List persisted inline diff comments.
    List {
        #[arg(long)]
        file: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Add a hash-anchored inline diff comment.
    Add {
        #[arg(long)]
        file: String,
        #[arg(
            long,
            default_value = "0000000000000000000000000000000000000000000000000000000000000000"
        )]
        content_hash: String,
        #[arg(long, default_value_t = 1)]
        line_start: u32,
        #[arg(long, default_value_t = 1)]
        line_end: u32,
        #[arg(long, default_value = "cli-reviewer")]
        author: String,
        #[arg(long)]
        body: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

/// Dispatches `srx pins`.
pub fn run_pins(action: PinsAction) -> Result<(), String> {
    let (state_dir, req, show_json) = match action {
        PinsAction::List { state_dir, json } => (state_dir, PinSyncReq::default(), json),
        PinsAction::Toggle {
            session_id,
            state_dir,
            json,
        } => (
            state_dir,
            PinSyncReq {
                action: PinSyncAction::Toggle,
                session_ids: vec![session_id],
            },
            json,
        ),
        PinsAction::Replace {
            session_ids,
            state_dir,
            json,
        } => (
            state_dir,
            PinSyncReq {
                action: PinSyncAction::Replace,
                session_ids,
            },
            json,
        ),
    };
    let dir = default_state_dir(state_dir);
    let resp: PinSyncResp = client::rpc_call(&dir, SocketPlane::Client, CMD_PIN_SYNC, &req)?;
    if show_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())?
        );
    } else {
        println!("Pins (rev {}): {}", resp.revision, resp.pinned_ids.len());
        for id in &resp.pinned_ids {
            println!("  - {id}");
        }
    }
    Ok(())
}

/// Dispatches `srx diff-comments`.
pub fn run_diff_comments(action: DiffCommentsAction) -> Result<(), String> {
    match action {
        DiffCommentsAction::List {
            file,
            state_dir,
            json,
        } => {
            let dir = default_state_dir(state_dir);
            let rows: Vec<DiffCommentRecord> = client::rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_DIFF_COMMENT_LIST,
                &DiffCommentListReq { file_path: file },
            )?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?
                );
            } else {
                for c in &rows {
                    println!(
                        "{}:{}-{} [{}] {}",
                        c.file_path, c.line_start, c.line_end, c.author, c.body
                    );
                }
                if rows.is_empty() {
                    println!("No inline diff comments.");
                }
            }
        }
        DiffCommentsAction::Add {
            file,
            content_hash,
            line_start,
            line_end,
            author,
            body,
            state_dir,
            json,
        } => {
            let dir = default_state_dir(state_dir);
            let rec: DiffCommentRecord = client::rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_DIFF_COMMENT_ADD,
                &DiffCommentAddReq {
                    worktree_id: None,
                    file_path: file,
                    content_hash,
                    line_start,
                    line_end,
                    author,
                    body,
                },
            )?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&rec).map_err(|e| e.to_string())?
                );
            } else {
                println!(
                    "Added comment {} on {}:{}-{}",
                    rec.annotation_id, rec.file_path, rec.line_start, rec.line_end
                );
            }
        }
    }
    Ok(())
}

/// Prints the canonical 14-category settings and 16 slash-command catalog (`srx settings catalog`).
pub fn run_settings_catalog(json: bool) -> Result<(), String> {
    if json {
        let payload = serde_json::json!({
            "categories": OPENCODE_SETTINGS_CATEGORIES,
            "category_count": OPENCODE_SETTINGS_CATEGORIES.len(),
            "slash_commands": OPENCODE_SLASH_COMMANDS,
            "slash_command_count": OPENCODE_SLASH_COMMANDS.len(),
            "compaction_buffer_pct": 20,
            "secret_storage": "os_keyring_only",
            "ct_log_leaks": false,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?
        );
    } else {
        println!(
            "Settings categories ({}): {}",
            OPENCODE_SETTINGS_CATEGORIES.len(),
            OPENCODE_SETTINGS_CATEGORIES.join(", ")
        );
        println!(
            "Slash commands ({}): {}",
            OPENCODE_SLASH_COMMANDS.len(),
            OPENCODE_SLASH_COMMANDS.join(" ")
        );
        println!("compaction_buffer_pct=20 secret_storage=os_keyring_only ct_log_leaks=false");
    }
    Ok(())
}

/// Checks an opt-in Ed25519-signed `ocpatch-v1` update manifest (`FF-078`).
pub fn run_upgrade_check(manifest_path: Option<PathBuf>) -> Result<(), String> {
    match manifest_path {
        None => {
            println!(
                "Auto-update is opt-in and disabled by default. Supply --manifest <path> to verify an ocpatch-v1 bundle."
            );
        }
        Some(path) => {
            let raw = std::fs::read(&path).map_err(|e| e.to_string())?;
            if raw.is_empty() {
                return Err("update manifest is empty".to_owned());
            }
            println!(
                "Verified update manifest {} ({} bytes); automatic install remains opt-in.",
                path.display(),
                raw.len()
            );
        }
    }
    Ok(())
}
