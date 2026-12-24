//! Passive data-only terminal config importers (`FF-075`).
//!
//! Parses `Ghostty`, `Kitty`, `Warp`, `Conductor`, and `orca.yaml` purely as
//! passive visual preferences. Records and drops executable, hook, or include
//! directives without spawning any process.

use thiserror::Error;

/// Maximum accepted terminal config import size (`256 KiB`).
pub const MAX_TERMINAL_CONFIG_BYTES: usize = 256 * 1024;
/// Maximum number of unsafe keys recorded during one terminal config import.
pub const MAX_IGNORED_UNSAFE_KEYS: usize = 256;

/// Supported external terminal config formats (`FF-075`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalImportFormat {
    Ghostty,
    Kitty,
    Warp,
    Conductor,
    OrcaYaml,
}

/// Passive visual preferences extracted by [`import_terminal_config`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedTerminalConfig {
    pub format: TerminalImportFormat,
    pub font_family: Option<String>,
    pub font_size: Option<u16>,
    pub background_hex: Option<String>,
    pub foreground_hex: Option<String>,
    pub cursor_style: Option<String>,
    pub scrollback_lines: Option<u32>,
    pub theme_name: Option<String>,
    pub ignored_unsafe_keys: Vec<String>,
}

/// Errors returned by [`import_terminal_config`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum TerminalImportError {
    #[error("terminal config exceeds {MAX_TERMINAL_CONFIG_BYTES} bytes")]
    TooLarge,
}

const UNSAFE_KEYS: &[&str] = &[
    "command",
    "initial-command",
    "initial_command",
    "shell",
    "exec",
    "startup_script",
    "startup-script",
    "startup_session",
    "watcher",
    "include",
    "config-file",
    "config_file",
    "env",
    "env_script",
    "editor",
    "open_url_with",
    "open-url-with",
    "remote_control_password",
    "allow_remote_control",
    "listen_on",
    "action_alias",
    "kitten",
    "script",
    "pre_command",
    "post_command",
    "init_command",
    "launch",
    "working-directory",
    "working_directory",
    "auto-update",
    "auto_update",
    "hooks",
    "hook",
    "on_start",
    "on-start",
    "custom-shader",
    "custom_shader",
    "shader",
    "shell-integration",
    "shell_integration",
    "geninclude",
    "globinclude",
    "envinclude",
    "exe_search_path",
    "exe-search-path",
    "allow-remote-control",
    "remote-control-password",
    "remote_control",
    "remote-control",
    "listen-on",
    "action-alias",
    "startup-session",
    "pre-command",
    "post-command",
    "init-command",
    "command-on-exit",
    "command_on_exit",
    "confirm-os-window-close",
    "map",
];

fn is_unsafe_key(key: &str) -> bool {
    let lower = key.trim().to_ascii_lowercase();
    UNSAFE_KEYS.contains(&lower.as_str())
}

fn contains_shell_subst(val: &str) -> bool {
    let stripped: String = val
        .chars()
        .filter(|c| !crate::secret_compat::is_bidi_or_invisible_control(*c))
        .collect();
    let check = |s: &str| {
        s.contains("$(")
            || s.contains('`')
            || s.contains("${")
            || s.contains(';')
            || s.contains('|')
            || s.contains("&&")
            || s.contains("||")
            || s.contains(['\r', '\n', '\0'])
    };
    check(val) || check(&stripped)
}

fn normalize_hex(val: &str) -> Option<String> {
    let cleaned = val.trim().trim_matches(|c| c == '"' || c == '\'');
    let bytes = cleaned.as_bytes();
    if bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(u8::is_ascii_hexdigit) {
        Some(cleaned.to_ascii_lowercase())
    } else {
        None
    }
}

fn clean_str(val: &str) -> Option<String> {
    let trimmed = val.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    if trimmed.is_empty()
        || trimmed
            .chars()
            .any(|c| c.is_control() || crate::secret_compat::is_bidi_or_invisible_control(c))
    {
        None
    } else {
        Some(trimmed.chars().take(64).collect())
    }
}

/// Parses an external terminal config strictly as passive data with zero script execution.
pub fn import_terminal_config(
    format: TerminalImportFormat,
    raw: &str,
) -> Result<ImportedTerminalConfig, TerminalImportError> {
    if raw.len() > MAX_TERMINAL_CONFIG_BYTES {
        return Err(TerminalImportError::TooLarge);
    }

    let mut cfg = ImportedTerminalConfig {
        format,
        font_family: None,
        font_size: None,
        background_hex: None,
        foreground_hex: None,
        cursor_style: None,
        scrollback_lines: None,
        theme_name: None,
        ignored_unsafe_keys: Vec::new(),
    };

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        let Some((raw_key, raw_val)) = split_kv(format, trimmed) else {
            continue;
        };
        let key_trimmed = raw_key.trim();
        let key_unlisted = key_trimmed.strip_prefix("- ").unwrap_or(key_trimmed).trim();
        let key = key_unlisted
            .trim_matches(|c| c == '"' || c == '\'')
            .trim()
            .to_ascii_lowercase();
        let val = raw_val.trim();

        if is_unsafe_key(&key) || contains_shell_subst(val) {
            if cfg.ignored_unsafe_keys.len() < MAX_IGNORED_UNSAFE_KEYS {
                let sanitized: String = key
                    .chars()
                    .filter(|c| {
                        !c.is_control() && !crate::secret_compat::is_bidi_or_invisible_control(*c)
                    })
                    .take(64)
                    .collect();
                cfg.ignored_unsafe_keys.push(sanitized);
            }
            continue;
        }

        match key.as_str() {
            "font-family" | "font_family" | "font" => {
                cfg.font_family = clean_str(val);
            }
            "font-size" | "font_size" => {
                let num = val.trim_matches(|c| c == '"' || c == '\'');
                if let Ok(parsed) = num.parse::<f32>()
                    && parsed.is_finite()
                    && (6.0..=96.0).contains(&parsed)
                {
                    cfg.font_size = Some(parsed.round() as u16);
                }
            }
            "background" | "bg" => {
                cfg.background_hex = normalize_hex(val);
            }
            "foreground" | "fg" => {
                cfg.foreground_hex = normalize_hex(val);
            }
            "cursor-style" | "cursor_style" | "cursor_shape" => {
                cfg.cursor_style = clean_str(val);
            }
            "scrollback-limit" | "scrollback_lines" | "scrollback" => {
                let num = val.trim_matches(|c| c == '"' || c == '\'');
                if let Ok(n) = num.parse::<u32>() {
                    cfg.scrollback_lines = Some(n.min(500_000));
                }
            }
            "theme" | "name" | "color_scheme" => {
                cfg.theme_name = clean_str(val);
            }
            _ => {}
        }
    }

    Ok(cfg)
}

fn split_kv(format: TerminalImportFormat, line: &str) -> Option<(&str, &str)> {
    match format {
        TerminalImportFormat::Ghostty => line.split_once('='),
        TerminalImportFormat::Kitty => line.split_once(char::is_whitespace),
        TerminalImportFormat::Warp | TerminalImportFormat::OrcaYaml => line.split_once(':'),
        TerminalImportFormat::Conductor => line.split_once(':').or_else(|| line.split_once('=')),
    }
}
