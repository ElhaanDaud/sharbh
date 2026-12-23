//! Wave 2 Zed tasks runner tests (`FF-160`).

use srx_kernel::{
    TaskError, WorkspaceTrustDecision, WorkspaceTrustStore, ZedTaskContext,
    expand_zed_task_variables, import_zed_tasks_jsonc, parse_srx_tasks_toml,
    plan_zed_task_execution,
};

#[test]
fn parses_srx_tasks_toml_and_imports_zed_tasks_jsonc() -> Result<(), TaskError> {
    let toml_raw = r#"
version = 1
[[tasks]]
label = "test-current"
command = "cargo"
args = ["test", "$ZED_SYMBOL"]
group = "test"
"#;
    let from_toml = parse_srx_tasks_toml(toml_raw)?;
    assert_eq!(from_toml.tasks.len(), 1);

    let jsonc_raw = r#"
    // Zed tasks.json import
    [
      {
        "label": "run-file",
        "command": "cargo",
        "args": ["test", "--", "$ZED_FILE", "$ZED_ROW:$ZED_COLUMN"],
        "cwd": "$ZED_WORKTREE_ROOT",
        "reveal": "always",
        "hide": "never",
        "tags": ["test"],
        "allow_concurrent_runs": true
      }
    ]
    "#;
    let manifest = import_zed_tasks_jsonc(jsonc_raw)?;
    let spec = manifest
        .get("run-file")
        .ok_or_else(|| TaskError::TaskNotFound("run-file".to_owned()))?;
    assert!(spec.auto_run_denied);
    assert!(spec.is_background);

    let ctx = ZedTaskContext {
        file: Some("src/lib.rs".to_owned()),
        worktree_root: Some("/repo".to_owned()),
        row: Some(12),
        column: Some(4),
        symbol: Some("my_fn".to_owned()),
        selected_text: Some("let x = 1;".to_owned()),
    };
    let argv = expand_zed_task_variables(spec, &ctx)?;
    assert_eq!(argv, vec!["test", "--", "src/lib.rs", "12:4"]);

    let mut trust = WorkspaceTrustStore::new();
    let err = plan_zed_task_execution(&manifest, "run-file", &ctx, &trust, "/repo");
    assert!(matches!(err, Err(TaskError::WorkspaceNotTrusted { .. })));

    trust.set_decision(
        "/repo",
        WorkspaceTrustDecision::Trusted,
        true,
        "user approved",
    )?;
    let plan = plan_zed_task_execution(&manifest, "run-file", &ctx, &trust, "/repo")?;
    assert_eq!(plan.program, "cargo");
    assert_eq!(plan.argv, argv);
    assert_eq!(plan.cwd.as_deref(), Some("/repo"));
    Ok(())
}

#[test]
fn rejects_shell_wrappers_forbidden_env_and_bidi_context() -> Result<(), TaskError> {
    let shell_json = r#"[{ "label": "bad", "command": "bash", "args": ["-c", "id"] }]"#;
    assert!(import_zed_tasks_jsonc(shell_json).is_err());

    let env_json =
        r#"[{ "label": "bad", "command": "cargo", "env": { "LD_PRELOAD": "/tmp/x.so" } }]"#;
    assert!(import_zed_tasks_jsonc(env_json).is_err());

    let manifest = parse_srx_tasks_toml(
        "version = 1\n[[tasks]]\nlabel = \"ok\"\ncommand = \"cargo\"\nargs = [\"$ZED_SYMBOL\"]\n",
    )?;
    let bad_ctx = ZedTaskContext {
        symbol: Some("foo\u{202E}bar".to_owned()),
        ..ZedTaskContext::default()
    };
    assert!(expand_zed_task_variables(&manifest.tasks[0], &bad_ctx).is_err());
    Ok(())
}

#[test]
fn single_pass_var_expansion_shell_wrappers_json_depth_and_trust_bounds() -> Result<(), TaskError> {
    // 1. Single-pass non-re-expansion and identifier boundary preservation.
    let manifest = parse_srx_tasks_toml(
        "version = 1\n[[tasks]]\nlabel = \"ok\"\ncommand = \"cargo\"\nargs = [\"$ZED_SELECTED_TEXT\", \"$ZED_FILE_EXT\"]\n",
    )?;
    let ctx = ZedTaskContext {
        file: Some("src/main.rs".to_owned()),
        selected_text: Some("$ZED_FILE".to_owned()),
        ..ZedTaskContext::default()
    };
    let expanded = expand_zed_task_variables(&manifest.tasks[0], &ctx)?;
    assert_eq!(expanded, vec!["$ZED_FILE", "$ZED_FILE_EXT"]);

    // 2. Traversal in context file/worktree_root rejected.
    let bad_file = ZedTaskContext {
        file: Some("../secret.rs".to_owned()),
        ..ZedTaskContext::default()
    };
    assert!(expand_zed_task_variables(&manifest.tasks[0], &bad_file).is_err());

    // 3. Expanded arg byte cap enforced.
    let big_manifest = parse_srx_tasks_toml(
        "version = 1\n[[tasks]]\nlabel = \"big\"\ncommand = \"cargo\"\nargs = [\"$ZED_SELECTED_TEXT$ZED_SELECTED_TEXT$ZED_SELECTED_TEXT\"]\n",
    )?;
    let big_ctx = ZedTaskContext {
        selected_text: Some("a".repeat(3_500)),
        ..ZedTaskContext::default()
    };
    assert!(expand_zed_task_variables(&big_manifest.tasks[0], &big_ctx).is_err());

    // 4. Shell wrappers rejected in TOML too.
    for cmd in ["bash", "sh", "cmd.exe", "pwsh", "env", "sudo", "script.bat"] {
        let toml_raw = format!("version = 1\n[[tasks]]\nlabel = \"bad\"\ncommand = \"{cmd}\"\n");
        assert!(
            parse_srx_tasks_toml(&toml_raw).is_err(),
            "expected shell wrapper rejection for {cmd}"
        );
    }

    // 5. JSON depth, embedded NUL, strict field types, and new forbidden env keys.
    let deep = format!("{}{}", "[".repeat(33), "]".repeat(33));
    assert!(import_zed_tasks_jsonc(&deep).is_err());
    assert!(import_zed_tasks_jsonc("[{\"label\":\"a\",\"command\":\"c\0d\"}]").is_err());
    for bad_json in [
        r#"[{"label":"a","command":"cargo","args":"not-array"}]"#,
        r#"[{"label":"a","command":"cargo","env":["not-obj"]}]"#,
        r#"[{"label":"a","command":"cargo","cwd":123}]"#,
        r#"[{"label":"a","command":"cargo","env":{"GIT_CONFIG_PARAMETERS":"x"}}]"#,
        r#"[{"label":"a","command":"cargo","env":{"CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER":"sh"}}]"#,
        r#"[{"label":"a","command":"cargo","env":{"JAVA_TOOL_OPTIONS":"-javaagent:/x.jar"}}]"#,
    ] {
        assert!(
            import_zed_tasks_jsonc(bad_json).is_err(),
            "expected rejection for {bad_json}"
        );
    }

    // 6. Trust store rejects invisible chars and oversized reason.
    let mut trust = WorkspaceTrustStore::new();
    assert!(
        trust
            .set_decision(
                "/repo",
                WorkspaceTrustDecision::Trusted,
                true,
                "bad\u{2028}r"
            )
            .is_err()
    );
    assert!(
        trust
            .set_decision(
                "/repo",
                WorkspaceTrustDecision::Trusted,
                true,
                "x".repeat(513)
            )
            .is_err()
    );
    Ok(())
}
