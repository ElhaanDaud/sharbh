//! macOS Seatbelt (SBPL) profile generator with read-only `plan/**` protection.

use std::path::Path;

/// Input parameters for macOS Seatbelt profile generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SbplConfig {
    pub worktree_root: String,
    pub read_only_mounts: Vec<String>,
    pub deny_network: bool,
    pub allow_loopback_port: Option<u16>,
}

fn escape_sbpl_string(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' | '\r' | '\0' => {}
            other => out.push(other),
        }
    }
    out
}

/// Generates a minimal default-deny macOS Seatbelt profile.
///
/// Keeps `plan/**` read-only inside the worktree and restricts Mach lookups.
pub fn generate_sbpl_profile(cfg: &SbplConfig) -> String {
    let wt = escape_sbpl_string(&cfg.worktree_root);
    let plan_dir = Path::new(&cfg.worktree_root).join("plan");
    let plan_path = escape_sbpl_string(&plan_dir.to_string_lossy());

    let mut lines = vec![
        "(version 1)".to_owned(),
        "(deny default)".to_owned(),
        "(allow process-exec)".to_owned(),
        "(allow process-fork)".to_owned(),
        "(allow signal (target self))".to_owned(),
        "(allow sysctl-read)".to_owned(),
        "(allow file-read-metadata)".to_owned(),
        "(allow file-read* (subpath \"/usr\") (subpath \"/bin\") (subpath \"/System\") (subpath \"/Library\") (subpath \"/private/var/db/dyld\") (subpath \"/dev/null\") (subpath \"/dev/urandom\") (subpath \"/dev/tty\"))".to_owned(),
        format!("(allow file-read* (subpath \"{wt}\"))"),
        format!("(allow file-write* (subpath \"{wt}\"))"),
        format!("(deny file-write* (subpath \"{plan_path}\"))"),
        "(allow file-write* (literal \"/dev/null\") (literal \"/dev/tty\"))".to_owned(),
        "(allow mach-lookup (global-name \"com.apple.system.logger\") (global-name \"com.apple.CoreServices.coreservicesd\"))".to_owned(),
    ];

    for ro in &cfg.read_only_mounts {
        let escaped = escape_sbpl_string(ro);
        lines.push(format!("(allow file-read* (subpath \"{escaped}\"))"));
        lines.push(format!("(deny file-write* (subpath \"{escaped}\"))"));
    }

    if cfg.deny_network {
        if let Some(port) = cfg.allow_loopback_port {
            lines.push("(deny network*)".to_owned());
            lines.push(format!(
                "(allow network-outbound (remote ip \"127.0.0.1:{port}\"))"
            ));
        } else {
            lines.push("(deny network*)".to_owned());
        }
    } else {
        lines.push("(allow network-outbound)".to_owned());
    }

    lines.join("\n")
}
