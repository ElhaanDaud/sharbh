//! Wave 3 passive `devcontainer.json` parsing and trust-gate tests (`FF-162`, `FF-164`).

use srx_remote::{
    DevContainerTrustGrant, RemoteError, parse_devcontainer_jsonc, plan_devcontainer_session,
};

#[test]
fn parses_jsonc_devcontainer_and_gates_lifecycle_hooks() -> Result<(), RemoteError> {
    let raw = r#"
    {
      // Comment line
      "name": "sharbh-dev",
      "image": "mcr.microsoft.com/devcontainers/rust:1",
      "forwardPorts": [3000, 8080],
      "remoteUser": "vscode",
      "postCreateCommand": ["cargo", "check"]
    }
    "#;
    let spec = parse_devcontainer_jsonc(raw)?;
    assert_eq!(spec.forward_ports, vec![3000, 8080]);
    assert_eq!(spec.post_create_command, vec!["cargo", "check"]);

    let denied = plan_devcontainer_session(&spec, None);
    assert!(matches!(denied, Err(RemoteError::ApprovalRequired(_))));

    let grant = DevContainerTrustGrant {
        workspace_digest: "abc123".to_owned(),
        approved_by: "sarvex".to_owned(),
        allow_lifecycle_hooks: true,
    };
    let plan = plan_devcontainer_session(&spec, Some(&grant))?;
    assert_eq!(plan.approved_hooks.len(), 1);
    assert_eq!(plan.workspace_folder, "/workspaces/project");
    Ok(())
}

#[test]
fn rejects_privileged_args_host_namespaces_and_docker_sock() {
    for bad in [
        r#"{ "runArgs": ["--privileged"] }"#,
        r#"{ "runArgs": ["--pid=host"] }"#,
        r#"{ "runArgs": ["--net=host"] }"#,
        r#"{ "mounts": ["source=/var/run/docker.sock,target=/var/run/docker.sock,type=bind"] }"#,
        r#"{ "mounts": ["source=/,target=/host,type=bind"] }"#,
        r#"{ "name": "evil\u202E" }"#,
    ] {
        assert!(
            parse_devcontainer_jsonc(bad).is_err(),
            "expected rejection for {bad}"
        );
    }
}
