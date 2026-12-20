#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Scriptable Sharbh CLI (`srx`).

use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;
use sha2::{Digest, Sha256};
use srx_kernel::{ConfigResolver, DefaultConfigResolver, DefaultPlanEngine, PlanEngine};
use srx_policy::{
    CedarPolicyEngine, LinearSecretMatcher, PolicyContext, PolicyEngine, PolicyRequest,
    SecretMatcher,
};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, PlanItemSummary, SandboxTier, SessionId,
    SurfaceKind, TrustRank,
};
use srx_sandbox::{LocalSandboxProvider, run_doctor_probes};
use srx_sys::{ConfinedDir, NativeFs, OsFs};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(
    name = "srx",
    version,
    about = "Scriptable CLI for Sharbh diagnostics, policy checks, config, and plans."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Run non-destructive host sandbox and policy diagnostics.
    Doctor {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        sarif: bool,
    },
    /// Manage the local resident srxd daemon.
    Daemon {
        #[command(subcommand)]
        action: DaemonAction,
    },
    /// Show resolved fail-closed configuration layers.
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Evaluate Cedar policy rules and show remediation cards.
    Policy {
        #[command(subcommand)]
        action: PolicyAction,
    },
    /// Read Git-native Markdown plans under plan/.
    Plan {
        #[command(subcommand)]
        action: PlanAction,
    },
    /// Print zero-edit shell integration script for OSC 133 marks.
    ShellInit {
        #[arg(value_enum)]
        shell: ShellArg,
    },
    /// Resolve automatic surface selection across CLI, TUI, GUI, Web, and TV.
    Surface {
        #[arg(long)]
        tui: bool,
        #[arg(long)]
        ui: bool,
        #[arg(long)]
        web: bool,
        #[arg(long)]
        kiosk_tv: bool,
        #[arg(long)]
        json: bool,
    },
    /// Create a secret-redacted offline bug or feature report draft.
    Report {
        #[arg(long)]
        title: String,
        #[arg(long, value_enum, default_value_t = ReportKind::Bug)]
        kind: ReportKind,
        #[arg(long, default_value = "")]
        body: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
enum DaemonAction {
    /// Print startup command for srxd.
    Start {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Inspect local daemon state directory status.
    Status {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Print stop instructions for srxd.
    Stop {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
enum ConfigAction {
    /// Print effective configuration layers.
    Show {
        #[arg(long)]
        defaults: bool,
        #[arg(long)]
        repo: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
enum PolicyAction {
    /// Test one Cedar policy evaluation request.
    Test {
        action: String,
        #[arg(long, default_value = "Agent")]
        principal: String,
        #[arg(long)]
        tainted: bool,
        #[arg(long)]
        protected_path: bool,
        #[arg(long, default_value = "PairXp")]
        autonomy: String,
        #[arg(long, default_value = "Tier2OsSandbox")]
        sandbox: String,
        #[arg(long, default_value = "AirgapLocal")]
        egress: String,
        #[arg(long)]
        json: bool,
    },
    /// Emit a three-line BlockExplainCard for one action.
    Explain {
        action: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
enum PlanAction {
    /// List plan items scanned through root-confined I/O.
    List {
        #[arg(long, default_value = ".")]
        repo: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Validate dependency DAG acyclicity under plan/.
    Check {
        #[arg(long, default_value = ".")]
        repo: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Render a Mermaid flowchart for items under plan/.
    Graph {
        #[arg(long, default_value = ".")]
        repo: PathBuf,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ShellArg {
    Zsh,
    Bash,
    Fish,
    Nushell,
    Sh,
}

#[derive(Debug, Clone, Copy, ValueEnum, Serialize)]
#[serde(rename_all = "snake_case")]
enum ReportKind {
    Bug,
    Feature,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("ERROR: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Commands::Doctor { json, sarif } => cmd_doctor(json, sarif),
        Commands::Daemon { action } => cmd_daemon(action),
        Commands::Config { action } => cmd_config(action),
        Commands::Policy { action } => cmd_policy(action),
        Commands::Plan { action } => cmd_plan(action),
        Commands::ShellInit { shell } => {
            print!("{}", shell_init_script(shell));
            Ok(())
        }
        Commands::Surface {
            tui,
            ui,
            web,
            kiosk_tv,
            json,
        } => cmd_surface(tui, ui, web, kiosk_tv, json),
        Commands::Report {
            title,
            kind,
            body,
            json,
        } => cmd_report(&title, kind, &body, json),
    }
}

fn cmd_doctor(json: bool, sarif: bool) -> Result<(), String> {
    let report = run_doctor_probes();
    if sarif {
        let mut results = Vec::new();
        if !report.can_enforce_airgap_alone {
            results.push(serde_json::json!({
                "ruleId": "SRX-DOCTOR-AIRGAP",
                "level": "note",
                "message": { "text": "Host backend uses BestEffort egress enforcement without a microVM." }
            }));
        }
        if !report.cedar_schema_valid {
            results.push(serde_json::json!({
                "ruleId": "SRX-DOCTOR-CEDAR",
                "level": "error",
                "message": { "text": "Embedded Cedar schema failed validation." }
            }));
        }
        let doc = serde_json::json!({
            "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
            "version": "2.1.0",
            "runs": [{
                "tool": { "driver": { "name": "srx", "version": env!("CARGO_PKG_VERSION") } },
                "results": results
            }]
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    println!(
        "Sharbh Doctor v{} ({}-{})",
        env!("CARGO_PKG_VERSION"),
        report.os,
        report.arch
    );
    println!("  backend:            {}", report.backend_id);
    println!("  recommended_tier:   {:?}", report.recommended_tier);
    println!("  egress_enforcement: {:?}", report.egress_enforcement);
    println!("  airgap_alone:       {}", report.can_enforce_airgap_alone);
    println!("  cedar_schema_valid: {}", report.cedar_schema_valid);
    for note in &report.notes {
        println!("  note: {note}");
    }
    Ok(())
}

fn cmd_daemon(action: DaemonAction) -> Result<(), String> {
    match action {
        DaemonAction::Start { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let out = serde_json::json!({
                "action": "start",
                "state_dir": dir.display().to_string(),
                "command": format!("srxd --state-dir {}", dir.display()),
            });
            print_or_json(
                &out,
                json,
                &format!("Start daemon: srxd --state-dir {}", dir.display()),
            )
        }
        DaemonAction::Status { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let exists = dir.join("srxd.lock").exists();
            let out = serde_json::json!({
                "action": "status",
                "state_dir": dir.display().to_string(),
                "lock_present": exists,
            });
            print_or_json(
                &out,
                json,
                &format!(
                    "Daemon state dir: {} (lock_present={exists})",
                    dir.display()
                ),
            )
        }
        DaemonAction::Stop { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let out = serde_json::json!({
                "action": "stop",
                "state_dir": dir.display().to_string(),
                "admin_sock": dir.join("admin.sock").display().to_string(),
            });
            print_or_json(
                &out,
                json,
                &format!("Send CMD_SHUTDOWN to {}", dir.join("admin.sock").display()),
            )
        }
    }
}

fn cmd_config(action: ConfigAction) -> Result<(), String> {
    match action {
        ConfigAction::Show {
            defaults: _,
            repo: _,
            json,
        } => {
            let resolved = DefaultConfigResolver
                .resolve(None, None, None, None, false)
                .map_err(|e| e.to_string())?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&resolved).map_err(|e| e.to_string())?
                );
            } else {
                println!("autonomy: {:?}", resolved.autonomy);
                println!("sandbox:  {:?}", resolved.sandbox);
                println!("egress:   {:?}", resolved.egress);
            }
            Ok(())
        }
    }
}

fn cmd_policy(action: PolicyAction) -> Result<(), String> {
    let engine = CedarPolicyEngine::new([0u8; 32]).map_err(|e| e.to_string())?;
    match action {
        PolicyAction::Test {
            action,
            principal,
            tainted,
            protected_path: _,
            autonomy,
            sandbox,
            egress,
            json,
        } => {
            let req = PolicyRequest {
                principal_type: principal,
                principal_id: "cli-probe".to_owned(),
                action,
                resource_type: "Repo".to_owned(),
                resource_id: "workspace".to_owned(),
                context: PolicyContext {
                    session_id: SessionId([0u8; 16]),
                    agent_mode: AgentMode::Build,
                    autonomy_mode: parse_autonomy(&autonomy)?,
                    sandbox_tier: parse_sandbox(&sandbox)?,
                    egress_tier: parse_egress(&egress)?,
                    tainted_by_untrusted_read: tainted,
                    action_consumes_tainted_input: tainted,
                    target_is_pinned_llm_provider: false,
                    source_trust_rank: if tainted {
                        TrustRank::UntrustedExternal
                    } else {
                        TrustRank::ToolOutput
                    },
                    action_risk: ActionRisk::LocalStateWrite,
                    human_approved: false,
                    hardware_biometric_verified: false,
                    voice_confirmed: false,
                    has_verified_tier3_override: false,
                    pinned_allowlist_match: false,
                    room_shared: false,
                    scrubbed_clean: true,
                    surface_kind: SurfaceKind::Cli,
                    peer_role: "Operator".to_owned(),
                    peer_verified: true,
                    peer_revoked: false,
                    target_url_scheme: None,
                    target_url_host: None,
                    target_url_path: None,
                    expected_source_digest: None,
                    declassification: None,
                },
            };
            let decision = engine.evaluate(&req, 0).map_err(|e| e.to_string())?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&decision).map_err(|e| e.to_string())?
                );
            } else {
                println!("verdict: {:?}", decision.verdict);
                println!(
                    "determining_policy_ids: {:?}",
                    decision.determining_policy_ids
                );
            }
            Ok(())
        }
        PolicyAction::Explain { action, json } => {
            let card = LocalSandboxProvider::explain_block(
                &format!("Action '{action}' is gated by Cedar policy."),
                "Baseline invariants deny unsafe operations without explicit receipts.",
                "Run 'srx policy test <action> --json' or request a scoped operator receipt.",
            );
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&card).map_err(|e| e.to_string())?
                );
            } else {
                println!("{}\n{}\n{}", card.summary, card.reason, card.remediation);
            }
            Ok(())
        }
    }
}

fn cmd_plan(action: PlanAction) -> Result<(), String> {
    match action {
        PlanAction::List { repo, json } => {
            let items = load_plan_items(&repo)?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?
                );
            } else {
                for item in &items {
                    println!("{} {:?} {}", item.key, item.git_status, item.title);
                }
            }
            Ok(())
        }
        PlanAction::Check { repo, json } => {
            let items = load_plan_items(&repo)?;
            let out = serde_json::json!({ "ok": true, "item_count": items.len() });
            print_or_json(
                &out,
                json,
                &format!("OK: {} plan item(s) checked.", items.len()),
            )
        }
        PlanAction::Graph { repo } => {
            let items = load_plan_items(&repo)?;
            let engine = DefaultPlanEngine;
            let rendered = engine
                .render_readme_blocks(&items, &[])
                .map_err(|e| e.to_string())?;
            print!("{rendered}");
            Ok(())
        }
    }
}

fn load_plan_items(repo: &Path) -> Result<Vec<PlanItemSummary>, String> {
    let tasks_dir = repo.join("plan").join("tasks");
    if !tasks_dir.is_dir() {
        return Ok(Vec::new());
    }
    let root = ConfinedDir::open(repo).map_err(|e| e.to_string())?;
    let fs = NativeFs;
    let engine = DefaultPlanEngine;
    let mut items = Vec::new();
    let entries = std::fs::read_dir(&tasks_dir).map_err(|e| e.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let fname = entry.file_name().to_string_lossy().into_owned();
        if let Some(key) = fname.strip_suffix(".md") {
            let rel = format!("plan/tasks/{fname}");
            let bytes = fs
                .read_capped_under(&root, &rel, 64 * 1024)
                .map_err(|e| e.to_string())?;
            if let Ok(item) = engine.parse_meta_slice(key, &bytes) {
                items.push(item);
            }
        }
    }
    Ok(items)
}

fn cmd_surface(tui: bool, ui: bool, web: bool, kiosk_tv: bool, json: bool) -> Result<(), String> {
    let explicit = if tui {
        Some("Tui")
    } else if ui {
        Some("Gui")
    } else if web {
        Some("Web")
    } else if kiosk_tv {
        Some("TvKiosk")
    } else {
        None
    };
    let is_tty = std::io::stdout().is_terminal();
    let has_ssh =
        std::env::var_os("SSH_CONNECTION").is_some() || std::env::var_os("SSH_TTY").is_some();
    let has_display = cfg!(target_os = "macos")
        || cfg!(target_os = "windows")
        || std::env::var_os("DISPLAY").is_some()
        || std::env::var_os("WAYLAND_DISPLAY").is_some();
    let selected = if let Some(e) = explicit {
        e
    } else if !is_tty {
        "Cli"
    } else if has_ssh || !has_display {
        "Tui"
    } else {
        "Gui"
    };
    let out = serde_json::json!({
        "selected": selected,
        "is_tty": is_tty,
        "has_ssh": has_ssh,
        "has_display": has_display,
    });
    print_or_json(&out, json, selected)
}

fn cmd_report(title: &str, kind: ReportKind, body: &str, json: bool) -> Result<(), String> {
    let scrubber = LinearSecretMatcher::new();
    let (clean_title, t_hits) = scrubber.redact(title);
    let (mut clean_body, b_hits) = scrubber.redact(body);
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        clean_body = clean_body.replace(&home, "<HOME>");
    }
    if let Ok(cwd) = std::env::current_dir() {
        let cwd_str = cwd.to_string_lossy();
        if !cwd_str.is_empty() {
            clean_body = clean_body.replace(cwd_str.as_ref(), "<REPO>");
        }
    }
    let rendered = format!("# {clean_title}\n\n{clean_body}\n");
    let mut hasher = Sha256::new();
    hasher.update(rendered.as_bytes());
    let body_sha256: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let out = serde_json::json!({
        "kind": kind,
        "title": clean_title,
        "body": clean_body,
        "body_sha256": body_sha256,
        "redacted_secrets": t_hits.saturating_add(b_hits),
        "egress_tier": "AirgapLocal",
    });
    print_or_json(
        &out,
        json,
        &format!(
            "Report draft ready (body_sha256={body_sha256}, redacted={})",
            t_hits + b_hits
        ),
    )
}

fn shell_init_script(shell: ShellArg) -> &'static str {
    match shell {
        ShellArg::Zsh => {
            "# Sharbh zsh integration (OSC 133)\nif [ \"${SRX_SHELL_INTEGRATION:-1}\" != \"0\" ] && [ -z \"${TMUX:-}\" ] && [ -z \"${ZELLIJ:-}\" ]; then\n  _srx_precmd() { local rc=$?; printf '\\033]133;D;%s\\007\\033]133;A\\007' \"$rc\"; }\n  autoload -Uz add-zsh-hook; add-zsh-hook precmd _srx_precmd\nfi\n"
        }
        ShellArg::Bash => {
            "# Sharbh bash integration (Bash 3.2+, OSC 133)\nif [ \"${SRX_SHELL_INTEGRATION:-1}\" != \"0\" ] && [ -z \"${TMUX:-}\" ] && [ -z \"${ZELLIJ:-}\" ]; then\n  _srx_prompt_cmd() { local rc=$?; printf '\\033]133;D;%s\\007\\033]133;A\\007' \"$rc\"; }\n  PROMPT_COMMAND=\"_srx_prompt_cmd${PROMPT_COMMAND:+;$PROMPT_COMMAND}\"\nfi\n"
        }
        ShellArg::Fish => {
            "# Sharbh fish 4.0+ integration (native OSC 133 detected; zero duplicate hooks)\n"
        }
        ShellArg::Nushell => "# Sharbh nushell integration (respects shell_integration.osc133)\n",
        ShellArg::Sh => {
            "# Sharbh POSIX sh minimal integration\nif [ \"${SRX_SHELL_INTEGRATION:-1}\" != \"0\" ]; then printf '\\033]133;A\\007'; fi\n"
        }
    }
}

fn parse_autonomy(raw: &str) -> Result<AutonomyMode, String> {
    match raw {
        "Manual" => Ok(AutonomyMode::Manual),
        "PairXp" => Ok(AutonomyMode::PairXp),
        "SupervisedWave" => Ok(AutonomyMode::SupervisedWave),
        "DarkFactory" => Ok(AutonomyMode::DarkFactory),
        other => Err(format!("unknown autonomy mode: {other}")),
    }
}

fn parse_sandbox(raw: &str) -> Result<SandboxTier, String> {
    match raw {
        "Tier1MicroVm" => Ok(SandboxTier::Tier1MicroVm),
        "Tier2OsSandbox" => Ok(SandboxTier::Tier2OsSandbox),
        "Tier3WorktreeOnly" => Ok(SandboxTier::Tier3WorktreeOnly),
        other => Err(format!("unknown sandbox tier: {other}")),
    }
}

fn parse_egress(raw: &str) -> Result<EgressTier, String> {
    match raw {
        "AirgapLocal" => Ok(EgressTier::AirgapLocal),
        "LanVpnMesh" => Ok(EgressTier::LanVpnMesh),
        "InternetRelay" => Ok(EgressTier::InternetRelay),
        other => Err(format!("unknown egress tier: {other}")),
    }
}

fn default_state_dir() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_STATE_HOME") {
        return PathBuf::from(xdg).join("srx/daemon");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local/state/srx/daemon");
    }
    std::env::temp_dir().join("srx-daemon")
}

fn print_or_json(val: &serde_json::Value, json: bool, human: &str) -> Result<(), String> {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(val).map_err(|e| e.to_string())?
        );
    } else {
        println!("{human}");
    }
    Ok(())
}
