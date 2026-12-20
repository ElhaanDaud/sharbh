//! Fail-closed sensible-defaults config resolver (`K-INV-13`) and env-ref validator (`KRN-FF-01`).

use crate::{AutonomyMode, ConfigLayer, EgressTier, KernelError, SandboxTier};
use serde::{Deserialize, Serialize};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};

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
        ]
    }
}

fn apply_layer(
    axes: &mut SecurityAxes,
    raw_json: &str,
    repo_tighten_only: bool,
) -> Result<(), KernelError> {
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
