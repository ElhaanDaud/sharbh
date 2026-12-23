//! Canonical case-folded protected-path matching for `Cedar` Invariant 3c.

/// Returns `true` when `rel_path` matches a protected path or fails canonicalization.
pub fn is_protected_path(rel_path: &str) -> bool {
    if rel_path
        .chars()
        .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        // Fail closed on control characters, invisible format chars, or Bidi override spoofing.
        return true;
    }
    let trimmed = rel_path.trim();
    if trimmed.is_empty()
        || trimmed.contains('\0')
        || trimmed.contains('\\')
        || trimmed.contains(':')
    {
        // Fail closed on empty, NUL, backslash, drive-prefix, or NTFS ADS paths.
        return true;
    }

    let mut normalized = trimmed;
    while let Some(rest) = normalized
        .strip_prefix("./")
        .or_else(|| normalized.strip_prefix('/'))
    {
        normalized = rest;
    }
    if normalized.is_empty() {
        return true;
    }

    let lower = normalized.to_ascii_lowercase();
    let segments: Vec<&str> = lower.split('/').collect();
    if segments
        .iter()
        .any(|s| s.is_empty() || *s == "." || *s == ".." || s.ends_with('.') || s.ends_with(' '))
    {
        // Fail closed on traversal, unnormalized segments, or NTFS trailing-dot/space evasion.
        return true;
    }

    let first = segments[0];
    let last = segments[segments.len() - 1];

    if first == "plan"
        || segments.iter().any(|seg| {
            matches!(
                *seg,
                ".srx"
                    | ".cargo"
                    | ".git"
                    | ".githooks"
                    | ".agents"
                    | ".claude"
                    | ".codex"
                    | ".cursor"
                    | ".gemini"
                    | ".ssh"
                    | ".gnupg"
                    | ".aws"
                    | ".kube"
                    | ".vscode"
                    | ".devcontainer"
            )
        })
    {
        return true;
    }

    if segments.len() >= 2
        && first == ".github"
        && matches!(
            segments[1],
            "workflows" | "actions" | "codeowners" | "dependabot.yml" | "dependabot.yaml"
        )
    {
        return true;
    }

    if last.starts_with("rust-toolchain") || last == ".env" || last.starts_with(".env.") {
        return true;
    }

    if segments.len() == 1 && last == "plugin.toml" {
        return true;
    }

    matches!(
        last,
        "cargo.toml"
            | "deny.toml"
            | "build.rs"
            | "package.json"
            | "pnpm-workspace.yaml"
            | "pyproject.toml"
            | "setup.py"
            | "makefile"
            | "justfile"
            | "cmakelists.txt"
            | ".envrc"
            | ".npmrc"
            | ".netrc"
            | ".pypirc"
            | ".yarnrc"
            | ".yarnrc.yml"
            | ".pip.conf"
            | "dockerfile"
            | "containerfile"
            | "agents.md"
            | "claude.md"
            | "gemini.md"
            | "design.md"
            | "skill.md"
            | "codeowners"
            | ".mcp.json"
    )
}

/// Returns `true` when `rel_path` targets `.srx/blobs` (or contains `.srx` + `blobs` with
/// unsafe canonicalization characters/segments). Leaves unrelated paths as `false`.
pub fn is_blob_pointer_path(rel_path: &str) -> bool {
    let lower_raw = rel_path.to_ascii_lowercase();
    let mentions_blob_dir = lower_raw.contains(".srx") && lower_raw.contains("blobs");
    if rel_path
        .chars()
        .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return mentions_blob_dir;
    }
    let trimmed = rel_path.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.contains('\0') || trimmed.contains('\\') || trimmed.contains(':') {
        return mentions_blob_dir;
    }

    let mut normalized = trimmed;
    while let Some(rest) = normalized
        .strip_prefix("./")
        .or_else(|| normalized.strip_prefix('/'))
    {
        normalized = rest;
    }
    if normalized.is_empty() {
        return false;
    }

    let lower = normalized.to_ascii_lowercase();
    let segments: Vec<&str> = lower.split('/').collect();
    if segments
        .iter()
        .any(|s| s.is_empty() || *s == "." || *s == ".." || s.ends_with('.') || s.ends_with(' '))
    {
        return mentions_blob_dir;
    }

    segments
        .windows(2)
        .any(|w| w[0] == ".srx" && w[1] == "blobs")
}
