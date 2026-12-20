#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Scriptable Sharbh CLI (`srx`).

use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;
use sha2::{Digest, Sha256};
use srx_icons::theme::{
    AnsiTokens, OutputCapability, ResolveInput, ResolvedTheme, TOKENS_SCHEMA_SHA256, ThemeResolver,
    detect_output_capability, format_safety_capsule_line,
};
use srx_icons::{DefaultIconRegistry, IconMode, IconRegistry};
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
    /// Override active built-in theme slug (e.g. dark, light, hc-dark, parchment, oled).
    #[arg(long, global = true)]
    theme: Option<String>,
    /// Explicitly enable or disable CVD-safe signal colors.
    #[arg(long, global = true)]
    cvd_safe: Option<bool>,
    /// Force ASCII-only status icons.
    #[arg(long, global = true)]
    ascii_icons: bool,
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

struct CliThemeContext {
    resolved: ResolvedTheme,
    output_cap: OutputCapability,
    icon_mode: IconMode,
    font_profile: String,
    legacy_icons_theme_warning: bool,
    rejected_repo_style_keys: Vec<String>,
}

fn load_toml_file(path: &Path) -> Option<toml::Value> {
    use std::io::Read;
    const MAX_USER_CFG_BYTES: u64 = 256 * 1024;
    let file = std::fs::File::open(path).ok()?;
    let mut buf = Vec::new();
    file.take(MAX_USER_CFG_BYTES + 1)
        .read_to_end(&mut buf)
        .ok()?;
    if (buf.len() as u64) > MAX_USER_CFG_BYTES {
        return None;
    }
    let raw = std::str::from_utf8(&buf).ok()?;
    toml::from_str::<toml::Value>(raw).ok()
}

fn load_confined_repo_toml(
    repo_root: &Path,
    rel_path: &str,
    max_bytes: u64,
) -> Option<toml::Value> {
    let dir = ConfinedDir::open(repo_root).ok()?;
    let bytes = NativeFs.read_capped_under(&dir, rel_path, max_bytes).ok()?;
    let raw = std::str::from_utf8(&bytes).ok()?;
    toml::from_str::<toml::Value>(raw).ok()
}

fn user_config_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("srx/config.toml"));
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        return Some(PathBuf::from(home).join(".config/srx/config.toml"));
    }
    None
}

fn resolve_cli_theme(
    cli_theme: Option<&str>,
    cli_cvd_safe: Option<bool>,
    ascii_icons: bool,
    repo_dir: Option<&Path>,
) -> CliThemeContext {
    let no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    let term = std::env::var("TERM").ok();
    let colorterm = std::env::var("COLORTERM").ok();
    let env_srx_theme = std::env::var("SRX_THEME").ok().filter(|s| !s.is_empty());

    let mut user_global_theme: Option<String> = None;
    let mut user_cvd_safe: Option<bool> = None;
    let mut auto_hc = true;
    let mut legacy_icons_theme_warning = false;
    let mut font_profile = "system-native".to_owned();

    if let Some(cfg_path) = user_config_path()
        && let Some(val) = load_toml_file(&cfg_path)
    {
        if let Some(theme_tbl) = val.get("theme").and_then(toml::Value::as_table) {
            if let Some(s) = theme_tbl.get("theme").and_then(toml::Value::as_str) {
                user_global_theme = Some(s.to_owned());
            }
            if let Some(b) = theme_tbl.get("cvd_safe").and_then(toml::Value::as_bool) {
                user_cvd_safe = Some(b);
            }
            if let Some(b) = theme_tbl.get("auto_hc").and_then(toml::Value::as_bool) {
                auto_hc = b;
            }
        }
        if user_global_theme.is_none()
            && let Some(icons_tbl) = val.get("icons").and_then(toml::Value::as_table)
            && let Some(legacy) = icons_tbl.get("theme").and_then(toml::Value::as_str)
        {
            user_global_theme = Some(legacy.to_owned());
            legacy_icons_theme_warning = true;
        }
        if let Some(fonts_tbl) = val.get("fonts").and_then(toml::Value::as_table)
            && let Some(raw_profile) = fonts_tbl.get("font_profile").and_then(toml::Value::as_str)
        {
            font_profile = match raw_profile {
                "system-native" => "system-native".to_owned(),
                "sharbh-go" => "sharbh-go".to_owned(),
                _ => "custom".to_owned(),
            };
        }
    }

    let mut rejected_repo_style_keys = Vec::new();
    let repo_root = repo_dir
        .map(Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok());
    if let Some(root) = repo_root
        && let Some(val) = load_confined_repo_toml(&root, ".srx/config.toml", 64 * 1024)
    {
        let scrubber = LinearSecretMatcher::new();
        let mut push_rejected = |key: &str| {
            let (clean, _) = scrubber.redact(key);
            rejected_repo_style_keys.push(clean);
        };
        if val.get("theme").is_some() {
            push_rejected("theme");
        }
        if val.get("fonts").is_some() {
            push_rejected("fonts");
        }
        if let Some(icons_tbl) = val.get("icons").and_then(toml::Value::as_table) {
            if icons_tbl.contains_key("theme") {
                push_rejected("icons.theme");
            }
            if icons_tbl.get("mode").and_then(toml::Value::as_str) == Some("nerd-font") {
                push_rejected("icons.mode");
            }
            if icons_tbl
                .get("reduced_motion")
                .and_then(toml::Value::as_str)
                == Some("never")
            {
                push_rejected("icons.reduced_motion");
            }
        }
    }

    let explicit_cvd_safe = cli_cvd_safe.or(user_cvd_safe);
    let resolved = ThemeResolver::resolve(ResolveInput {
        org_mdm_locked: None,
        os_high_contrast: false,
        auto_hc,
        cli_theme,
        env_srx_theme: env_srx_theme.as_deref(),
        user_global: user_global_theme.as_deref(),
        org_mdm_default: None,
        os_prefers_dark: Some(true),
        explicit_cvd_safe,
    });
    let output_cap = detect_output_capability(no_color, term.as_deref(), colorterm.as_deref());
    let icon_mode = IconMode::resolve(ascii_icons, term.as_deref(), no_color, false);

    CliThemeContext {
        resolved,
        output_cap,
        icon_mode,
        font_profile,
        legacy_icons_theme_warning,
        rejected_repo_style_keys,
    }
}

fn theme_telemetry_json(ctx: &CliThemeContext) -> serde_json::Value {
    serde_json::json!({
        "theme_id": ctx.resolved.selection.id.slug(),
        "cvd_safe": ctx.resolved.selection.cvd_safe,
        "output_capability": format!("{:?}", ctx.output_cap),
        "tokens_schema_sha256": TOKENS_SCHEMA_SHA256,
        "font_profile": ctx.font_profile,
        "deprecated_alias": ctx.resolved.deprecated_alias,
        "legacy_icons_theme_warning": ctx.legacy_icons_theme_warning,
        "fallback_reason": ctx.resolved.fallback_reason,
        "safety_capsule_lock_enforced": true,
        "rejected_repo_style_keys": ctx.rejected_repo_style_keys,
    })
}

fn run(cli: Cli) -> Result<(), String> {
    let repo_hint = match &cli.command {
        Commands::Config {
            action: ConfigAction::Show { repo, .. },
        } => repo.as_deref(),
        _ => None,
    };
    let theme_ctx = resolve_cli_theme(
        cli.theme.as_deref(),
        cli.cvd_safe,
        cli.ascii_icons,
        repo_hint,
    );
    match cli.command {
        Commands::Doctor { json, sarif } => cmd_doctor(json, sarif, &theme_ctx),
        Commands::Daemon { action } => cmd_daemon(action),
        Commands::Config { action } => cmd_config(action, &theme_ctx),
        Commands::Policy { action } => cmd_policy(action, &theme_ctx),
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

fn cmd_doctor(json: bool, sarif: bool, theme_ctx: &CliThemeContext) -> Result<(), String> {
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
        let mut doc = serde_json::to_value(&report).map_err(|e| e.to_string())?;
        if let Some(obj) = doc.as_object_mut() {
            obj.insert("theme".to_owned(), theme_telemetry_json(theme_ctx));
        }
        println!(
            "{}",
            serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?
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
    println!(
        "  theme:              {}",
        theme_ctx.resolved.selection.id.slug()
    );
    println!(
        "  cvd_safe:           {}",
        theme_ctx.resolved.selection.cvd_safe
    );
    println!("  output_capability:  {:?}", theme_ctx.output_cap);
    println!("  tokens_sha256:      {}", TOKENS_SCHEMA_SHA256);
    println!("  font_profile:       {}", theme_ctx.font_profile);
    println!("  safety_lock:        true");
    if theme_ctx.resolved.deprecated_alias {
        println!("  warn:               deprecated theme alias used (prefer hc-dark/hc-light)");
    }
    if theme_ctx.legacy_icons_theme_warning {
        println!("  warn:               legacy [icons].theme used (move to [theme].theme)");
    }
    if let Some(reason) = theme_ctx.resolved.fallback_reason {
        println!("  fallback_reason:    {reason}");
    }
    if !theme_ctx.rejected_repo_style_keys.is_empty() {
        println!(
            "  rejected_repo_keys: {}",
            theme_ctx.rejected_repo_style_keys.join(", ")
        );
    }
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

fn cmd_config(action: ConfigAction, theme_ctx: &CliThemeContext) -> Result<(), String> {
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
                println!("theme:    {}", theme_ctx.resolved.selection.id.slug());
                println!("cvd_safe: {}", theme_ctx.resolved.selection.cvd_safe);
                println!("output:   {:?}", theme_ctx.output_cap);
                println!("tokens:   {TOKENS_SCHEMA_SHA256}");
                if !theme_ctx.rejected_repo_style_keys.is_empty() {
                    println!(
                        "rejected_repo_keys: {}",
                        theme_ctx.rejected_repo_style_keys.join(", ")
                    );
                }
            }
            Ok(())
        }
    }
}

fn cmd_policy(action: PolicyAction, theme_ctx: &CliThemeContext) -> Result<(), String> {
    let engine = CedarPolicyEngine::new([0u8; 32]).map_err(|e| e.to_string())?;
    let icons = DefaultIconRegistry::new();
    match action {
        PolicyAction::Test {
            action,
            principal,
            tainted,
            protected_path,
            autonomy,
            sandbox,
            egress,
            json,
        } => {
            let req = PolicyRequest {
                principal_type: principal,
                principal_id: "cli-probe".to_owned(),
                action,
                resource_type: if protected_path {
                    "File".to_owned()
                } else {
                    "Repo".to_owned()
                },
                resource_id: if protected_path {
                    ".git/config".to_owned()
                } else {
                    "workspace".to_owned()
                },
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
                let spec = theme_ctx.resolved.spec;
                let fail_color = AnsiTokens::project_role(
                    spec.ansi.role_fail,
                    spec.chrome.status_fail,
                    spec.ansi.palette256_indices[spec.ansi.role_fail.max(0) as usize],
                    theme_ctx.output_cap,
                );
                let pass_color = AnsiTokens::project_role(
                    spec.ansi.role_pass,
                    spec.chrome.status_pass,
                    spec.ansi.palette256_indices[spec.ansi.role_pass.max(0) as usize],
                    theme_ctx.output_cap,
                );
                let (marker, glyph, color) =
                    if matches!(decision.verdict, srx_policy::PolicyVerdict::Forbid { .. }) {
                        (
                            "BLOCKED",
                            icons.text_symbol("verify-fail", theme_ctx.icon_mode),
                            fail_color,
                        )
                    } else if tainted {
                        (
                            "TAINTED",
                            icons.text_symbol("context-tainted", theme_ctx.icon_mode),
                            fail_color,
                        )
                    } else {
                        (
                            "PERMIT",
                            icons.text_symbol("verify-pass", theme_ctx.icon_mode),
                            pass_color,
                        )
                    };
                println!(
                    "{}",
                    format_safety_capsule_line(
                        marker,
                        glyph,
                        &format!("verdict: {:?}", decision.verdict),
                        color,
                        theme_ctx.output_cap,
                    )
                );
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
                let spec = theme_ctx.resolved.spec;
                let fail_color = AnsiTokens::project_role(
                    spec.ansi.role_fail,
                    spec.chrome.status_fail,
                    spec.ansi.palette256_indices[spec.ansi.role_fail.max(0) as usize],
                    theme_ctx.output_cap,
                );
                let glyph = icons.text_symbol("verify-fail", theme_ctx.icon_mode);
                println!(
                    "{}\n{}\n{}",
                    format_safety_capsule_line(
                        "BLOCKED",
                        glyph,
                        &card.summary,
                        fail_color,
                        theme_ctx.output_cap,
                    ),
                    card.reason,
                    card.remediation
                );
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
            let diags = DefaultPlanEngine.validate_graph(&items, &[]);
            if !diags.is_empty() {
                if json {
                    let out = serde_json::json!({
                        "ok": false,
                        "item_count": items.len(),
                        "diagnostics": diags.len(),
                        "errors": diags,
                    });
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
                    );
                }
                return Err(format!("plan check found {} diagnostic(s)", diags.len()));
            }
            let out = serde_json::json!({
                "ok": true,
                "item_count": items.len(),
                "diagnostics": diags.len(),
            });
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
    let (mut clean_title, t_hits) = scrubber.redact(title);
    let (mut clean_body, b_hits) = scrubber.redact(body);
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        clean_title = clean_title.replace(&home, "<HOME>");
        clean_body = clean_body.replace(&home, "<HOME>");
    }
    if let Ok(cwd) = std::env::current_dir() {
        let cwd_str = cwd.to_string_lossy();
        if !cwd_str.is_empty() {
            clean_title = clean_title.replace(cwd_str.as_ref(), "<REPO>");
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
