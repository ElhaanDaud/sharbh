//! Canonical case-folded protected-path matching for `Cedar` Invariant 3c.

/// Returns `true` when `rel_path` matches a protected path or fails canonicalization.
pub fn is_protected_path(rel_path: &str) -> bool {
    let trimmed = rel_path.trim();
    if trimmed.is_empty() || trimmed.contains('\0') || trimmed.contains('\\') {
        // Fail closed on empty, NUL, or ambiguous backslash paths.
        return true;
    }

    let normalized = trimmed.trim_start_matches("./").trim_start_matches('/');
    if normalized.is_empty() {
        return true;
    }

    let lower = normalized.to_ascii_lowercase();
    let segments: Vec<&str> = lower.split('/').collect();
    if segments
        .iter()
        .any(|s| s.is_empty() || *s == "." || *s == "..")
    {
        // Fail closed on traversal or unnormalized segments.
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
            )
        })
    {
        return true;
    }

    if segments.len() >= 2 && first == ".github" && segments[1] == "workflows" {
        return true;
    }

    if last.starts_with("rust-toolchain") || last == ".env" || last.starts_with(".env.") {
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
            | ".pip.conf"
            | "dockerfile"
            | "containerfile"
            | "agents.md"
            | "claude.md"
            | "design.md"
            | "skill.md"
            | ".mcp.json"
    )
}
