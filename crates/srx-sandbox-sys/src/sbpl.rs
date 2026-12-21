//! macOS Seatbelt (SBPL) profile generator with read-only `plan/**` and config protection.

use std::path::Path;

const PROTECTED_SUBDIRS: &[&str] = &["plan", ".git", ".githooks", ".srx", ".agents"];

/// Input parameters for macOS Seatbelt profile generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SbplConfig {
    pub worktree_root: String,
    pub read_only_mounts: Vec<String>,
    pub deny_network: bool,
    pub allow_loopback_port: Option<u16>,
    pub allow_loopback_bind: bool,
    pub allow_unix_socket_dir: Option<String>,
    pub allow_metal: bool,
    pub metal_cache_dir: Option<String>,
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

fn expand_canonical_variants(raw: &str) -> Vec<String> {
    let mut variants = vec![raw.to_owned()];
    if let Ok(canonical) = std::fs::canonicalize(raw) {
        let canon_str = canonical.to_string_lossy().into_owned();
        if canon_str != raw {
            variants.push(canon_str);
        }
    }
    variants
}

/// Generates a minimal default-deny macOS Seatbelt profile.
///
/// Keeps `plan/**`, `.git/**`, `.githooks/**`, `.srx/**`, and `.agents/**` read-only
/// inside the worktree and restricts Mach lookups.
pub fn generate_sbpl_profile(cfg: &SbplConfig) -> String {
    let wt_variants = expand_canonical_variants(&cfg.worktree_root);

    let mut lines = vec![
        "(version 1)".to_owned(),
        "(deny default)".to_owned(),
        "(allow process-exec)".to_owned(),
        "(allow process-fork)".to_owned(),
        "(allow signal (target self))".to_owned(),
        "(allow sysctl-read)".to_owned(),
        "(allow file-read-metadata)".to_owned(),
        "(allow file-read* (literal \"/\") (subpath \"/usr\") (subpath \"/bin\") (subpath \"/System\") (subpath \"/Library\") (subpath \"/private/var/db/dyld\") (literal \"/dev/null\") (literal \"/dev/urandom\") (literal \"/dev/tty\"))".to_owned(),
    ];

    for wt in &wt_variants {
        let escaped = escape_sbpl_string(wt);
        lines.push(format!("(allow file-read* (subpath \"{escaped}\"))"));
        lines.push(format!("(allow file-write* (subpath \"{escaped}\"))"));
        for sub in PROTECTED_SUBDIRS {
            let sub_path = Path::new(wt).join(sub);
            let sub_escaped = escape_sbpl_string(&sub_path.to_string_lossy());
            lines.push(format!("(deny file-write* (subpath \"{sub_escaped}\"))"));
        }
    }

    lines.push("(allow file-write* (literal \"/dev/null\") (literal \"/dev/tty\"))".to_owned());
    lines.push("(allow mach-lookup (global-name \"com.apple.system.logger\") (global-name \"com.apple.CoreServices.coreservicesd\"))".to_owned());

    for ro in &cfg.read_only_mounts {
        for variant in expand_canonical_variants(ro) {
            let escaped = escape_sbpl_string(&variant);
            lines.push(format!("(allow file-read* (subpath \"{escaped}\"))"));
            lines.push(format!("(deny file-write* (subpath \"{escaped}\"))"));
        }
    }

    if cfg.allow_metal {
        lines.push(
            "(allow iokit-open (iokit-user-client-class \"AGXDeviceUserClient\") (iokit-user-client-class \"AGXSharedUserClient\") (iokit-user-client-class \"IOAccelerator\"))".to_owned(),
        );
        lines.push("(allow mach-lookup (global-name \"com.apple.MTLCompilerService\"))".to_owned());
    }
    if let Some(dir) = &cfg.metal_cache_dir {
        for variant in expand_canonical_variants(dir) {
            let escaped = escape_sbpl_string(&variant);
            lines.push(format!(
                "(allow file-read* file-write* (subpath \"{escaped}\"))"
            ));
        }
    }

    if cfg.deny_network {
        lines.push("(deny network*)".to_owned());
        if let Some(port) = cfg.allow_loopback_port {
            lines.push(format!(
                "(allow network-outbound (remote tcp \"localhost:{port}\"))"
            ));
        }
        if cfg.allow_loopback_bind {
            lines.push("(allow network-bind (local tcp \"localhost:*\"))".to_owned());
            lines.push("(allow network-inbound (local tcp \"localhost:*\"))".to_owned());
        }
        if let Some(dir) = &cfg.allow_unix_socket_dir {
            for variant in expand_canonical_variants(dir) {
                let escaped = escape_sbpl_string(&variant);
                lines.push(format!(
                    "(allow network-bind (local unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow network-inbound (local unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow network-outbound (remote unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow file-read* file-write* (subpath \"{escaped}\"))"
                ));
            }
        }
    } else {
        lines.push("(allow network-outbound)".to_owned());
    }

    lines.join("\n")
}
