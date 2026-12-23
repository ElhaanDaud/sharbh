use srx_kernel::{
    MultiRootWorkspaceManifest, ProblemMatcherKind, ProblemSeverity, ProfileRegistry, TaskError,
    TasksManifest, WorkspaceTrustDecision, WorkspaceTrustStore, import_vscode_tasks_jsonc,
    import_vscode_workspace_jsonc, match_problem_line, resolve_task_order,
};

#[test]
fn tasks_manifest_topological_order_cycle_detection_and_trust_gate() {
    let toml_raw = r#"
version = 1

[[tasks]]
label = "codegen"
command = "cargo"
args = ["xtask", "docs", "sync"]
group = "build"

[[tasks]]
label = "test"
command = "cargo"
args = ["test", "--workspace"]
group = "test"
depends_on = ["codegen"]
problem_matchers = ["rustc"]
"#;
    let manifest = TasksManifest::from_toml(toml_raw).unwrap_or_else(|e| panic!("parse: {e}"));
    let err = resolve_task_order(
        &manifest,
        "test",
        "repo-a",
        WorkspaceTrustDecision::Restricted,
    );
    assert!(matches!(err, Err(TaskError::WorkspaceNotTrusted { .. })));

    let order = resolve_task_order(&manifest, "test", "repo-a", WorkspaceTrustDecision::Trusted)
        .unwrap_or_else(|e| panic!("resolve: {e}"));
    let labels: Vec<&str> = order.iter().map(|t| t.label.as_str()).collect();
    assert_eq!(labels, vec!["codegen", "test"]);

    let cycle_toml = r#"
version = 1
[[tasks]]
label = "a"
command = "echo"
depends_on = ["b"]
[[tasks]]
label = "b"
command = "echo"
depends_on = ["a"]
"#;
    let cyclic = TasksManifest::from_toml(cycle_toml).unwrap_or_else(|e| panic!("parse: {e}"));
    assert!(matches!(
        resolve_task_order(&cyclic, "a", "repo-a", WorkspaceTrustDecision::Trusted),
        Err(TaskError::DependencyCycle(_))
    ));
}

#[test]
fn vscode_tasks_import_denies_autorun_and_blocks_env_injection() {
    let jsonc = r#"{
        // VS Code tasks with runOn folderOpen
        "version": "2.0.0",
        "tasks": [
            {
                "label": "build-app",
                "command": "cargo",
                "args": ["build",],
                "group": { "kind": "build", "isDefault": true },
                "runOptions": { "runOn": "folderOpen" },
                "problemMatcher": ["$rustc"],
            }
        ],
    }"#;
    let manifest = import_vscode_tasks_jsonc(jsonc).unwrap_or_else(|e| panic!("import: {e}"));
    let task = manifest
        .get("build-app")
        .unwrap_or_else(|| panic!("missing task"));
    assert!(task.auto_run_denied);
    assert_eq!(task.problem_matchers, vec![ProblemMatcherKind::Rustc]);

    let poisoned = r#"{
        "version": "2.0.0",
        "tasks": [
            {
                "label": "bad",
                "command": "cargo",
                "options": { "env": { "LD_PRELOAD": "/tmp/evil.so" } }
            }
        ]
    }"#;
    assert!(matches!(
        import_vscode_tasks_jsonc(poisoned),
        Err(TaskError::ForbiddenEnvKey(_))
    ));

    let rustc_line = "src/lib.rs:42:9: error[E0308]: mismatched types";
    let matched = match_problem_line(ProblemMatcherKind::Rustc, rustc_line)
        .unwrap_or_else(|| panic!("rustc match"));
    assert_eq!(matched.path, "src/lib.rs");
    assert_eq!(matched.line, 42);
    assert_eq!(matched.column, 9);
    assert_eq!(matched.severity, ProblemSeverity::Error);
    assert_eq!(matched.code.as_deref(), Some("E0308"));

    let tsc_line = "src/app.ts(14,7): error TS2322: Type string is not assignable.";
    let tsc_match = match_problem_line(ProblemMatcherKind::TscEslint, tsc_line)
        .unwrap_or_else(|| panic!("tsc match"));
    assert_eq!(tsc_match.code.as_deref(), Some("TS2322"));

    let gcc_line = "main.c:8:3: warning: unused variable";
    let gcc_match = match_problem_line(ProblemMatcherKind::GccClang, gcc_line)
        .unwrap_or_else(|| panic!("gcc match"));
    assert_eq!(gcc_match.severity, ProblemSeverity::Warning);
}

#[test]
fn multi_root_workspace_profiles_and_trust_store() {
    let code_ws = r#"{
        /* Multi-root workspace */
        "folders": [
            { "name": "core", "path": "crates/srx-kernel" },
            { "path": "crates/srx-ui", },
        ]
    }"#;
    let ws = import_vscode_workspace_jsonc(code_ws).unwrap_or_else(|e| panic!("ws import: {e}"));
    assert_eq!(ws.roots.len(), 2);
    let roundtrip = MultiRootWorkspaceManifest::from_toml(
        &ws.to_toml().unwrap_or_else(|e| panic!("to_toml: {e}")),
    )
    .unwrap_or_else(|e| panic!("from_toml: {e}"));
    assert_eq!(roundtrip.roots[1].name, "srx-ui");

    let traversal = r#"{ "folders": [ { "path": "../escape" } ] }"#;
    assert!(import_vscode_workspace_jsonc(traversal).is_err());

    let mut profiles = ProfileRegistry::default();
    assert_eq!(profiles.active_id(), "default");
    assert!(matches!(
        profiles.delete("default"),
        Err(TaskError::BuiltinProfileProtected(_))
    ));
    profiles
        .clone_profile("review", "my-review", "My Review")
        .unwrap_or_else(|e| panic!("clone: {e}"));
    let switched = profiles
        .switch("my-review")
        .unwrap_or_else(|e| panic!("switch: {e}"));
    assert_eq!(switched.layout_name, "review");
    profiles
        .delete("my-review")
        .unwrap_or_else(|e| panic!("delete: {e}"));
    assert_eq!(profiles.active_id(), "default");

    let mut trust = WorkspaceTrustStore::new();
    assert_eq!(
        trust.decision_for("child", Some("parent")),
        WorkspaceTrustDecision::Restricted
    );
    assert!(matches!(
        trust.set_decision("parent", WorkspaceTrustDecision::Trusted, false, "auto"),
        Err(TaskError::TrustConfirmationRequired(_))
    ));
    trust
        .set_decision(
            "parent",
            WorkspaceTrustDecision::Trusted,
            true,
            "user click",
        )
        .unwrap_or_else(|e| panic!("trust parent: {e}"));
    // Child does NOT inherit Trusted automatically; parent only tightens.
    assert_eq!(
        trust.decision_for("child", Some("parent")),
        WorkspaceTrustDecision::Restricted
    );
    trust
        .set_decision("child", WorkspaceTrustDecision::Trusted, true, "user click")
        .unwrap_or_else(|e| panic!("trust child: {e}"));
    assert_eq!(
        trust.decision_for("child", Some("parent")),
        WorkspaceTrustDecision::Trusted
    );
    trust
        .set_decision("parent", WorkspaceTrustDecision::Untrusted, false, "revoke")
        .unwrap_or_else(|e| panic!("untrust parent: {e}"));
    assert_eq!(
        trust.decision_for("child", Some("parent")),
        WorkspaceTrustDecision::Untrusted
    );
    assert_eq!(trust.audit_log().len(), 3);
}
