//! Passive `devcontainer.json` JSONC parser and trust-gated session planner (`FF-162`, `FF-164`).

use crate::RemoteError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Maximum byte size of a `devcontainer.json` manifest (`256 KiB`).
pub const MAX_DEVCONTAINER_BYTES: usize = 256 * 1024;
/// Maximum forwarded ports allowed inside one DevContainer spec.
pub const MAX_FORWARD_PORTS: usize = 64;

/// Parsed passive representation of `.devcontainer/devcontainer.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevContainerSpec {
    pub name: Option<String>,
    pub image: Option<String>,
    pub dockerfile: Option<String>,
    pub forward_ports: Vec<u16>,
    pub remote_user: Option<String>,
    pub workspace_folder: Option<String>,
    pub initialize_command: Vec<String>,
    pub post_create_command: Vec<String>,
    pub post_start_command: Vec<String>,
    pub run_args: Vec<String>,
    pub mounts: Vec<String>,
}

/// Explicit user trust grant required before running any DevContainer lifecycle hook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevContainerTrustGrant {
    pub workspace_digest: String,
    pub approved_by: String,
    pub allow_lifecycle_hooks: bool,
}

/// Validated, shell-free session launch plan for a DevContainer workspace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevContainerSessionPlan {
    pub image: Option<String>,
    pub dockerfile: Option<String>,
    pub remote_user: Option<String>,
    pub workspace_folder: String,
    pub forward_ports: Vec<u16>,
    pub run_args: Vec<String>,
    pub mounts: Vec<String>,
    pub approved_hooks: Vec<Vec<String>>,
}

fn is_bidi(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn has_bad_text(s: &str) -> bool {
    s.chars().any(|c| c.is_control() || is_bidi(c))
}

fn strip_jsonc(raw: &str) -> Result<String, RemoteError> {
    let mut out = String::with_capacity(raw.len());
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0usize;
    let mut in_str = false;
    while i < chars.len() {
        let c = chars[i];
        if in_str {
            out.push(c);
            if c == '\\' && i + 1 < chars.len() {
                i += 1;
                out.push(chars[i]);
            } else if c == '"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_str = true;
            out.push(c);
            i += 1;
        } else if c == '/' && chars.get(i + 1) == Some(&'/') {
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            let mut closed = false;
            while i + 1 < chars.len() {
                if chars[i] == '*' && chars[i + 1] == '/' {
                    i += 2;
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed {
                return Err(RemoteError::InvalidInput(
                    "unterminated block comment in devcontainer.json".to_owned(),
                ));
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    Ok(out)
}

fn parse_argv_field(val: Option<&Value>) -> Result<Vec<String>, RemoteError> {
    match val {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                let s = item.as_str().ok_or_else(|| {
                    RemoteError::InvalidInput("hook argv must be strings".to_owned())
                })?;
                if has_bad_text(s) {
                    return Err(RemoteError::InvalidInput(
                        "control or BiDi character rejected in hook argv".to_owned(),
                    ));
                }
                out.push(s.to_owned());
            }
            Ok(out)
        }
        Some(Value::String(s)) => {
            if has_bad_text(s) {
                return Err(RemoteError::InvalidInput(
                    "control or BiDi character rejected in hook command".to_owned(),
                ));
            }
            // Store as single literal token without invoking a shell.
            Ok(vec![s.clone()])
        }
        Some(_) => Err(RemoteError::InvalidInput(
            "devcontainer lifecycle command must be string or argv array".to_owned(),
        )),
    }
}

fn is_dangerous_run_arg(arg: &str) -> bool {
    let lower = arg.trim().to_ascii_lowercase();
    lower == "--privileged"
        || lower == "--pid=host"
        || lower == "--net=host"
        || lower == "--network=host"
        || lower.starts_with("--cap-add=sys_admin")
        || lower.starts_with("--cap-add=all")
}

fn is_dangerous_mount(mount: &str) -> bool {
    let lower = mount.to_ascii_lowercase();
    lower.contains("/var/run/docker.sock")
        || lower.contains("source=/,")
        || lower.ends_with("source=/")
        || lower.starts_with("/:")
}

/// Parses `.devcontainer/devcontainer.json` strictly as passive data.
///
/// Rejects privileged `runArgs`, host namespace escapes, Docker socket mounts,
/// and control/BiDi characters.
pub fn parse_devcontainer_jsonc(raw: &str) -> Result<DevContainerSpec, RemoteError> {
    if raw.len() > MAX_DEVCONTAINER_BYTES {
        return Err(RemoteError::InvalidInput(format!(
            "devcontainer.json exceeds {MAX_DEVCONTAINER_BYTES} bytes"
        )));
    }
    let clean = strip_jsonc(raw)?;
    let root: Value = serde_json::from_str(&clean)
        .map_err(|e| RemoteError::InvalidInput(format!("invalid devcontainer JSON: {e}")))?;
    let obj = root.as_object().ok_or_else(|| {
        RemoteError::InvalidInput("devcontainer.json root must be object".to_owned())
    })?;

    let opt_str = |key: &str| -> Result<Option<String>, RemoteError> {
        match obj.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) => {
                if has_bad_text(s) {
                    return Err(RemoteError::InvalidInput(format!(
                        "forbidden character in `{key}`"
                    )));
                }
                Ok(Some(s.clone()))
            }
            Some(_) => Err(RemoteError::InvalidInput(format!(
                "`{key}` must be a string"
            ))),
        }
    };

    let mut forward_ports = Vec::new();
    if let Some(ports) = obj.get("forwardPorts").and_then(Value::as_array) {
        if ports.len() > MAX_FORWARD_PORTS {
            return Err(RemoteError::InvalidInput(format!(
                "forwardPorts exceeds {MAX_FORWARD_PORTS}"
            )));
        }
        for p in ports {
            let n = p.as_u64().ok_or_else(|| {
                RemoteError::InvalidInput("forwardPorts entries must be u16".to_owned())
            })?;
            let port = u16::try_from(n)
                .map_err(|_| RemoteError::InvalidInput("port out of u16 range".to_owned()))?;
            if port == 0 {
                return Err(RemoteError::InvalidInput("port 0 rejected".to_owned()));
            }
            forward_ports.push(port);
        }
    }

    let run_args = parse_argv_field(obj.get("runArgs"))?;
    for arg in &run_args {
        if is_dangerous_run_arg(arg) {
            return Err(RemoteError::InvalidInput(format!(
                "unsafe devcontainer runArg rejected: `{arg}`"
            )));
        }
    }
    let mounts = parse_argv_field(obj.get("mounts"))?;
    for mount in &mounts {
        if is_dangerous_mount(mount) {
            return Err(RemoteError::InvalidInput(format!(
                "unsafe devcontainer mount rejected: `{mount}`"
            )));
        }
    }

    let dockerfile = obj
        .get("build")
        .and_then(Value::as_object)
        .and_then(|b| b.get("dockerfile"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    if let Some(df) = dockerfile.as_deref()
        && has_bad_text(df)
    {
        return Err(RemoteError::InvalidInput(
            "forbidden character in build.dockerfile".to_owned(),
        ));
    }

    Ok(DevContainerSpec {
        name: opt_str("name")?,
        image: opt_str("image")?,
        dockerfile,
        forward_ports,
        remote_user: opt_str("remoteUser")?,
        workspace_folder: opt_str("workspaceFolder")?,
        initialize_command: parse_argv_field(obj.get("initializeCommand"))?,
        post_create_command: parse_argv_field(obj.get("postCreateCommand"))?,
        post_start_command: parse_argv_field(obj.get("postStartCommand"))?,
        run_args,
        mounts,
    })
}

/// Builds a trust-gated [`DevContainerSessionPlan`].
///
/// Refuses lifecycle hooks unless an explicit [`DevContainerTrustGrant`] with
/// `allow_lifecycle_hooks == true` is supplied.
pub fn plan_devcontainer_session(
    spec: &DevContainerSpec,
    grant: Option<&DevContainerTrustGrant>,
) -> Result<DevContainerSessionPlan, RemoteError> {
    let hooks: Vec<Vec<String>> = [
        &spec.initialize_command,
        &spec.post_create_command,
        &spec.post_start_command,
    ]
    .into_iter()
    .filter(|h| !h.is_empty())
    .cloned()
    .collect();

    if !hooks.is_empty() {
        let allowed = grant.is_some_and(|g| {
            g.allow_lifecycle_hooks
                && !g.approved_by.trim().is_empty()
                && !g.workspace_digest.trim().is_empty()
        });
        if !allowed {
            return Err(RemoteError::ApprovalRequired(
                "DevContainer lifecycle hooks require explicit trust grant".to_owned(),
            ));
        }
    }

    Ok(DevContainerSessionPlan {
        image: spec.image.clone(),
        dockerfile: spec.dockerfile.clone(),
        remote_user: spec.remote_user.clone(),
        workspace_folder: spec
            .workspace_folder
            .clone()
            .unwrap_or_else(|| "/workspaces/project".to_owned()),
        forward_ports: spec.forward_ports.clone(),
        run_args: spec.run_args.clone(),
        mounts: spec.mounts.clone(),
        approved_hooks: hooks,
    })
}
