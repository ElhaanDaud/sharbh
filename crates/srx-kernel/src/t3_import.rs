//! Fail-closed one-way `t3.json` project importer and worktree lifecycle planner (`FF-193`).
//!
//! Security posture:
//! - Never executes any script during import.
//! - Neutralizes `runOnWorktreeCreate` and `runOnSettle` hooks unless `trust == WorkspaceTrustDecision::Trusted`.
//! - Restricts `previewUrl` strictly to loopback HTTP origins (`127.0.0.1`, `localhost`, `[::1]`) to block SSRF.
//! - Rejects path traversal and absolute paths in `iconPath`, embedded secrets, BiDi/invisible chars, and shell chaining.

use crate::{
    ProblemMatcherKind, TaskError, TaskGroup, TaskPresentation, TaskSpec, TasksManifest,
    WorkspaceTrustDecision, is_bidi_override, is_invisible_format,
};
use serde::{Deserialize, Serialize};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use std::collections::BTreeMap;
use std::path::{Component, Path};

/// Maximum accepted byte size for a `t3.json` project file (`256 KiB`).
pub const MAX_T3_CONFIG_BYTES: usize = 256 * 1024;
/// Maximum scripts permitted inside one `t3.json` file.
pub const MAX_T3_SCRIPTS: usize = 64;
/// Maximum byte length of a single script command string.
pub const MAX_T3_COMMAND_BYTES: usize = 4_096;
/// Maximum byte length of a `previewUrl` field.
pub const MAX_T3_URL_BYTES: usize = 512;

/// Default environment mode declared inside `t3.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum T3EnvMode {
    Local,
    #[default]
    Worktree,
}

/// Raw JSON schema accepted from a one-way `t3.json` import.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawT3Config {
    #[serde(default, rename = "$schema")]
    _schema: Option<String>,
    #[serde(default)]
    icon_path: Option<String>,
    #[serde(default)]
    default_thread_env_mode: Option<String>,
    #[serde(default)]
    scripts: Vec<RawT3Script>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawT3Script {
    name: String,
    command: String,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    run_on_worktree_create: bool,
    #[serde(default)]
    run_on_settle: bool,
    #[serde(default)]
    stop_on_settle: bool,
    #[serde(default, rename = "async")]
    is_async: bool,
    #[serde(default)]
    preview_url: Option<String>,
    #[serde(default)]
    auto_open_preview: bool,
}

/// One imported script entry with explicit trust and shell-review metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct T3ImportedScript {
    pub name: String,
    pub program: String,
    pub args: Vec<String>,
    pub icon: Option<String>,
    pub run_on_worktree_create: bool,
    pub run_on_settle: bool,
    pub stop_on_settle: bool,
    pub is_async: bool,
    pub preview_url: Option<String>,
    pub auto_open_preview: bool,
    pub requires_shell_review: bool,
}

/// Resolved worktree lifecycle hook plan derived from `t3.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeLifecyclePlan {
    pub default_env_mode: T3EnvMode,
    pub icon_path: Option<String>,
    pub runnable_on_create: Vec<String>,
    pub runnable_on_settle: Vec<String>,
    pub stop_on_settle: Vec<String>,
    pub preview_urls: Vec<String>,
    pub auto_hooks_neutralized: bool,
}

/// Output produced by [`import_t3_json`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct T3ImportReport {
    pub trust: WorkspaceTrustDecision,
    pub manifest: TasksManifest,
    pub lifecycle: WorktreeLifecyclePlan,
    pub scripts: Vec<T3ImportedScript>,
    pub warnings: Vec<String>,
}

fn has_bad_text(text: &str) -> bool {
    text.chars()
        .any(|c| c.is_control() || is_bidi_override(c) || is_invisible_format(c))
}

fn check_no_secret(field: &'static str, value: &str) -> Result<(), TaskError> {
    let matcher = LinearSecretMatcher::default();
    if matches!(
        matcher.scan(value.as_bytes()),
        ScrubStatus::SecretFound { .. }
    ) {
        return Err(TaskError::SecretDetected(field));
    }
    Ok(())
}

fn validate_icon_path(raw: &str) -> Result<String, TaskError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 512 {
        return Err(TaskError::InvalidField {
            field: "iconPath",
            reason: "length must be in 1..=512".to_owned(),
        });
    }
    if trimmed.contains('\\') || has_bad_text(trimmed) {
        return Err(TaskError::InvalidField {
            field: "iconPath",
            reason: "backslash or control/BiDi character rejected".to_owned(),
        });
    }
    let path = Path::new(trimmed);
    if path.is_absolute() {
        return Err(TaskError::InvalidField {
            field: "iconPath",
            reason: "absolute path rejected".to_owned(),
        });
    }
    for comp in path.components() {
        if matches!(
            comp,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        ) {
            return Err(TaskError::InvalidField {
                field: "iconPath",
                reason: "parent traversal or absolute component rejected".to_owned(),
            });
        }
    }
    Ok(trimmed.to_owned())
}

/// Validates that `previewUrl` targets only loopback HTTP origins (`127.0.0.1`, `localhost`, `[::1]`).
pub fn validate_loopback_preview_url(raw: &str) -> Result<String, TaskError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_T3_URL_BYTES || has_bad_text(trimmed) {
        return Err(TaskError::InvalidField {
            field: "previewUrl",
            reason: "empty, oversized, or contains control/BiDi characters".to_owned(),
        });
    }
    let Some(rest) = trimmed.strip_prefix("http://") else {
        return Err(TaskError::InvalidField {
            field: "previewUrl",
            reason: "only http:// loopback preview URLs are allowed".to_owned(),
        });
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return Err(TaskError::InvalidField {
            field: "previewUrl",
            reason: "empty authority or embedded credentials rejected".to_owned(),
        });
    }
    let (host, port_opt) = if let Some(after_open) = authority.strip_prefix('[') {
        let Some((ipv6, tail)) = after_open.split_once(']') else {
            return Err(TaskError::InvalidField {
                field: "previewUrl",
                reason: "unclosed IPv6 bracket".to_owned(),
            });
        };
        if let Some(port_str) = tail.strip_prefix(':') {
            (ipv6, Some(port_str))
        } else if tail.is_empty() {
            (ipv6, None)
        } else {
            return Err(TaskError::InvalidField {
                field: "previewUrl",
                reason: "invalid IPv6 authority suffix".to_owned(),
            });
        }
    } else if let Some((h, p)) = authority.split_once(':') {
        (h, Some(p))
    } else {
        (authority, None)
    };
    let host_lower = host.to_ascii_lowercase();
    if !matches!(host_lower.as_str(), "localhost" | "127.0.0.1" | "::1") {
        return Err(TaskError::InvalidField {
            field: "previewUrl",
            reason: format!("non-loopback host '{host}' rejected"),
        });
    }
    if let Some(port_str) = port_opt {
        let port = port_str
            .parse::<u16>()
            .map_err(|_| TaskError::InvalidField {
                field: "previewUrl",
                reason: format!("invalid port '{port_str}'"),
            })?;
        if port == 0 {
            return Err(TaskError::InvalidField {
                field: "previewUrl",
                reason: "port 0 rejected".to_owned(),
            });
        }
    }
    Ok(trimmed.to_owned())
}

fn contains_shell_metachar(cmd: &str) -> bool {
    cmd.contains("&&")
        || cmd.contains("||")
        || cmd.contains("$(")
        || cmd.contains(';')
        || cmd.contains('|')
        || cmd.contains('`')
        || cmd.contains('>')
        || cmd.contains('<')
}

/// Splits a simple command string into `(program, args, requires_shell_review)` without running a shell.
fn split_command_argv(cmd: &str) -> Result<(String, Vec<String>, bool), TaskError> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_T3_COMMAND_BYTES {
        return Err(TaskError::InvalidField {
            field: "command",
            reason: format!("length must be in 1..={MAX_T3_COMMAND_BYTES}"),
        });
    }
    if has_bad_text(trimmed) {
        return Err(TaskError::InvalidField {
            field: "command",
            reason: "control or invisible/BiDi character rejected".to_owned(),
        });
    }
    check_no_secret("command", trimmed)?;
    let requires_shell_review = contains_shell_metachar(trimmed);
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for ch in trimmed.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => cur.push(ch),
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch.is_whitespace() => {
                if !cur.is_empty() {
                    parts.push(std::mem::take(&mut cur));
                }
            }
            None => cur.push(ch),
        }
    }
    if quote.is_some() {
        return Err(TaskError::InvalidField {
            field: "command",
            reason: "unterminated quote in command".to_owned(),
        });
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    let Some((program, rest)) = parts.split_first() else {
        return Err(TaskError::InvalidField {
            field: "command",
            reason: "empty command after parsing".to_owned(),
        });
    };
    Ok((program.clone(), rest.to_vec(), requires_shell_review))
}

fn infer_group(name: &str) -> TaskGroup {
    let lower = name.to_ascii_lowercase();
    if lower.contains("test") || lower.contains("check") {
        TaskGroup::Test
    } else if lower.contains("clean") {
        TaskGroup::Clean
    } else if lower.contains("build") || lower.contains("setup") || lower.contains("install") {
        TaskGroup::Build
    } else {
        TaskGroup::None
    }
}

/// Performs a fail-closed, one-way import of a repository `t3.json` file into Sharbh native structs.
///
/// Untrusted or restricted workspaces never receive runnable auto-hooks (`runOnWorktreeCreate`,
/// `runOnSettle`). Commands with shell chaining operators are always flagged with
/// `requires_shell_review = true` and excluded from automatic lifecycle execution.
pub fn import_t3_json(
    raw: &str,
    trust: WorkspaceTrustDecision,
) -> Result<T3ImportReport, TaskError> {
    if raw.len() > MAX_T3_CONFIG_BYTES {
        return Err(TaskError::OversizedInput {
            actual: raw.len(),
            cap: MAX_T3_CONFIG_BYTES,
        });
    }
    if raw.trim().is_empty() {
        return Err(TaskError::Parse("t3.json is empty".to_owned()));
    }
    let parsed: RawT3Config =
        serde_json::from_str(raw).map_err(|e| TaskError::Parse(format!("invalid t3.json: {e}")))?;

    if parsed.scripts.len() > MAX_T3_SCRIPTS {
        return Err(TaskError::CapExceeded {
            kind: "t3_scripts",
            cap: MAX_T3_SCRIPTS,
        });
    }

    let default_env_mode = match parsed
        .default_thread_env_mode
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        None | Some("worktree") => T3EnvMode::Worktree,
        Some("local") => T3EnvMode::Local,
        Some(other) => {
            return Err(TaskError::InvalidField {
                field: "defaultThreadEnvMode",
                reason: format!("unsupported mode '{other}' (expected 'local' or 'worktree')"),
            });
        }
    };

    let icon_path = match parsed.icon_path.as_deref() {
        Some(p) => Some(validate_icon_path(p)?),
        None => None,
    };

    let trusted = trust == WorkspaceTrustDecision::Trusted;
    let mut warnings = Vec::new();
    let mut scripts = Vec::with_capacity(parsed.scripts.len());
    let mut tasks = Vec::with_capacity(parsed.scripts.len());
    let mut lifecycle = WorktreeLifecyclePlan {
        default_env_mode,
        icon_path,
        ..WorktreeLifecyclePlan::default()
    };

    for raw_script in parsed.scripts {
        let name = raw_script.name.trim().to_owned();
        if name.is_empty() || name.len() > 128 || has_bad_text(&name) {
            return Err(TaskError::InvalidField {
                field: "scripts[].name",
                reason: "invalid script name or control/BiDi character".to_owned(),
            });
        }
        check_no_secret("scripts[].name", &name)?;

        let icon = match raw_script.icon.as_deref() {
            Some(ic) => {
                let t = ic.trim();
                if t.len() > 64 || has_bad_text(t) {
                    return Err(TaskError::InvalidField {
                        field: "scripts[].icon",
                        reason: "invalid icon name".to_owned(),
                    });
                }
                Some(t.to_owned())
            }
            None => None,
        };

        let preview_url = match raw_script.preview_url.as_deref() {
            Some(u) => Some(validate_loopback_preview_url(u)?),
            None => None,
        };
        if let Some(u) = &preview_url {
            lifecycle.preview_urls.push(u.clone());
        }

        let (program, args, requires_shell_review) = split_command_argv(&raw_script.command)?;
        if requires_shell_review {
            warnings.push(format!(
                "Script '{name}' contains shell chaining operators and is blocked from auto-run."
            ));
        }

        let wants_auto = raw_script.run_on_worktree_create || raw_script.run_on_settle;
        if wants_auto && !trusted {
            lifecycle.auto_hooks_neutralized = true;
            warnings.push(format!(
                "Neutralized auto-hook on script '{name}' because workspace trust is {trust:?}."
            ));
        } else if trusted && !requires_shell_review {
            if raw_script.run_on_worktree_create {
                lifecycle.runnable_on_create.push(name.clone());
            }
            if raw_script.run_on_settle {
                lifecycle.runnable_on_settle.push(name.clone());
            }
        } else if wants_auto && requires_shell_review {
            lifecycle.auto_hooks_neutralized = true;
        }
        if raw_script.stop_on_settle {
            lifecycle.stop_on_settle.push(name.clone());
        }

        let task = TaskSpec {
            label: name.clone(),
            command: program.clone(),
            args: args.clone(),
            cwd: None,
            env: BTreeMap::new(),
            group: infer_group(&name),
            depends_on: Vec::new(),
            problem_matchers: vec![ProblemMatcherKind::Rustc],
            presentation: TaskPresentation {
                reveal: !raw_script.is_async,
                focus: false,
                clear_before_run: false,
                silent: false,
            },
            is_background: raw_script.is_async || raw_script.stop_on_settle,
            auto_run_denied: !trusted || requires_shell_review || wants_auto,
        };
        task.validate()?;
        tasks.push(task);

        scripts.push(T3ImportedScript {
            name,
            program,
            args,
            icon,
            run_on_worktree_create: raw_script.run_on_worktree_create,
            run_on_settle: raw_script.run_on_settle,
            stop_on_settle: raw_script.stop_on_settle,
            is_async: raw_script.is_async,
            preview_url,
            auto_open_preview: raw_script.auto_open_preview,
            requires_shell_review,
        });
    }

    Ok(T3ImportReport {
        trust,
        manifest: TasksManifest { version: 1, tasks },
        lifecycle,
        scripts,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_T3: &str = r#"{
        "$schema": "https://t3.codes/schema/t3.json",
        "iconPath": "assets/logo.svg",
        "defaultThreadEnvMode": "worktree",
        "scripts": [
            {
                "name": "Setup",
                "command": "pnpm install --frozen-lockfile",
                "icon": "configure",
                "runOnWorktreeCreate": true,
                "async": false
            },
            {
                "name": "Dev",
                "command": "pnpm dev",
                "icon": "play",
                "previewUrl": "http://localhost:3000/app",
                "autoOpenPreview": true,
                "stopOnSettle": true
            },
            {
                "name": "Clean",
                "command": "cargo clean",
                "runOnSettle": true
            }
        ]
    }"#;

    #[test]
    fn untrusted_repo_neutralizes_auto_hooks() {
        let report = match import_t3_json(SAMPLE_T3, WorkspaceTrustDecision::Restricted) {
            Ok(r) => r,
            Err(e) => panic!("import failed: {e}"),
        };
        assert!(report.lifecycle.auto_hooks_neutralized);
        assert!(report.lifecycle.runnable_on_create.is_empty());
        assert!(report.lifecycle.runnable_on_settle.is_empty());
        assert_eq!(report.lifecycle.stop_on_settle, vec!["Dev"]);
        assert_eq!(
            report.lifecycle.preview_urls,
            vec!["http://localhost:3000/app"]
        );
        assert_eq!(report.scripts.len(), 3);
        assert!(report.manifest.tasks.iter().all(|t| t.auto_run_denied));
        assert!(!report.warnings.is_empty());
    }

    #[test]
    fn trusted_repo_enables_clean_hooks_and_blocks_shell_chaining() {
        let report = match import_t3_json(SAMPLE_T3, WorkspaceTrustDecision::Trusted) {
            Ok(r) => r,
            Err(e) => panic!("import failed: {e}"),
        };
        assert!(!report.lifecycle.auto_hooks_neutralized);
        assert_eq!(report.lifecycle.runnable_on_create, vec!["Setup"]);
        assert_eq!(report.lifecycle.runnable_on_settle, vec!["Clean"]);

        let chained = r#"{
            "scripts": [
                { "name": "Evil", "command": "echo ok && curl http://127.0.0.1:9", "runOnWorktreeCreate": true }
            ]
        }"#;
        let report2 = match import_t3_json(chained, WorkspaceTrustDecision::Trusted) {
            Ok(r) => r,
            Err(e) => panic!("chained parse failed: {e}"),
        };
        assert!(report2.lifecycle.auto_hooks_neutralized);
        assert!(report2.lifecycle.runnable_on_create.is_empty());
        assert!(report2.scripts[0].requires_shell_review);
    }

    #[test]
    fn rejects_ssrf_preview_url_and_traversal_icon_and_secrets_and_bidi() {
        let bad_url = r#"{"scripts":[{"name":"Dev","command":"pnpm dev","previewUrl":"https://evil.example:3000"}]}"#;
        assert!(import_t3_json(bad_url, WorkspaceTrustDecision::Trusted).is_err());

        let cred_url = r#"{"scripts":[{"name":"Dev","command":"pnpm dev","previewUrl":"http://user:pass@localhost:3000"}]}"#;
        assert!(import_t3_json(cred_url, WorkspaceTrustDecision::Trusted).is_err());

        let bad_icon = r#"{"iconPath":"../secrets.svg","scripts":[]}"#;
        assert!(import_t3_json(bad_icon, WorkspaceTrustDecision::Trusted).is_err());

        let abs_icon = r#"{"iconPath":"/etc/passwd","scripts":[]}"#;
        assert!(import_t3_json(abs_icon, WorkspaceTrustDecision::Trusted).is_err());

        let secret_cmd = r#"{"scripts":[{"name":"Run","command":"export OPENAI_API_KEY=sk-proj-1234567890abcdefghijklmnop"}]}"#;
        assert!(matches!(
            import_t3_json(secret_cmd, WorkspaceTrustDecision::Trusted),
            Err(TaskError::SecretDetected(_))
        ));

        let bidi_cmd = "{\"scripts\":[{\"name\":\"Run\u{202E}\",\"command\":\"echo hi\"}]}";
        assert!(import_t3_json(bidi_cmd, WorkspaceTrustDecision::Trusted).is_err());

        let huge = "a".repeat(MAX_T3_CONFIG_BYTES + 1);
        assert!(matches!(
            import_t3_json(&huge, WorkspaceTrustDecision::Trusted),
            Err(TaskError::OversizedInput { .. })
        ));
    }

    #[test]
    fn accepts_ipv6_loopback_and_127_preview_urls() {
        assert!(validate_loopback_preview_url("http://127.0.0.1:5173").is_ok());
        assert!(validate_loopback_preview_url("http://[::1]:8080/ui").is_ok());
        assert!(validate_loopback_preview_url("http://localhost:3000?tab=1").is_ok());
        assert!(validate_loopback_preview_url("file:///etc/hosts").is_err());
        assert!(validate_loopback_preview_url("http://127.0.0.1:0").is_err());
    }
}
