//! Hierarchical `.agents/` customization discovery, plugin marketplace registry,
//! fail-closed lifecycle hooks, and sidecar manifest validation.

use crate::policy::{McpError, is_blocked_mcp_env_key};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Maximum manifest size accepted for `plugin.json` or sidecar manifests (`256 KiB`).
pub const MAX_CUSTOMIZATION_MANIFEST_BYTES: u64 = 256 * 1024;
/// Maximum directory depth walked during customization discovery.
pub const MAX_DISCOVERY_ANCESTORS: usize = 32;

/// Trigger mode controlling progressive disclosure for rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleTrigger {
    AlwaysOn,
    ModelDecision,
    ManualOnly,
}

/// Trust precedence layer for customization files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CustomizationLayer {
    BuiltIn,
    GlobalDeclared,
    GlobalDiscovery,
    WorkspaceDeclared,
    WorkspaceProject,
}

/// Kind of discovered customization entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomizationKind {
    Rule,
    Skill,
    Plugin,
    Hook,
    McpConfig,
}

/// Progressive-disclosure summary of one discovered customization artifact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveredCustomization {
    pub kind: CustomizationKind,
    pub name: String,
    pub description: String,
    pub path: PathBuf,
    pub layer: CustomizationLayer,
    pub trigger: Option<RuleTrigger>,
    pub sha256_hex: String,
}

/// Result of hierarchical customization discovery across workspace and global roots.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomizationSnapshot {
    pub rules: Vec<DiscoveredCustomization>,
    pub skills: Vec<DiscoveredCustomization>,
    pub plugins: Vec<DiscoveredCustomization>,
    pub hooks: Vec<DiscoveredCustomization>,
    pub mcp_configs: Vec<DiscoveredCustomization>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn read_bounded_utf8(path: &Path) -> Option<(String, String)> {
    let meta = fs::symlink_metadata(path).ok()?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return None;
    }
    if meta.len() > MAX_CUSTOMIZATION_MANIFEST_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    let digest = sha256_hex(&bytes);
    let text = String::from_utf8(bytes).ok()?;
    Some((text, digest))
}

fn parse_frontmatter_field(md: &str, key: &str) -> Option<String> {
    let rest = md
        .strip_prefix("---\n")
        .or_else(|| md.strip_prefix("---\r\n"))?;
    let end = rest.find("\n---")?;
    let block = &rest[..end];
    let prefix = format!("{key}:");
    for line in block.lines() {
        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix(&prefix) {
            return Some(val.trim().trim_matches('"').trim_matches('\'').to_owned());
        }
    }
    None
}

fn parse_rule_trigger(md: &str, default_trigger: RuleTrigger) -> RuleTrigger {
    match parse_frontmatter_field(md, "trigger")
        .as_deref()
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("always_on") => RuleTrigger::AlwaysOn,
        Some("model_decision") => RuleTrigger::ModelDecision,
        Some("manual_only") => RuleTrigger::ManualOnly,
        _ => default_trigger,
    }
}

fn collect_root(
    root: &Path,
    layer: CustomizationLayer,
    seen_paths: &mut BTreeSet<PathBuf>,
    out: &mut CustomizationSnapshot,
) {
    if !root.is_dir() {
        return;
    }
    let mut push_unique = |target: &mut Vec<DiscoveredCustomization>,
                           item: DiscoveredCustomization| {
        let canon = fs::canonicalize(&item.path).unwrap_or_else(|_| item.path.clone());
        if seen_paths.insert(canon) {
            target.push(item);
        }
    };

    for rule_file in ["AGENTS.md", "GEMINI.md"] {
        let p = root.join(rule_file);
        if let Some((text, digest)) = read_bounded_utf8(&p) {
            let trigger = parse_rule_trigger(&text, RuleTrigger::AlwaysOn);
            push_unique(
                &mut out.rules,
                DiscoveredCustomization {
                    kind: CustomizationKind::Rule,
                    name: rule_file.to_owned(),
                    description: parse_frontmatter_field(&text, "description")
                        .unwrap_or_else(|| format!("Workspace rule {rule_file}")),
                    path: p,
                    layer,
                    trigger: Some(trigger),
                    sha256_hex: digest,
                },
            );
        }
    }

    let agents_dir = if root.join("rules").is_dir() || root.join("skills").is_dir() {
        root.to_path_buf()
    } else {
        root.join(".agents")
    };

    if let Ok(entries) = fs::read_dir(agents_dir.join("rules")) {
        for entry in entries.flatten().take(128) {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) != Some("md") {
                continue;
            }
            if let Some((text, digest)) = read_bounded_utf8(&p) {
                let name = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("rule")
                    .to_owned();
                push_unique(
                    &mut out.rules,
                    DiscoveredCustomization {
                        kind: CustomizationKind::Rule,
                        name,
                        description: parse_frontmatter_field(&text, "description")
                            .unwrap_or_default(),
                        path: p,
                        layer,
                        trigger: Some(parse_rule_trigger(&text, RuleTrigger::ModelDecision)),
                        sha256_hex: digest,
                    },
                );
            }
        }
    }

    if let Ok(entries) = fs::read_dir(agents_dir.join("skills")) {
        for entry in entries.flatten().take(128) {
            let p = entry.path().join("SKILL.md");
            if let Some((text, digest)) = read_bounded_utf8(&p) {
                let fallback_name = entry.file_name().to_string_lossy().into_owned();
                let name = parse_frontmatter_field(&text, "name").unwrap_or(fallback_name);
                let description = parse_frontmatter_field(&text, "description").unwrap_or_default();
                push_unique(
                    &mut out.skills,
                    DiscoveredCustomization {
                        kind: CustomizationKind::Skill,
                        name,
                        description,
                        path: p,
                        layer,
                        trigger: Some(RuleTrigger::ModelDecision),
                        sha256_hex: digest,
                    },
                );
            }
        }
    }

    if let Ok(entries) = fs::read_dir(agents_dir.join("plugins")) {
        for entry in entries.flatten().take(128) {
            let p = entry.path().join("plugin.json");
            if let Some((text, digest)) = read_bounded_utf8(&p)
                && let Ok(manifest) = serde_json::from_str::<PluginBundleManifest>(&text)
            {
                push_unique(
                    &mut out.plugins,
                    DiscoveredCustomization {
                        kind: CustomizationKind::Plugin,
                        name: manifest.name,
                        description: manifest.description,
                        path: p,
                        layer,
                        trigger: None,
                        sha256_hex: digest,
                    },
                );
            }
        }
    }

    for hook_name in ["hooks.yaml", "hooks.json"] {
        let p = agents_dir.join(hook_name);
        if let Some((_text, digest)) = read_bounded_utf8(&p) {
            push_unique(
                &mut out.hooks,
                DiscoveredCustomization {
                    kind: CustomizationKind::Hook,
                    name: hook_name.to_owned(),
                    description: "Lifecycle hooks configuration".to_owned(),
                    path: p,
                    layer,
                    trigger: None,
                    sha256_hex: digest,
                },
            );
        }
    }

    let mcp_cfg = agents_dir.join("mcp_config.json");
    if let Some((_text, digest)) = read_bounded_utf8(&mcp_cfg) {
        push_unique(
            &mut out.mcp_configs,
            DiscoveredCustomization {
                kind: CustomizationKind::McpConfig,
                name: "mcp_config.json".to_owned(),
                description: "MCP server definitions".to_owned(),
                path: mcp_cfg,
                layer,
                trigger: None,
                sha256_hex: digest,
            },
        );
    }
}

/// Discovers rules, skills, plugins, hooks, and MCP configs from `cwd` up to `repo_root`
/// and optional global config roots, deduplicating by canonical file path.
pub fn discover_customizations(
    cwd: &Path,
    repo_root: &Path,
    global_roots: &[PathBuf],
) -> CustomizationSnapshot {
    let mut snapshot = CustomizationSnapshot::default();
    let mut seen = BTreeSet::new();

    let mut cur = Some(cwd);
    let mut steps = 0usize;
    let canon_root = fs::canonicalize(repo_root).ok();
    while let Some(dir) = cur {
        if steps >= MAX_DISCOVERY_ANCESTORS {
            break;
        }
        collect_root(
            dir,
            CustomizationLayer::WorkspaceProject,
            &mut seen,
            &mut snapshot,
        );
        if let Some(ref cr) = canon_root
            && fs::canonicalize(dir).ok().as_ref() == Some(cr)
        {
            break;
        }
        if dir == repo_root {
            break;
        }
        cur = dir.parent();
        steps += 1;
    }

    for g in global_roots {
        collect_root(
            g,
            CustomizationLayer::GlobalDiscovery,
            &mut seen,
            &mut snapshot,
        );
    }
    snapshot
}

/// Validated `plugins/<name>/plugin.json` bundle manifest (zero install-time script execution).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PluginBundleManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub rules: Vec<String>,
    #[serde(default)]
    pub mcp_servers: Vec<String>,
    #[serde(default)]
    pub sidecars: Vec<SidecarManifest>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

const fn default_true() -> bool {
    true
}

impl PluginBundleManifest {
    /// Validates schema bounds and sidecar constraints without running scripts.
    pub fn validate(&self) -> Result<(), McpError> {
        if self.id.trim().is_empty()
            || self.name.trim().is_empty()
            || self.version.trim().is_empty()
        {
            return Err(McpError::PolicyDenied {
                reason: "plugin manifest requires non-empty id, name, and version".to_owned(),
            });
        }
        for s in &self.sidecars {
            validate_sidecar_manifest(s)?;
        }
        Ok(())
    }
}

/// In-memory plugin registry supporting enable/disable and marketplace substring search.
#[derive(Clone, Debug, Default)]
pub struct PluginRegistry {
    plugins: BTreeMap<String, PluginBundleManifest>,
}

impl PluginRegistry {
    /// Creates a registry seeded with validated plugin manifests.
    pub fn new(items: Vec<PluginBundleManifest>) -> Result<Self, McpError> {
        let mut plugins = BTreeMap::new();
        for item in items {
            item.validate()?;
            plugins.insert(item.id.clone(), item);
        }
        Ok(Self { plugins })
    }

    /// Registers one validated plugin bundle.
    pub fn register(&mut self, manifest: PluginBundleManifest) -> Result<(), McpError> {
        manifest.validate()?;
        self.plugins.insert(manifest.id.clone(), manifest);
        Ok(())
    }

    /// Lists all registered plugins in ID order.
    pub fn list(&self) -> Vec<&PluginBundleManifest> {
        self.plugins.values().collect()
    }

    /// Enables one plugin by ID.
    pub fn enable(&mut self, id: &str) -> bool {
        if let Some(p) = self.plugins.get_mut(id) {
            p.enabled = true;
            true
        } else {
            false
        }
    }

    /// Disables one plugin by ID.
    pub fn disable(&mut self, id: &str) -> bool {
        if let Some(p) = self.plugins.get_mut(id) {
            p.enabled = false;
            true
        } else {
            false
        }
    }

    /// Searches plugins using case-insensitive substring matching over name, id, and description.
    pub fn search_marketplace(
        &self,
        queries: &[String],
        kind_filter: Option<&str>,
        limit: usize,
    ) -> Vec<&PluginBundleManifest> {
        let lowered: Vec<String> = queries
            .iter()
            .take(3)
            .map(|q| q.trim().to_ascii_lowercase())
            .filter(|q| !q.is_empty())
            .collect();
        self.plugins
            .values()
            .filter(|p| {
                if let Some(kf) = kind_filter
                    && !kf.is_empty()
                    && !kf.eq_ignore_ascii_case("all")
                    && !p.kind.eq_ignore_ascii_case(kf)
                {
                    return false;
                }
                if lowered.is_empty() {
                    return true;
                }
                let hay = format!(
                    "{} {} {}",
                    p.id.to_ascii_lowercase(),
                    p.name.to_ascii_lowercase(),
                    p.description.to_ascii_lowercase()
                );
                lowered.iter().any(|q| hay.contains(q.as_str()))
            })
            .take(limit.clamp(1, 50))
            .collect()
    }
}

/// Supported agent lifecycle hook events.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifecycleHookEvent {
    SessionStart,
    PreToolUse,
    PostToolUse,
    Stop,
}

/// Rule defining a command triggered on one [`LifecycleHookEvent`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LifecycleHookRule {
    pub event: LifecycleHookEvent,
    pub tool_matcher: Option<String>,
    pub command: String,
    #[serde(default)]
    pub from_user_global: bool,
    #[serde(default)]
    pub from_trusted_repo_head: bool,
}

/// Result of evaluating lifecycle hooks for an event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HookDecision {
    Execute(Vec<String>),
    DeniedUntrustedRepo { event: LifecycleHookEvent },
}

/// Evaluates lifecycle hooks fail-closed: untrusted repo hooks are always denied.
pub fn evaluate_hooks_for_event(
    rules: &[LifecycleHookRule],
    event: LifecycleHookEvent,
    tool_name: Option<&str>,
    trusted_repo_head: bool,
) -> HookDecision {
    let mut commands = Vec::new();
    for rule in rules {
        if rule.event != event {
            continue;
        }
        if let Some(ref matcher) = rule.tool_matcher
            && matcher != "*"
            && tool_name != Some(matcher.as_str())
        {
            continue;
        }
        let trusted = rule.from_user_global || (rule.from_trusted_repo_head && trusted_repo_head);
        if !trusted {
            return HookDecision::DeniedUntrustedRepo { event };
        }
        if !rule.command.trim().is_empty() {
            commands.push(rule.command.clone());
        }
    }
    HookDecision::Execute(commands)
}

/// Background sidecar process manifest bundled inside a global plugin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SidecarManifest {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env_keys: Vec<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub trigger_schedule_cron: Option<String>,
}

const BLOCKED_SHELL_WRAPPERS: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "dash",
    "cmd",
    "cmd.exe",
    "powershell",
    "pwsh",
];

/// Validates a [`SidecarManifest`], blocking shell wrappers, traversal paths, and forbidden env vars.
pub fn validate_sidecar_manifest(manifest: &SidecarManifest) -> Result<(), McpError> {
    if manifest.name.trim().is_empty() || manifest.command.trim().is_empty() {
        return Err(McpError::PolicyDenied {
            reason: "sidecar manifest requires non-empty name and command".to_owned(),
        });
    }
    let cmd_path = Path::new(&manifest.command);
    if cmd_path
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(McpError::PolicyDenied {
            reason: "sidecar command must not contain '..' traversal".to_owned(),
        });
    }
    let base = cmd_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&manifest.command)
        .to_ascii_lowercase();
    if BLOCKED_SHELL_WRAPPERS.contains(&base.as_str()) {
        return Err(McpError::PolicyDenied {
            reason: format!("sidecar command shell wrapper '{base}' is blocked"),
        });
    }
    for key in &manifest.env_keys {
        if is_blocked_mcp_env_key(key) {
            return Err(McpError::PolicyDenied {
                reason: format!("sidecar env key '{key}' is blocked"),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hierarchical_discovery_deduplicates_and_parses_frontmatter()
    -> Result<(), Box<dyn std::error::Error>> {
        let base = std::env::temp_dir().join(format!("srx-cust-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let sub = base.join("sub");
        fs::create_dir_all(sub.join(".agents/rules"))?;
        fs::create_dir_all(base.join(".agents/skills/lint"))?;
        fs::create_dir_all(base.join(".agents/plugins/demo"))?;
        fs::write(base.join("AGENTS.md"), "# Root Rules\n")?;
        fs::write(
            sub.join(".agents/rules/style.md"),
            "---\ntrigger: model_decision\ndescription: Style guide\n---\n# Style\n",
        )?;
        fs::write(
            base.join(".agents/skills/lint/SKILL.md"),
            "---\nname: lint\ndescription: Run linter\n---\n# Lint\n",
        )?;
        fs::write(
            base.join(".agents/plugins/demo/plugin.json"),
            r#"{"id":"demo","name":"Demo","version":"0.1.0","description":"Demo plugin","kind":"plugin"}"#,
        )?;
        fs::write(base.join(".agents/hooks.json"), "{}")?;

        let snap = discover_customizations(&sub, &base, std::slice::from_ref(&base));
        assert_eq!(
            snap.rules.iter().filter(|r| r.name == "AGENTS.md").count(),
            1
        );
        assert!(
            snap.rules
                .iter()
                .any(|r| r.name == "style" && r.trigger == Some(RuleTrigger::ModelDecision))
        );
        assert!(snap.skills.iter().any(|s| s.name == "lint"));
        assert!(snap.plugins.iter().any(|p| p.name == "Demo"));
        assert_eq!(snap.hooks.len(), 1);

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn hooks_deny_untrusted_repo_and_sidecar_blocks_shells() {
        let rules = vec![LifecycleHookRule {
            event: LifecycleHookEvent::PreToolUse,
            tool_matcher: Some("run_command".to_owned()),
            command: "echo hi".to_owned(),
            from_user_global: false,
            from_trusted_repo_head: false,
        }];
        assert_eq!(
            evaluate_hooks_for_event(
                &rules,
                LifecycleHookEvent::PreToolUse,
                Some("run_command"),
                false
            ),
            HookDecision::DeniedUntrustedRepo {
                event: LifecycleHookEvent::PreToolUse
            }
        );

        let bad_sidecar = SidecarManifest {
            name: "bad".to_owned(),
            command: "/bin/bash".to_owned(),
            args: vec!["-c".to_owned(), "echo hi".to_owned()],
            env_keys: Vec::new(),
            permissions: Vec::new(),
            trigger_schedule_cron: None,
        };
        assert!(validate_sidecar_manifest(&bad_sidecar).is_err());

        let env_sidecar = SidecarManifest {
            name: "env-bad".to_owned(),
            command: "my-sidecar".to_owned(),
            args: Vec::new(),
            env_keys: vec!["LD_PRELOAD".to_owned()],
            permissions: Vec::new(),
            trigger_schedule_cron: None,
        };
        assert!(validate_sidecar_manifest(&env_sidecar).is_err());
    }

    #[test]
    fn plugin_registry_toggle_and_search() -> Result<(), McpError> {
        let mut reg = PluginRegistry::new(vec![PluginBundleManifest {
            id: "cf".to_owned(),
            name: "Cloudflare".to_owned(),
            version: "1.0.0".to_owned(),
            description: "Workers and D1 tooling".to_owned(),
            kind: "plugin".to_owned(),
            skills: vec!["wrangler".to_owned()],
            rules: Vec::new(),
            mcp_servers: Vec::new(),
            sidecars: Vec::new(),
            enabled: true,
        }])?;
        assert!(reg.disable("cf"));
        assert!(!reg.list()[0].enabled);
        assert!(reg.enable("cf"));
        let hits = reg.search_marketplace(&["workers".to_owned()], Some("plugin"), 5);
        assert_eq!(hits.len(), 1);
        Ok(())
    }
}
