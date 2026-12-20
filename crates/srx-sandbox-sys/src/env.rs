//! Environment scrubbing so child processes receive zero ambient secrets.

use std::collections::BTreeMap;

const BLOCKED_EXACT: &[&str] = &[
    "SSH_AUTH_SOCK",
    "AWS_ACCESS_KEY_ID",
    "AWS_SECRET_ACCESS_KEY",
    "AWS_SESSION_TOKEN",
    "OPENAI_API_KEY",
    "ANTHROPIC_API_KEY",
    "GH_TOKEN",
    "GITHUB_TOKEN",
    "GOOGLE_API_KEY",
    "GEMINI_API_KEY",
    "OPENROUTER_API_KEY",
    "HUGGING_FACE_HUB_TOKEN",
    "HF_TOKEN",
    "NPM_TOKEN",
    "CARGO_REGISTRY_TOKEN",
    "PYPI_API_TOKEN",
    "DOCKER_AUTH_CONFIG",
    "KUBECONFIG",
    "LD_PRELOAD",
    "LD_LIBRARY_PATH",
    "LD_AUDIT",
    "DYLD_INSERT_LIBRARIES",
    "DYLD_LIBRARY_PATH",
    "DYLD_FRAMEWORK_PATH",
    "BASH_ENV",
    "ENV",
    "PROMPT_COMMAND",
    "GIT_SSH_COMMAND",
    "GIT_ASKPASS",
    "SSH_ASKPASS",
    "NODE_OPTIONS",
    "PYTHONSTARTUP",
    "RUBYOPT",
    "PERL5OPT",
    "RUSTC_WRAPPER",
    "DATABASE_URL",
];

const BLOCKED_SUFFIXES: &[&str] = &[
    "_API_KEY",
    "_TOKEN",
    "_SECRET",
    "_PASSWORD",
    "_CREDENTIAL",
    "_PRIVATE_KEY",
    "_COOKIE",
    "_DSN",
    "_AUTH",
];

const BLOCKED_PREFIXES: &[&str] = &["AZURE_", "SRX_RECONNECT_", "SRX_MASTER_KEY"];

/// Returns `true` when `key` matches a blocked secret or credential variable name.
pub fn is_blocked_env_key(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    if BLOCKED_EXACT.contains(&upper.as_str()) {
        return true;
    }
    if BLOCKED_PREFIXES.iter().any(|p| upper.starts_with(p)) {
        return true;
    }
    if BLOCKED_SUFFIXES.iter().any(|s| upper.ends_with(s)) {
        return true;
    }
    false
}

/// Filters an explicit child environment map and drops all secret keys.
///
/// Never reads ambient environment variables from the host process.
pub fn scrub_child_env(explicit: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    explicit
        .iter()
        .filter(|(k, _)| !is_blocked_env_key(k))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}
