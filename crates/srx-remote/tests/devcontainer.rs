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
        r#"{ "runArgs": ["--pid", "host"] }"#,
        r#"{ "runArgs": ["--ipc", "host"] }"#,
        r#"{ "runArgs": ["--cap-add", "SYS_ADMIN"] }"#,
        r#"{ "runArgs": ["-v", "/var/run/docker.sock:/var/run/docker.sock"] }"#,
        r#"{ "runArgs": ["--security-opt", "seccomp=unconfined"] }"#,
        r#"{ "runArgs": ["--device", "/dev/sda"] }"#,
        r#"{ "mounts": ["source=/var/run/docker.sock,target=/var/run/docker.sock,type=bind"] }"#,
        r#"{ "mounts": ["source=/,target=/host,type=bind"] }"#,
        r#"{ "mounts": ["src=/,target=/host,type=bind"] }"#,
        r#"{ "mounts": ["/run/docker.sock:/docker.sock"] }"#,
        r#"{ "mounts": ["/etc:/host-etc"] }"#,
        r#"{ "mounts": ["source=/tmp/../etc,target=/x,type=bind"] }"#,
        r#"{ "forwardPorts": "not-an-array" }"#,
        r#"{ "name": "evil\u202E" }"#,
        r#"{ "name": "evil\u200B" }"#,
        "{ \"name\": \"evil\u{E0001}\" }",
    ] {
        assert!(
            parse_devcontainer_jsonc(bad).is_err(),
            "expected rejection for {bad}"
        );
    }

    let deep = format!("{}{}", "[".repeat(33), "]".repeat(33));
    assert!(parse_devcontainer_jsonc(&deep).is_err());
    assert!(parse_devcontainer_jsonc("{\"name\":\"a\0b\"}").is_err());
}

#[test]
fn planner_rejects_unvalidated_programmatic_spec_and_bad_grants() {
    use srx_remote::DevContainerSpec;

    for bad_spec in [
        DevContainerSpec {
            run_args: vec!["--privileged".to_owned()],
            ..DevContainerSpec::default()
        },
        DevContainerSpec {
            mounts: vec!["/etc:/host-etc".to_owned()],
            ..DevContainerSpec::default()
        },
        DevContainerSpec {
            dockerfile: Some("../Dockerfile".to_owned()),
            ..DevContainerSpec::default()
        },
        DevContainerSpec {
            image: Some("--pull=always".to_owned()),
            ..DevContainerSpec::default()
        },
    ] {
        assert!(plan_devcontainer_session(&bad_spec, None).is_err());
    }

    let hook_spec = DevContainerSpec {
        post_create_command: vec!["cargo".to_owned(), "test".to_owned()],
        ..DevContainerSpec::default()
    };
    let bad_grant = DevContainerTrustGrant {
        workspace_digest: "abc\u{200B}123".to_owned(),
        approved_by: "sarvex".to_owned(),
        allow_lifecycle_hooks: true,
    };
    assert!(plan_devcontainer_session(&hook_spec, Some(&bad_grant)).is_err());
}
