use crate::guard::escape_json_str;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub const DOOR_SOURCES_DIR: &str = "templates/doors";
pub const MAX_DOOR_BYTES: usize = 3500;
pub const GENERATED_MARKER: &str = "<!-- srx:door:generated -->";
pub const RUNTIME_COUNT: usize = 6;

const CODEX_POLICY: &str = "policy:\n  allow_implicit_invocation: false\n";

const FORBIDDEN_RUNTIME_TOKENS: &[&str] = &[
    ".omo/",
    "/tmp/",
    "uv run",
    "just --justfile",
    "tools/maintainer",
];

const FORBIDDEN_STE_TERMS: &[&str] = &[
    "commence",
    "demonstrate",
    "ensure",
    "facilitate",
    "in order to",
    "leverage",
    "prior to",
    "subsequent to",
    "terminate",
    "utilize",
    "don't",
    "won't",
    "can't",
    "it's",
    "isn't",
    "aren't",
];

const COMMAND_DIRS: &[&str] = &[
    ".claude/commands",
    ".gemini/commands",
    ".opencode/commands",
    ".cursor/commands",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoorSource {
    pub stem: String,
    pub description: String,
    pub manual: bool,
    pub body: String,
    pub byte_len: usize,
}

fn validate_stem(stem: &str) -> Result<(), String> {
    if stem.is_empty() || stem.len() > 32 {
        return Err(format!("door stem '{stem}' length must be 1 to 32 bytes."));
    }
    let bytes = stem.as_bytes();
    if !bytes[0].is_ascii_lowercase() && !bytes[0].is_ascii_digit() {
        return Err(format!(
            "door stem '{stem}' must start with a lowercase letter or digit."
        ));
    }
    if !stem
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(format!(
            "door stem '{stem}' allows only lowercase letters, digits, and '-'."
        ));
    }
    Ok(())
}

fn parse_door_source(stem: &str, raw: &str) -> Result<DoorSource, String> {
    validate_stem(stem)?;
    let byte_len = raw.len();
    let normalized = raw.replace("\r\n", "\n");
    let Some(after_open) = normalized.strip_prefix("---\n") else {
        return Err(format!(
            "{DOOR_SOURCES_DIR}/{stem}.md: missing YAML frontmatter opening '---'."
        ));
    };
    let Some((front, rest)) = after_open.split_once("\n---\n") else {
        return Err(format!(
            "{DOOR_SOURCES_DIR}/{stem}.md: missing YAML frontmatter closing '---'."
        ));
    };

    let mut description: Option<String> = None;
    let mut manual = true;

    for line in front.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, val)) = trimmed.split_once(':') else {
            return Err(format!(
                "{DOOR_SOURCES_DIR}/{stem}.md: invalid frontmatter line '{trimmed}'."
            ));
        };
        let key = key.trim();
        let val = val.trim();
        match key {
            "description" => {
                let unquoted = strip_matching_quotes(val);
                if unquoted.is_empty() {
                    return Err(format!(
                        "{DOOR_SOURCES_DIR}/{stem}.md: description cannot be empty."
                    ));
                }
                description = Some(unquoted);
            }
            "manual" => {
                manual = match val {
                    "true" => true,
                    "false" => false,
                    _ => {
                        return Err(format!(
                            "{DOOR_SOURCES_DIR}/{stem}.md: manual must be 'true' or 'false'."
                        ));
                    }
                };
            }
            other => {
                return Err(format!(
                    "{DOOR_SOURCES_DIR}/{stem}.md: unknown frontmatter key '{other}'."
                ));
            }
        }
    }

    let description = description.ok_or_else(|| {
        format!("{DOOR_SOURCES_DIR}/{stem}.md: missing required 'description' field.")
    })?;
    let body = rest.trim_matches('\n').to_owned();
    if body.is_empty() {
        return Err(format!(
            "{DOOR_SOURCES_DIR}/{stem}.md: body cannot be empty."
        ));
    }

    Ok(DoorSource {
        stem: stem.to_owned(),
        description,
        manual,
        body,
        byte_len,
    })
}

fn strip_matching_quotes(val: &str) -> String {
    if val.len() >= 2
        && ((val.starts_with('"') && val.ends_with('"'))
            || (val.starts_with('\'') && val.ends_with('\'')))
    {
        let inner = &val[1..val.len() - 1];
        if val.starts_with('"') {
            inner.replace("\\\"", "\"").replace("\\\\", "\\")
        } else {
            inner.to_owned()
        }
    } else {
        val.to_owned()
    }
}

fn load_sources(repo: &Path) -> Result<Vec<DoorSource>, String> {
    let dir = repo.join(DOOR_SOURCES_DIR);
    if !dir.is_dir() {
        return Err(format!(
            "door source directory not found: {}.",
            dir.display()
        ));
    }
    let mut entries = Vec::new();
    let rd = fs::read_dir(&dir).map_err(|e| format!("failed to read {}: {e}", dir.display()))?;
    for entry in rd {
        let entry = entry.map_err(|e| format!("failed to read directory entry: {e}"))?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| format!("invalid door filename: {}", path.display()))?;
        let raw = fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        entries.push(parse_door_source(stem, &raw)?);
    }
    entries.sort_by(|a, b| a.stem.cmp(&b.stem));
    Ok(entries)
}

fn validate_source(src: &DoorSource) -> Vec<String> {
    let mut errs = Vec::new();
    let rel = format!("{DOOR_SOURCES_DIR}/{}.md", src.stem);

    if src.byte_len > MAX_DOOR_BYTES {
        errs.push(format!(
            "{rel}: size {} bytes exceeds MAX_DOOR_BYTES ({MAX_DOOR_BYTES}).",
            src.byte_len
        ));
    }

    let combined = format!("{}\n{}", src.description, src.body);
    for token in FORBIDDEN_RUNTIME_TOKENS {
        if combined.contains(token) {
            errs.push(format!("{rel}: forbidden runtime token '{token}'."));
        }
    }

    let desc_lower = strip_inline_code(&src.description).to_lowercase();
    for term in FORBIDDEN_STE_TERMS {
        if contains_word(&desc_lower, term) {
            errs.push(format!(
                "{rel}: forbidden STE term '{term}' in description."
            ));
        }
    }

    let mut in_fence = false;
    let mut fence_marker = String::new();
    for (idx, line) in src.body.lines().enumerate() {
        if update_fence(line, &mut in_fence, &mut fence_marker) || in_fence {
            continue;
        }
        let cleaned = strip_inline_code(line).to_lowercase();
        for term in FORBIDDEN_STE_TERMS {
            if contains_word(&cleaned, term) {
                errs.push(format!(
                    "{rel}:{}: forbidden STE term '{term}' in body.",
                    idx + 1
                ));
            }
        }
    }

    errs
}

fn update_fence(line: &str, in_fence: &mut bool, marker: &mut String) -> bool {
    let trimmed = line.trim_start();
    let ch = if trimmed.starts_with('`') {
        '`'
    } else if trimmed.starts_with('~') {
        '~'
    } else {
        return false;
    };
    let count = trimmed.chars().take_while(|&c| c == ch).count();
    if count < 3 {
        return false;
    }
    if !*in_fence {
        *in_fence = true;
        *marker = std::iter::repeat_n(ch, count).collect();
        true
    } else if let Some(first) = marker.chars().next()
        && ch == first
        && count >= marker.len()
        && trimmed[count..].trim().is_empty()
    {
        *in_fence = false;
        marker.clear();
        true
    } else {
        false
    }
}

fn strip_inline_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
        } else if !in_code {
            out.push(ch);
        }
    }
    out
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    let mut start = 0;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let end = abs + needle.len();
        let prev_ok = abs == 0
            || !haystack[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        let next_ok = end == haystack.len()
            || !haystack[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if prev_ok && next_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

fn escape_toml_multiline(body: &str) -> String {
    body.replace('\\', "\\\\").replace("\"\"\"", "\\\"\"\"")
}

fn render_all(sources: &[DoorSource]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for src in sources {
        let stem = &src.stem;
        let desc_escaped = escape_json_str(&src.description);
        let body_arg = src.body.replace("$ARGUMENTS", "<argument>");
        let body_gemini = src.body.replace("$ARGUMENTS", "{{args}}");

        // 1. Canonical Agent Skills (.agents/skills/<stem>/SKILL.md)
        let manual_line = if src.manual {
            "disable-model-invocation: true\n"
        } else {
            ""
        };
        out.insert(
            format!(".agents/skills/{stem}/SKILL.md"),
            format!(
                "---\nname: {stem}\ndescription: \"{desc_escaped}\"\n{manual_line}---\n\n{body_arg}\n\n{GENERATED_MARKER}\n"
            ),
        );

        // 2. Codex implicit invocation policy (.agents/skills/<stem>/agents/openai.yaml)
        if src.manual {
            out.insert(
                format!(".agents/skills/{stem}/agents/openai.yaml"),
                CODEX_POLICY.to_owned(),
            );
        }

        // 3. Claude Code (.claude/commands/<stem>.md)
        out.insert(
            format!(".claude/commands/{stem}.md"),
            format!(
                "---\ndescription: \"{desc_escaped}\"\n---\n\n{}\n\n{GENERATED_MARKER}\n",
                src.body
            ),
        );

        // 4. Gemini CLI (.gemini/commands/<stem>.toml)
        let gemini_prompt = escape_toml_multiline(&body_gemini);
        out.insert(
            format!(".gemini/commands/{stem}.toml"),
            format!("description = \"{desc_escaped}\"\nprompt = \"\"\"\n{gemini_prompt}\n\"\"\"\n"),
        );

        // 5. OpenCode (.opencode/commands/<stem>.md)
        out.insert(
            format!(".opencode/commands/{stem}.md"),
            format!(
                "---\ndescription: \"{desc_escaped}\"\n---\n\n{}\n\n{GENERATED_MARKER}\n",
                src.body
            ),
        );

        // 6. Cursor (.cursor/commands/<stem>.md)
        out.insert(
            format!(".cursor/commands/{stem}.md"),
            format!(
                "---\ndescription: \"{desc_escaped}\"\n---\n\n{body_arg}\n\n{GENERATED_MARKER}\n"
            ),
        );
    }
    out
}

fn find_orphans(repo: &Path, expected: &BTreeMap<String, String>) -> Vec<String> {
    let expected_keys: BTreeSet<&str> = expected.keys().map(String::as_str).collect();
    let mut found = Vec::new();

    for dir_rel in COMMAND_DIRS {
        let dir = repo.join(dir_rel);
        if !dir.is_dir() {
            continue;
        }
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let rel = format!("{dir_rel}/{}", entry.file_name().to_string_lossy());
            if !expected_keys.contains(rel.as_str()) {
                found.push(rel);
            }
        }
    }

    // For .agents/skills/, only inspect generated doors (preserve hand-authored skills such as worktree-commit).
    let skills_dir = repo.join(".agents/skills");
    if skills_dir.is_dir()
        && let Ok(rd) = fs::read_dir(&skills_dir)
    {
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let skill_rel = format!(".agents/skills/{name}/SKILL.md");
            if expected_keys.contains(skill_rel.as_str()) {
                let policy_rel = format!(".agents/skills/{name}/agents/openai.yaml");
                if !expected_keys.contains(policy_rel.as_str()) && repo.join(&policy_rel).is_file()
                {
                    found.push(policy_rel);
                }
                continue;
            }
            let skill_path = path.join("SKILL.md");
            if skill_path.is_file()
                && let Ok(text) = fs::read_to_string(&skill_path)
                && text.contains(GENERATED_MARKER)
            {
                found.push(skill_rel);
                let policy_rel = format!(".agents/skills/{name}/agents/openai.yaml");
                if repo.join(&policy_rel).is_file() {
                    found.push(policy_rel);
                }
            }
        }
    }

    found.sort();
    found
}

/// List canonical door templates sorted by stem.
pub fn list_doors(repo: &Path) -> Result<Vec<(String, String, usize)>, String> {
    let sources = load_sources(repo)?;
    Ok(sources
        .into_iter()
        .map(|s| (s.stem, s.description, s.byte_len))
        .collect())
}

/// Render all door templates across the Core 6 agent runtimes and remove stale generated orphans.
pub fn render_doors(repo: &Path, dry_run: bool) -> Result<Vec<String>, String> {
    let sources = load_sources(repo)?;
    if sources.is_empty() {
        return Err(format!("no door templates found in {DOOR_SOURCES_DIR}/."));
    }

    let mut validation_errors = Vec::new();
    for src in &sources {
        validation_errors.extend(validate_source(src));
    }
    if !validation_errors.is_empty() {
        return Err(validation_errors.join("\n"));
    }

    let expected = render_all(&sources);
    let mut touched = Vec::new();

    for (rel, content) in &expected {
        let abs = repo.join(rel);
        let unchanged = fs::read_to_string(&abs).ok().as_deref() == Some(content.as_str());
        if unchanged {
            continue;
        }
        if !dry_run {
            if let Some(parent) = abs.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
            }
            fs::write(&abs, content)
                .map_err(|e| format!("failed to write {}: {e}", abs.display()))?;
        }
        touched.push(rel.clone());
    }

    for rel in find_orphans(repo, &expected) {
        if !dry_run {
            let abs = repo.join(&rel);
            let _ = fs::remove_file(&abs);
            if let Some(parent) = abs.parent()
                && parent.starts_with(repo.join(".agents/skills"))
            {
                let _ = fs::remove_dir(parent);
                if let Some(grand) = parent.parent()
                    && grand.starts_with(repo.join(".agents/skills"))
                    && grand != repo.join(".agents/skills")
                {
                    let _ = fs::remove_dir(grand);
                }
            }
        }
        touched.push(format!("delete:{rel}"));
    }

    touched.sort();
    Ok(touched)
}

/// Check door sources and rendered files for drift, orphans, size limits, and style violations.
pub fn check_doors(repo: &Path) -> Result<Vec<String>, String> {
    let sources = load_sources(repo)?;
    if sources.is_empty() {
        return Ok(vec![format!(
            "no door templates found in {DOOR_SOURCES_DIR}/."
        )]);
    }

    let mut violations = Vec::new();
    for src in &sources {
        violations.extend(validate_source(src));
    }

    let expected = render_all(&sources);
    for (rel, content) in &expected {
        let abs = repo.join(rel);
        if !abs.is_file() {
            violations.push(format!(
                "missing rendered door: {rel} (run `srx-flow doors render`)."
            ));
            continue;
        }
        let actual = fs::read_to_string(&abs)
            .map_err(|e| format!("failed to read {}: {e}", abs.display()))?;
        if actual != *content {
            violations.push(format!(
                "drifted rendered door: {rel} (run `srx-flow doors render`)."
            ));
        }
    }

    for rel in find_orphans(repo, &expected) {
        violations.push(format!(
            "orphan rendered door: {rel} (no matching template in {DOOR_SOURCES_DIR}/)."
        ));
    }

    Ok(violations)
}
