//! Fail-closed sensible-defaults config resolver (`K-INV-13`) and env-ref validator (`KRN-FF-01`).

use crate::{AutonomyMode, ConfigLayer, EgressTier, KernelError, SandboxTier};
use serde::{Deserialize, Serialize};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use std::collections::{BTreeMap, BTreeSet};

/// Built-in slash command names that user aliases cannot shadow.
pub const RESERVED_SWARM_COMMANDS: &[&str] = &[
    "hyperplan",
    "brainstorm",
    "map",
    "scout",
    "work",
    "loop",
    "goal",
    "plan",
    "review",
    "help",
    "quit",
    "exit",
    "status",
    "diff",
    "apply",
    "discard",
    "config",
    "audit",
    "roles",
    "presets",
    "aliases",
];

const FORBIDDEN_ALIAS_FLAGS: &[&str] = &[
    "--autonomy",
    "--sandbox",
    "--egress",
    "--tier3-override",
    "--tier3_override",
    "--no-verify",
    "--no-gpg-sign",
    "--allow-untrusted",
];

/// Named `ModelIntent` preset profile under `ConfigLayer::UserGlobal`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelPresetProfile {
    pub primary: String,
    #[serde(default)]
    pub rotation: Vec<String>,
    #[serde(default)]
    pub max_cost_micro_usd: Option<u64>,
}

/// Optional disabled-by-default swarm role toggles (`Observer` and `Council`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwarmRoleToggles {
    #[serde(default)]
    pub observer: bool,
    #[serde(default)]
    pub council: bool,
}

/// User-global swarm configuration (`~/.config/srx/config.toml`).
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserGlobalSwarmConfig {
    #[serde(default)]
    pub active_preset: Option<String>,
    #[serde(default)]
    pub aliases: BTreeMap<String, String>,
    #[serde(default)]
    pub presets: BTreeMap<String, ModelPresetProfile>,
    #[serde(default)]
    pub roles: SwarmRoleToggles,
    #[serde(default)]
    pub org_locked_aliases: bool,
}

fn is_valid_alias_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 32 {
        return false;
    }
    bytes[0].is_ascii_lowercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-' || *b == b'_')
}

fn is_valid_model_id(model: &str) -> bool {
    !model.is_empty()
        && model.len() <= 128
        && !model.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn alias_target_head(expansion: &str) -> Option<&str> {
    let trimmed = expansion.trim();
    let rest = trimmed.strip_prefix('/')?;
    let head = rest.split_whitespace().next()?;
    if head.is_empty() { None } else { Some(head) }
}

/// Validates user-global `[aliases]`, `[presets]`, and `[roles]` tables (`V-SWM-06`).
pub fn validate_user_global_swarm_config(cfg: &UserGlobalSwarmConfig) -> Result<(), KernelError> {
    for (name, expansion) in &cfg.aliases {
        if !is_valid_alias_name(name) {
            return Err(KernelError::ConfigWeakenDenied(format!(
                "invalid alias name `{name}`"
            )));
        }
        if RESERVED_SWARM_COMMANDS.contains(&name.as_str()) {
            return Err(KernelError::ConfigWeakenDenied(format!(
                "alias `{name}` shadows reserved command"
            )));
        }
        let trimmed = expansion.trim();
        if !trimmed.starts_with('/') {
            return Err(KernelError::ConfigWeakenDenied(format!(
                "alias `{name}` must start with `/`"
            )));
        }
        for tok in trimmed.split_whitespace() {
            let flag = tok.split('=').next().unwrap_or(tok);
            if FORBIDDEN_ALIAS_FLAGS.contains(&flag) {
                return Err(KernelError::ConfigWeakenDenied(format!(
                    "alias `{name}` contains forbidden flag `{flag}`"
                )));
            }
        }
    }

    // Enforce alias indirection depth <= 1 and zero cycles.
    for (name, expansion) in &cfg.aliases {
        let mut hops = 0usize;
        let mut seen = BTreeSet::new();
        seen.insert(name.as_str());
        let mut current = expansion.as_str();
        while let Some(target) = alias_target_head(current) {
            let Some(next) = cfg.aliases.get(target) else {
                break;
            };
            if !seen.insert(target) {
                return Err(KernelError::ConfigWeakenDenied(format!(
                    "alias cycle involving `{name}` -> `{target}`"
                )));
            }
            hops += 1;
            if hops > 1 {
                return Err(KernelError::ConfigWeakenDenied(format!(
                    "alias `{name}` exceeds max indirection depth 1"
                )));
            }
            current = next.as_str();
        }
    }

    for (preset_name, profile) in &cfg.presets {
        if preset_name.is_empty() || !is_valid_model_id(&profile.primary) {
            return Err(KernelError::ConfigWeakenDenied(format!(
                "invalid preset `{preset_name}` primary model"
            )));
        }
        let mut seen = BTreeSet::new();
        seen.insert(profile.primary.as_str());
        for rot in &profile.rotation {
            if !is_valid_model_id(rot) {
                return Err(KernelError::ConfigWeakenDenied(format!(
                    "invalid rotation model `{rot}` in preset `{preset_name}`"
                )));
            }
            if !seen.insert(rot.as_str()) {
                return Err(KernelError::ConfigWeakenDenied(format!(
                    "duplicate model `{rot}` in preset `{preset_name}`"
                )));
            }
        }
    }

    if let Some(ref active) = cfg.active_preset
        && !cfg.presets.contains_key(active)
    {
        return Err(KernelError::ConfigWeakenDenied(format!(
            "active_preset `{active}` is not defined"
        )));
    }

    Ok(())
}

/// Expands a leading `/alias` command using `ConfigLayer::UserGlobal` rules.
/// Returns `Ok(None)` when the command does not match a configured alias.
pub fn expand_user_alias(
    input: &str,
    cfg: &UserGlobalSwarmConfig,
    org_mdm_locks_aliases: bool,
) -> Result<Option<(String, String)>, KernelError> {
    let trimmed = input.trim();
    let Some(without_slash) = trimmed.strip_prefix('/') else {
        return Ok(None);
    };
    let mut parts = without_slash.splitn(2, char::is_whitespace);
    let head = parts.next().unwrap_or("");
    let rest = parts.next().map(str::trim).unwrap_or("");
    let Some(raw_target) = cfg.aliases.get(head) else {
        return Ok(None);
    };
    if org_mdm_locks_aliases || cfg.org_locked_aliases {
        return Err(KernelError::ConfigWeakenDenied(
            "aliases locked by OrgMdm".into(),
        ));
    }
    validate_user_global_swarm_config(cfg)?;

    let mut expanded = raw_target.trim().to_owned();
    if let Some(hop_head) = alias_target_head(&expanded)
        && let Some(hop_target) = cfg.aliases.get(hop_head)
    {
        let hop_rest = expanded
            .trim()
            .strip_prefix('/')
            .and_then(|s| s.split_once(char::is_whitespace))
            .map(|(_, r)| r.trim())
            .unwrap_or("");
        expanded = if hop_rest.is_empty() {
            hop_target.trim().to_owned()
        } else {
            format!("{} {hop_rest}", hop_target.trim())
        };
    }

    if !rest.is_empty() {
        expanded.push(' ');
        expanded.push_str(rest);
    }
    Ok(Some((head.to_owned(), expanded)))
}

/// Effective three-axis control posture resolved across closed `ConfigLayer` precedence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecurityAxes {
    pub autonomy: AutonomyMode,
    pub sandbox: SandboxTier,
    pub egress: EgressTier,
}

impl Default for SecurityAxes {
    fn default() -> Self {
        Self {
            autonomy: AutonomyMode::PairXp,
            sandbox: SandboxTier::Tier2OsSandbox,
            egress: EgressTier::AirgapLocal,
        }
    }
}

/// Loads OS root-owned MDM policy (`ConfigLayer::OrgMdm = 4`).
pub trait MdmPolicyLoader: Send + Sync {
    fn load_org_policy(&self) -> Result<Option<String>, KernelError>;
}

pub trait ConfigResolver: Send + Sync {
    fn resolve(
        &self,
        org_mdm_jcs: Option<&str>,
        cli_jcs: Option<&str>,
        trusted_repo_head_jcs: Option<&str>,
        user_global_jcs: Option<&str>,
        repo_trusted: bool,
    ) -> Result<SecurityAxes, KernelError>;
    fn explain_defaults(&self) -> Vec<(String, String, ConfigLayer)>;
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct PartialConfig {
    autonomy: Option<String>,
    sandbox: Option<String>,
    egress: Option<String>,
    tier3_override: Option<serde_json::Value>,
    #[serde(rename = "llm.base_url")]
    llm_base_url: Option<serde_json::Value>,
    #[serde(rename = "mcp.endpoints")]
    mcp_endpoints: Option<serde_json::Value>,
    #[serde(rename = "telemetry.otlp.enabled")]
    telemetry_otlp_enabled: Option<bool>,
    #[serde(rename = "hooks.fail_closed")]
    hooks_fail_closed: Option<bool>,
    theme: Option<serde_json::Value>,
    fonts: Option<serde_json::Value>,
    #[serde(rename = "icons.theme")]
    icons_theme: Option<serde_json::Value>,
    #[serde(rename = "icons.mode")]
    icons_mode: Option<String>,
    #[serde(rename = "icons.reduced_motion")]
    icons_reduced_motion: Option<String>,
    active_preset: Option<serde_json::Value>,
    aliases: Option<serde_json::Value>,
    presets: Option<serde_json::Value>,
    roles: Option<serde_json::Value>,
}

/// Default tighten-only configuration resolver.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultConfigResolver;

impl ConfigResolver for DefaultConfigResolver {
    fn resolve(
        &self,
        org_mdm_jcs: Option<&str>,
        cli_jcs: Option<&str>,
        trusted_repo_head_jcs: Option<&str>,
        user_global_jcs: Option<&str>,
        repo_trusted: bool,
    ) -> Result<SecurityAxes, KernelError> {
        let mut axes = SecurityAxes::default();

        if let Some(raw) = user_global_jcs {
            apply_layer(&mut axes, raw, false)?;
        }
        if repo_trusted && let Some(raw) = trusted_repo_head_jcs {
            apply_layer(&mut axes, raw, true)?;
        }
        if let Some(raw) = cli_jcs {
            apply_layer(&mut axes, raw, false)?;
        }
        if let Some(raw) = org_mdm_jcs {
            apply_layer(&mut axes, raw, false)?;
        }
        Ok(axes)
    }

    fn explain_defaults(&self) -> Vec<(String, String, ConfigLayer)> {
        vec![
            ("autonomy".into(), "PairXp".into(), ConfigLayer::BuiltIn),
            (
                "sandbox".into(),
                "Tier2OsSandbox".into(),
                ConfigLayer::BuiltIn,
            ),
            ("egress".into(), "AirgapLocal".into(), ConfigLayer::BuiltIn),
            (
                "hooks.fail_closed".into(),
                "true".into(),
                ConfigLayer::BuiltIn,
            ),
            (
                "telemetry.otlp.enabled".into(),
                "false".into(),
                ConfigLayer::BuiltIn,
            ),
            ("theme.theme".into(), "system".into(), ConfigLayer::BuiltIn),
            (
                "theme.cvd_safe".into(),
                "false".into(),
                ConfigLayer::BuiltIn,
            ),
            ("theme.auto_hc".into(), "true".into(), ConfigLayer::BuiltIn),
            (
                "fonts.font_profile".into(),
                "system-native".into(),
                ConfigLayer::BuiltIn,
            ),
        ]
    }
}

fn apply_layer(
    axes: &mut SecurityAxes,
    raw_json: &str,
    repo_tighten_only: bool,
) -> Result<(), KernelError> {
    if repo_tighten_only
        && let Ok(serde_json::Value::Object(map)) =
            serde_json::from_str::<serde_json::Value>(raw_json)
    {
        for key in map.keys() {
            if key == "theme"
                || key == "fonts"
                || key.starts_with("theme.")
                || key.starts_with("fonts.")
            {
                return Err(KernelError::ConfigWeakenDenied(key.clone()));
            }
        }
    }
    let parsed: PartialConfig = serde_json::from_str(raw_json)
        .map_err(|e| KernelError::ConfigWeakenDenied(format!("malformed config layer: {e}")))?;

    if repo_tighten_only {
        if parsed.tier3_override.is_some() {
            return Err(KernelError::ConfigWeakenDenied("tier3_override".into()));
        }
        if parsed.llm_base_url.is_some() {
            return Err(KernelError::ConfigWeakenDenied("llm.base_url".into()));
        }
        if parsed.mcp_endpoints.is_some() {
            return Err(KernelError::ConfigWeakenDenied("mcp.endpoints".into()));
        }
        if parsed.telemetry_otlp_enabled == Some(true) {
            return Err(KernelError::ConfigWeakenDenied(
                "telemetry.otlp.enabled".into(),
            ));
        }
        if parsed.hooks_fail_closed == Some(false) {
            return Err(KernelError::ConfigWeakenDenied("hooks.fail_closed".into()));
        }
        if parsed.theme.is_some() {
            return Err(KernelError::ConfigWeakenDenied("theme".into()));
        }
        if parsed.fonts.is_some() {
            return Err(KernelError::ConfigWeakenDenied("fonts".into()));
        }
        if parsed.icons_theme.is_some() {
            return Err(KernelError::ConfigWeakenDenied("icons.theme".into()));
        }
        if parsed.icons_mode.as_deref() == Some("nerd-font") {
            return Err(KernelError::ConfigWeakenDenied("icons.mode".into()));
        }
        if parsed.icons_reduced_motion.as_deref() == Some("never") {
            return Err(KernelError::ConfigWeakenDenied(
                "icons.reduced_motion".into(),
            ));
        }
        if parsed.active_preset.is_some() {
            return Err(KernelError::ConfigWeakenDenied("active_preset".into()));
        }
        if parsed.aliases.is_some() {
            return Err(KernelError::ConfigWeakenDenied("aliases".into()));
        }
        if parsed.presets.is_some() {
            return Err(KernelError::ConfigWeakenDenied("presets".into()));
        }
        if parsed.roles.is_some() {
            return Err(KernelError::ConfigWeakenDenied("roles".into()));
        }
    }

    if let Some(val) = parsed.autonomy.as_deref() {
        let next = match val {
            "Manual" => AutonomyMode::Manual,
            "PairXp" => AutonomyMode::PairXp,
            "SupervisedWave" => AutonomyMode::SupervisedWave,
            "DarkFactory" => AutonomyMode::DarkFactory,
            other => {
                return Err(KernelError::ConfigWeakenDenied(format!(
                    "unknown autonomy `{other}`"
                )));
            }
        };
        if repo_tighten_only && next > axes.autonomy {
            return Err(KernelError::ConfigWeakenDenied("autonomy".into()));
        }
        axes.autonomy = next;
    }

    if let Some(val) = parsed.sandbox.as_deref() {
        let next = match val {
            "Tier1MicroVm" => SandboxTier::Tier1MicroVm,
            "Tier2OsSandbox" => SandboxTier::Tier2OsSandbox,
            "Tier3WorktreeOnly" => SandboxTier::Tier3WorktreeOnly,
            other => {
                return Err(KernelError::ConfigWeakenDenied(format!(
                    "unknown sandbox `{other}`"
                )));
            }
        };
        // Higher discriminant is weaker confinement (Tier1 < Tier2 < Tier3).
        if repo_tighten_only && next > axes.sandbox {
            return Err(KernelError::ConfigWeakenDenied("sandbox".into()));
        }
        axes.sandbox = next;
    }

    if let Some(val) = parsed.egress.as_deref() {
        let next = match val {
            "AirgapLocal" => EgressTier::AirgapLocal,
            "LanVpnMesh" => EgressTier::LanVpnMesh,
            "InternetRelay" => EgressTier::InternetRelay,
            other => {
                return Err(KernelError::ConfigWeakenDenied(format!(
                    "unknown egress `{other}`"
                )));
            }
        };
        if repo_tighten_only && next > axes.egress {
            return Err(KernelError::ConfigWeakenDenied("egress".into()));
        }
        axes.egress = next;
    }

    Ok(())
}

/// Shared parsed style configuration across `OrgMdm`, `UserGlobal`, and untrusted repo layers (`INV-SURF-02`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleConfig {
    pub org_mdm_locked: Option<String>,
    pub org_mdm_locked_cvd_safe: Option<bool>,
    pub org_mdm_locked_auto_hc: Option<bool>,
    pub org_mdm_default: Option<String>,
    pub user_global_theme: Option<String>,
    pub user_cvd_safe: Option<bool>,
    pub auto_hc: bool,
    pub font_profile: String,
    pub legacy_icons_theme_warning: bool,
    pub rejected_repo_style_keys: Vec<String>,
}

impl Default for StyleConfig {
    fn default() -> Self {
        Self {
            org_mdm_locked: None,
            org_mdm_locked_cvd_safe: None,
            org_mdm_locked_auto_hc: None,
            org_mdm_default: None,
            user_global_theme: None,
            user_cvd_safe: None,
            auto_hc: true,
            font_profile: "system-native".to_owned(),
            legacy_icons_theme_warning: false,
            rejected_repo_style_keys: Vec::new(),
        }
    }
}

/// Parses `OrgMdm`, `UserGlobal`, and untrusted repo TOML layers into a [`StyleConfig`].
///
/// Repo style keys are always rejected and scrubbed with [`LinearSecretMatcher`].
/// Legacy `[icons].theme` is suppressed whenever `[theme]` contains any key.
pub fn parse_style_config_layers(
    org_mdm_toml: Option<&str>,
    user_global_toml: Option<&str>,
    repo_toml: Option<&str>,
) -> StyleConfig {
    let mut cfg = StyleConfig::default();

    if let Some(raw) = org_mdm_toml
        && let Ok(val) = toml::from_str::<toml::Value>(raw)
        && let Some(theme_tbl) = val.get("theme").and_then(toml::Value::as_table)
    {
        if let Some(s) = theme_tbl.get("locked").and_then(toml::Value::as_str) {
            cfg.org_mdm_locked = Some(s.to_owned());
        }
        if let Some(b) = theme_tbl
            .get("locked_cvd_safe")
            .and_then(toml::Value::as_bool)
        {
            cfg.org_mdm_locked_cvd_safe = Some(b);
        }
        if let Some(b) = theme_tbl
            .get("locked_auto_hc")
            .and_then(toml::Value::as_bool)
        {
            cfg.org_mdm_locked_auto_hc = Some(b);
        }
        if let Some(s) = theme_tbl.get("theme").and_then(toml::Value::as_str) {
            cfg.org_mdm_default = Some(s.to_owned());
        }
    }

    if let Some(raw) = user_global_toml
        && let Ok(val) = toml::from_str::<toml::Value>(raw)
    {
        let mut has_theme_table_entry = false;
        if let Some(theme_tbl) = val.get("theme").and_then(toml::Value::as_table) {
            has_theme_table_entry = !theme_tbl.is_empty();
            if let Some(s) = theme_tbl.get("theme").and_then(toml::Value::as_str) {
                cfg.user_global_theme = Some(s.to_owned());
            }
            if let Some(b) = theme_tbl.get("cvd_safe").and_then(toml::Value::as_bool) {
                cfg.user_cvd_safe = Some(b);
            }
            if let Some(b) = theme_tbl.get("auto_hc").and_then(toml::Value::as_bool) {
                cfg.auto_hc = b;
            }
        }
        if !has_theme_table_entry
            && let Some(icons_tbl) = val.get("icons").and_then(toml::Value::as_table)
            && let Some(legacy) = icons_tbl.get("theme").and_then(toml::Value::as_str)
        {
            cfg.user_global_theme = Some(legacy.to_owned());
            cfg.legacy_icons_theme_warning = true;
        }
        if let Some(fonts_tbl) = val.get("fonts").and_then(toml::Value::as_table)
            && let Some(raw_profile) = fonts_tbl.get("font_profile").and_then(toml::Value::as_str)
        {
            cfg.font_profile = match raw_profile {
                "system-native" => "system-native".to_owned(),
                "sharbh-go" => "sharbh-go".to_owned(),
                _ => "custom".to_owned(),
            };
        }
    }

    if let Some(raw) = repo_toml
        && let Ok(val) = toml::from_str::<toml::Value>(raw)
    {
        let scrubber = LinearSecretMatcher::new();
        let mut push_rejected = |key: &str| {
            let (clean, _) = scrubber.redact(key);
            if !cfg.rejected_repo_style_keys.contains(&clean) {
                cfg.rejected_repo_style_keys.push(clean);
            }
        };
        if let Some(root_tbl) = val.as_table() {
            for k in root_tbl.keys() {
                if k == "theme"
                    || k.starts_with("theme.")
                    || k == "fonts"
                    || k.starts_with("fonts.")
                {
                    push_rejected(k);
                }
            }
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

    cfg
}

/// Validates a `workspace_env_refs` entry so zero plaintext secrets enter SQLite (`KRN-FF-01`).
pub fn validate_workspace_env_ref(
    secret_backend: &str,
    secret_ref: &str,
) -> Result<(), KernelError> {
    if !matches!(secret_backend, "keychain" | "dpapi" | "oo7") {
        return Err(KernelError::ConfigWeakenDenied(format!(
            "unsupported secret backend `{secret_backend}`"
        )));
    }
    if secret_ref.is_empty()
        || secret_ref.len() > 256
        || secret_ref.contains(char::is_whitespace)
        || secret_ref.contains('=')
        || secret_ref.contains('\0')
    {
        return Err(KernelError::ConfigWeakenDenied(
            "invalid secret_ref syntax".into(),
        ));
    }
    let matcher = LinearSecretMatcher::new();
    if matcher.scan(secret_ref.as_bytes()) != ScrubStatus::Clean {
        return Err(KernelError::ConfigWeakenDenied(
            "plaintext secret detected in secret_ref".into(),
        ));
    }
    Ok(())
}
