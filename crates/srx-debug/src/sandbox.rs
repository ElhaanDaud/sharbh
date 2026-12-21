//! Debug adapter allowlist, workspace sandbox confinement, and DAP eval policy gate (`V-DBG-06`, `V-AGT-19`).

use crate::types::DebugError;
use sha2::{Digest, Sha256};
use srx_policy::{PolicyContext, PolicyEngine, PolicyRequest, PolicyVerdict};
use srx_proto::{ActionRisk, EgressTier, SandboxTier};
use srx_sandbox::{JailPlan, scrub_child_env};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Default allowlisted debug adapter executable basenames.
pub const DEFAULT_ALLOWED_ADAPTER_NAMES: &[&str] = &[
    "lldb-dap",
    "codelldb",
    "gdb",
    "delve",
    "dlv",
    "debugpy",
    "js-debug",
    "netcoredbg",
];

/// Shell interpreters permanently rejected as debug adapters.
const FORBIDDEN_ADAPTER_NAMES: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "fish",
    "dash",
    "cmd",
    "cmd.exe",
    "powershell",
    "powershell.exe",
    "pwsh",
];

/// Allowlist governing which debug adapter binaries `srx-debug` may launch.
#[derive(Clone, Debug, Default)]
pub struct AdapterAllowlist {
    allowed_basenames: BTreeSet<String>,
    pinned_paths: BTreeMap<PathBuf, Option<[u8; 32]>>,
}

impl AdapterAllowlist {
    /// Returns the fail-closed default allowlist containing known DAP adapters only.
    pub fn default_allowlist() -> Self {
        Self {
            allowed_basenames: DEFAULT_ALLOWED_ADAPTER_NAMES
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            pinned_paths: BTreeMap::new(),
        }
    }

    /// Explicitly pins one regular non-symlink adapter binary with optional SHA-256 digest.
    pub fn with_pinned_executable(
        mut self,
        path: PathBuf,
        expected_sha256: Option<[u8; 32]>,
    ) -> Self {
        self.pinned_paths.insert(path, expected_sha256);
        self
    }

    /// Validates that `adapter_path` is a non-symlink regular file on the allowlist.
    pub fn validate(&self, adapter_path: &Path) -> Result<PathBuf, DebugError> {
        if adapter_path.as_os_str().is_empty() {
            return Err(DebugError::AdapterNotAllowlisted(
                "adapter path is empty".to_owned(),
            ));
        }
        if adapter_path
            .components()
            .any(|c| matches!(c, Component::ParentDir))
        {
            return Err(DebugError::AdapterNotAllowlisted(format!(
                "adapter path contains parent traversal: {}",
                adapter_path.display()
            )));
        }
        let Some(base_os) = adapter_path.file_name() else {
            return Err(DebugError::AdapterNotAllowlisted(format!(
                "adapter path missing file name: {}",
                adapter_path.display()
            )));
        };
        let base = base_os.to_string_lossy().to_ascii_lowercase();
        let stripped = base.strip_suffix(".exe").unwrap_or(&base);
        if FORBIDDEN_ADAPTER_NAMES.contains(&base.as_str())
            || FORBIDDEN_ADAPTER_NAMES.contains(&stripped)
        {
            return Err(DebugError::AdapterNotAllowlisted(format!(
                "shell interpreter rejected as debug adapter: {base}"
            )));
        }

        let meta = fs::symlink_metadata(adapter_path).map_err(|e| {
            DebugError::AdapterNotAllowlisted(format!(
                "adapter binary unreadable {}: {e}",
                adapter_path.display()
            ))
        })?;
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            return Err(DebugError::AdapterNotAllowlisted(format!(
                "adapter path must be a regular non-symlink file: {}",
                adapter_path.display()
            )));
        }

        if let Some(expected_digest) = self.pinned_paths.get(adapter_path) {
            if let Some(expected) = expected_digest {
                let bytes = fs::read(adapter_path).map_err(|e| {
                    DebugError::AdapterNotAllowlisted(format!(
                        "read pinned adapter {} failed: {e}",
                        adapter_path.display()
                    ))
                })?;
                let actual: [u8; 32] = Sha256::digest(&bytes).into();
                if &actual != expected {
                    return Err(DebugError::AdapterNotAllowlisted(format!(
                        "pinned adapter SHA-256 mismatch: {}",
                        adapter_path.display()
                    )));
                }
            }
            return Ok(adapter_path.to_path_buf());
        }

        if self.allowed_basenames.contains(&base) || self.allowed_basenames.contains(stripped) {
            return Ok(adapter_path.to_path_buf());
        }

        Err(DebugError::AdapterNotAllowlisted(
            adapter_path.display().to_string(),
        ))
    }
}

/// Workspace-confined launch plan for a sandboxed local DAP adapter process.
#[derive(Clone, Debug)]
pub struct ConfinedAdapterPlan {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub jail_plan: JailPlan,
    pub sandbox_tier: SandboxTier,
    pub egress_tier: EgressTier,
}

/// Builds a workspace-confined [`JailPlan`] with scrubbed environment for a validated DAP adapter.
pub fn build_confined_adapter_plan(
    workspace_root: &Path,
    adapter_path: &Path,
    args: &[String],
    sandbox_tier: SandboxTier,
    egress_tier: EgressTier,
    allowlist: &AdapterAllowlist,
) -> Result<ConfinedAdapterPlan, DebugError> {
    if sandbox_tier == SandboxTier::Tier3WorktreeOnly {
        return Err(DebugError::PolicyDenied(
            "debug adapters cannot run in Tier3WorktreeOnly mode.".to_owned(),
        ));
    }
    let program = allowlist.validate(adapter_path)?;
    let ws_meta = fs::symlink_metadata(workspace_root).map_err(|e| {
        DebugError::WorkspaceEscape(format!(
            "workspace root unreadable {}: {e}",
            workspace_root.display()
        ))
    })?;
    if !ws_meta.file_type().is_dir() {
        return Err(DebugError::WorkspaceEscape(format!(
            "workspace root must be a directory: {}",
            workspace_root.display()
        )));
    }
    let canon_ws = fs::canonicalize(workspace_root).map_err(|e| {
        DebugError::WorkspaceEscape(format!(
            "canonicalize workspace root {} failed: {e}",
            workspace_root.display()
        ))
    })?;

    let mut command = Vec::with_capacity(args.len() + 1);
    command.push(program.to_string_lossy().into_owned());
    command.extend(args.iter().cloned());

    let mut explicit_env = BTreeMap::new();
    for (k, v) in std::env::vars() {
        if matches!(k.as_str(), "PATH" | "LANG" | "LC_ALL" | "TMPDIR" | "TERM") {
            explicit_env.insert(k, v);
        }
    }
    let clean_env = scrub_child_env(&explicit_env);

    let jail_plan = JailPlan {
        worktree_root: canon_ws.to_string_lossy().into_owned(),
        read_only_mounts: Vec::new(),
        command,
        clean_env,
        deny_network: egress_tier == EgressTier::AirgapLocal,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_unix_socket_dir: None,
        allow_metal: false,
        metal_cache_dir: None,
        restrict_socket_umask: true,
        stdio_piped: true,
        use_seatbelt_if_available: true,
    };

    Ok(ConfinedAdapterPlan {
        program,
        args: args.to_vec(),
        jail_plan,
        sandbox_tier,
        egress_tier,
    })
}

/// Returns `true` when a DAP eval expression attempts state mutation or file/process access.
pub fn is_mutating_or_sensitive_eval(expr: &str) -> bool {
    let lower = expr.trim().to_ascii_lowercase();
    const PATTERNS: &[&str] = &[
        "=",
        "set ",
        "call ",
        "exec(",
        "eval(",
        "system(",
        "os.system",
        "popen",
        "open(",
        "std::fs",
        "read_file",
        "write_file",
        "/etc/",
        ".ssh",
        ".env",
        "process.env",
        "env::var",
    ];
    for pat in PATTERNS {
        if *pat == "=" {
            // Permit pure equality comparisons (`==`, `!=`, `<=`, `>=`) while flagging assignment.
            let bytes = lower.as_bytes();
            for (i, &b) in bytes.iter().enumerate() {
                if b == b'=' {
                    let prev = if i > 0 { bytes[i - 1] } else { 0 };
                    let next = bytes.get(i + 1).copied().unwrap_or(0);
                    let is_cmp = matches!(prev, b'=' | b'!' | b'<' | b'>') || next == b'=';
                    if !is_cmp {
                        return true;
                    }
                }
            }
        } else if lower.contains(pat) {
            return true;
        }
    }
    false
}

/// Enforces `AgentPolicyGate` and approval rules for DAP `evaluate` expressions (`V-DBG-06`, `V-AGT-19`).
pub fn evaluate_dap_expression_policy(
    expr: &str,
    approval_granted: bool,
    policy: &dyn PolicyEngine,
    base_ctx: &PolicyContext,
    now_ns: i64,
) -> Result<(), DebugError> {
    let sensitive = is_mutating_or_sensitive_eval(expr);
    if sensitive && !approval_granted {
        return Err(DebugError::EvalMutationDenied(format!(
            "expression requires explicit approval: {expr}"
        )));
    }
    let mut ctx = base_ctx.clone();
    ctx.human_approved = approval_granted;
    ctx.action_risk = if sensitive {
        ActionRisk::DestructiveOrPrivilege
    } else {
        ActionRisk::ReadOnly
    };
    let req = PolicyRequest {
        principal_type: "Agent".to_owned(),
        principal_id: uuid::Uuid::from_bytes(ctx.session_id.0).to_string(),
        action: if sensitive {
            "ExecCommand".to_owned()
        } else {
            "InvokeTool".to_owned()
        },
        resource_type: "Tool".to_owned(),
        resource_id: "srx-debug-eval".to_owned(),
        context: ctx,
    };
    let decision = policy
        .evaluate(&req, now_ns)
        .map_err(|e| DebugError::PolicyDenied(format!("policy evaluation error: {e}")))?;
    match decision.verdict {
        PolicyVerdict::Permit => Ok(()),
        other => Err(DebugError::PolicyDenied(format!(
            "dap evaluate denied: {other:?}"
        ))),
    }
}
