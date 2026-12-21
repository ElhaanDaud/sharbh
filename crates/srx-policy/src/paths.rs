//! Canonical case-folded protected-path matching for `Cedar` Invariant 3c.

fn is_bidi_override(ch: char) -> bool {
    matches!(
        ch,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
    )
}

/// Returns `true` when `rel_path` matches a protected path or fails canonicalization.
pub fn is_protected_path(rel_path: &str) -> bool {
    if rel_path
        .chars()
        .any(|c| c.is_control() || is_bidi_override(c))
    {
        // Fail closed on control characters or Bidi override spoofing.
        return true;
    }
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
