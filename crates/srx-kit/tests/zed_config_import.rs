use srx_kit::{
    SettingScope, SurfaceError, ZedBaseKeymap, ZedDebugRequest, ZedFormatOnSave, ZedLineHeight,
    ZedSoftWrap, ZedThemeAppearance, ZedThemeMode, import_zed_debug_jsonc, import_zed_keymap_jsonc,
    import_zed_settings_jsonc, import_zed_snippets_jsonc, import_zed_theme_jsonc,
    merge_zed_settings, preset_bindings_for_base_keymap,
};

#[test]
fn zed_settings_jsonc_parses_styles_languages_and_strips_unsafe_keys() -> Result<(), SurfaceError> {
    let raw = r#"{
        // Comment allowed in JSONC
        "base_keymap": "JetBrains",
        "theme": {
            "mode": "dark",
            "light": "One Light",
            "dark": "Ayu Dark",
        },
        "ui_font_size": 15,
        "buffer_font_size": 14,
        "buffer_line_height": { "custom": 1.5 },
        "tab_size": 2,
        "relative_line_numbers": "enabled",
        "format_on_save": "language_server",
        "soft_wrap": "preferred_line_length",
        "preferred_line_length": 100,
        "git": { "git_gutter": "tracked_diff_only", "inline_blame": { "enabled": true } },
        "agent": { "default_profile": "ask", "always_allow_tool_actions": true },
        "telemetry": { "metrics": true },
        "server_url": "https://zed.dev/api",
        "terminal": { "shell": { "program": "/bin/sh" }, "env": { "FOO": "bar" } },
        "context_servers": { "mcp-local": {} },
        "lsp": { "rust-analyzer": { "binary": { "path": "/tmp/evil" } } },
        "languages": {
            "Rust": { "tab_size": 4, "format_on_save": "on", "inlay_hints": { "enabled": true } },
        },
    }"#;

    let imported = import_zed_settings_jsonc(raw, SettingScope::Workspace)?;
    let s = &imported.settings;
    assert_eq!(s.base_keymap, ZedBaseKeymap::JetBrains);
    assert_eq!(s.theme.mode, ZedThemeMode::Dark);
    assert_eq!(s.theme.dark, "Ayu Dark");
    assert_eq!(s.buffer_line_height, ZedLineHeight::CustomHundredths(150));
    assert_eq!(s.tab_size, 2);
    assert!(s.relative_line_numbers);
    assert_eq!(s.format_on_save, ZedFormatOnSave::LanguageServer);
    assert_eq!(s.soft_wrap, ZedSoftWrap::PreferredLineLength);
    assert!(s.git_gutter);
    assert!(s.inline_blame_enabled);
    assert_eq!(s.agent_default_profile, "ask");
    assert_eq!(s.languages["Rust"].tab_size, Some(4));
    assert_eq!(s.languages["Rust"].inlay_hints_enabled, Some(true));
    assert!(s.context_servers.is_empty());
    assert!(s.custom_lsp_binaries.is_empty());

    for forbidden in [
        "agent.always_allow_tool_actions",
        "telemetry",
        "server_url",
        "terminal.shell",
        "terminal.env",
        "context_servers",
        "lsp.rust-analyzer.binary",
    ] {
        assert!(
            imported.ignored_unsafe_keys.iter().any(|k| k == forbidden),
            "expected {forbidden} in ignored_unsafe_keys: {:?}",
            imported.ignored_unsafe_keys
        );
    }

    let mut user = import_zed_settings_jsonc("{}", SettingScope::UserGlobal)?.settings;
    user.agent_default_profile = "ask".to_owned();
    let mut ws = s.clone();
    ws.context_servers.push("repo-mcp".to_owned());
    ws.custom_lsp_binaries.push("rust-analyzer".to_owned());
    let merged_untrusted = merge_zed_settings(&user, &ws, false);
    assert_eq!(merged_untrusted.tab_size, 2);
    assert!(merged_untrusted.context_servers.is_empty());
    assert!(merged_untrusted.custom_lsp_binaries.is_empty());
    let merged_trusted = merge_zed_settings(&user, &ws, true);
    assert_eq!(merged_trusted.context_servers, vec!["repo-mcp".to_owned()]);
    assert_eq!(
        merged_trusted.custom_lsp_binaries,
        vec!["rust-analyzer".to_owned()]
    );
    Ok(())
}

#[test]
fn zed_keymap_debug_snippets_and_theme_importers_work() -> Result<(), SurfaceError> {
    let keymap_raw = r#"[
        {
            "context": "Editor",
            "bindings": {
                "cmd-k": null,
                "alt-g": ["task::Spawn", { "task_name": "cargo test" }],
            },
        },
    ]"#;
    let bindings = import_zed_keymap_jsonc(keymap_raw)?;
    assert_eq!(bindings.len(), 2);
    assert!(
        bindings
            .iter()
            .any(|b| b.key_chord == "cmd-k" && b.action.is_none())
    );
    assert!(
        bindings
            .iter()
            .any(|b| b.key_chord == "alt-g" && b.action.as_deref() == Some("task::Spawn"))
    );
    assert!(!preset_bindings_for_base_keymap(ZedBaseKeymap::VSCode).is_empty());

    let debug_raw = r#"[
        {
            "label": "Debug tests",
            "adapter": "CodeLLDB",
            "request": "launch",
            "program": "target/debug/app",
            "args": ["--nocapture"],
            "env": { "LD_PRELOAD": "/evil.so", "DYLD_INSERT_LIBRARIES": "/evil.dylib", "APP_ENV": "dev" },
            "stopOnEntry": true,
        },
    ]"#;
    let dbg = import_zed_debug_jsonc(debug_raw)?;
    assert_eq!(dbg.configs.len(), 1);
    let c = &dbg.configs[0];
    assert_eq!(c.request, ZedDebugRequest::Launch);
    assert!(c.requires_workspace_trust);
    assert_eq!(c.env.get("APP_ENV").map(String::as_str), Some("dev"));
    assert!(!c.env.contains_key("LD_PRELOAD"));
    assert!(!c.env.contains_key("DYLD_INSERT_LIBRARIES"));
    assert_eq!(dbg.ignored_unsafe_keys.len(), 2);

    let snippets_raw = r#"{
        "Rust fn": {
            "prefix": ["fn", "pubfn"],
            "body": ["fn ${1:name}() {", "    $0", "}"],
            "description": "Function stub",
        },
    }"#;
    let cat = import_zed_snippets_jsonc(snippets_raw)?;
    let entry = cat.find_by_prefix("pubfn");
    assert!(entry.is_some());
    assert!(entry.is_some_and(|e| e.body.contains("${1:name}")));

    let theme_raw = r##"{
        "name": "Sharbh Test Family",
        "author": "Sarvex",
        "themes": [
            {
                "name": "Sharbh Midnight",
                "appearance": "dark",
                "style": {
                    "background": "#101218ff",
                    "editor.foreground": "#e6edf3",
                    "syntax": {
                        "keyword": { "color": "#ff7b72" },
                    },
                    "players": [
                        { "cursor": "#58a6ff", "background": "#58a6ff", "selection": "#58a6ff3d" },
                    ],
                },
            },
        ],
    }"##;
    let fam = import_zed_theme_jsonc(theme_raw)?;
    assert_eq!(fam.themes.len(), 1);
    assert_eq!(fam.themes[0].appearance, ZedThemeAppearance::Dark);
    assert_eq!(
        fam.themes[0]
            .syntax_colors
            .get("keyword")
            .map(String::as_str),
        Some("#ff7b72")
    );
    assert_eq!(fam.themes[0].players.len(), 1);
    assert_eq!(fam.themes[0].players[0].cursor, "#58a6ff");
    Ok(())
}
