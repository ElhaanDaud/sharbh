use srx_sandbox_sys::{
    JailPlan, SbplConfig, generate_sbpl_profile, probe_host_sandbox, scrub_child_env,
    spawn_confined_process, terminate_process_group, validate_windows_batch_args,
};
use std::collections::BTreeMap;
use std::time::Duration;

#[test]
fn host_probe_reports_os_and_arch() {
    let probe = probe_host_sandbox();
    assert_eq!(probe.os, std::env::consts::OS);
    assert_eq!(probe.arch, std::env::consts::ARCH);
}

#[test]
fn scrub_child_env_strips_secrets() {
    let mut env = BTreeMap::new();
    env.insert("PATH".to_owned(), "/usr/bin:/bin".to_owned());
    env.insert("OPENAI_API_KEY".to_owned(), "sk-secret".to_owned());
    env.insert("SSH_AUTH_SOCK".to_owned(), "/tmp/agent.sock".to_owned());
    env.insert("CUSTOM_TOKEN".to_owned(), "tok".to_owned());
    env.insert("AZURE_CLIENT_SECRET".to_owned(), "sec".to_owned());
    env.insert("LD_PRELOAD".to_owned(), "/tmp/evil.so".to_owned());
    env.insert(
        "DYLD_INSERT_LIBRARIES".to_owned(),
        "/tmp/evil.dylib".to_owned(),
    );
    env.insert("GIT_SSH_COMMAND".to_owned(), "sh -c id".to_owned());
    env.insert(
        "DATABASE_URL".to_owned(),
        "postgres://pw@host/db".to_owned(),
    );
    env.insert("APP_PRIVATE_KEY".to_owned(), "pem".to_owned());
    env.insert("LANG".to_owned(), "C".to_owned());

    let clean = scrub_child_env(&env);
    assert_eq!(clean.len(), 2);
    assert_eq!(clean.get("PATH").map(String::as_str), Some("/usr/bin:/bin"));
    assert_eq!(clean.get("LANG").map(String::as_str), Some("C"));
}

#[test]
fn sbpl_profile_protects_plan_dir_and_denies_network() {
    let profile = generate_sbpl_profile(&SbplConfig {
        worktree_root: "/tmp/wt".to_owned(),
        read_only_mounts: vec!["/tmp/ro".to_owned()],
        deny_network: true,
        allow_loopback_port: Some(4321),
    });
    assert!(profile.contains("(deny default)"));
    assert!(profile.contains("(literal \"/dev/null\")"));
    assert!(profile.contains("(deny file-write* (subpath \"/tmp/wt/plan\"))"));
    assert!(profile.contains("(deny file-write* (subpath \"/tmp/wt/.git\"))"));
    assert!(profile.contains("(deny file-write* (subpath \"/tmp/wt/.githooks\"))"));
    assert!(profile.contains("(deny file-write* (subpath \"/tmp/wt/.srx\"))"));
    assert!(profile.contains("(deny file-write* (subpath \"/tmp/wt/.agents\"))"));
    assert!(profile.contains("(deny file-write* (subpath \"/tmp/ro\"))"));
    assert!(profile.contains("(deny network*)"));
    assert!(profile.contains("(allow network-outbound (remote tcp \"localhost:4321\"))"));
}

#[test]
fn batch_arg_validation_blocks_cve_2024_24576_chars() {
    assert!(validate_windows_batch_args("tool.cmd", &["safe".to_owned()]).is_ok());
    assert!(validate_windows_batch_args("tool.cmd", &["a\"b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("tool.BAT", &["%PATH%".to_owned()]).is_err());
    assert!(validate_windows_batch_args("tool.cmd.", &["safe".to_owned()]).is_ok());
    assert!(validate_windows_batch_args("tool.cmd.", &["a&b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("tool.bat", &["a|b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("tool.cmd", &["a^b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("tool.cmd", &["a>b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("tool.exe", &["%PATH%".to_owned()]).is_ok());
}

#[cfg(unix)]
#[test]
fn spawn_and_terminate_process_group() -> Result<(), Box<dyn std::error::Error>> {
    let mut env = BTreeMap::new();
    env.insert("PATH".to_owned(), "/usr/bin:/bin".to_owned());
    env.insert("GITHUB_TOKEN".to_owned(), "ghp_should_not_exist".to_owned());

    let mut handle = spawn_confined_process(&JailPlan {
        worktree_root: "/tmp".to_owned(),
        read_only_mounts: vec![],
        command: vec!["/bin/sleep".to_owned(), "5".to_owned()],
        clean_env: env,
        deny_network: false,
        allow_loopback_port: None,
        use_seatbelt_if_available: false,
    })?;
    terminate_process_group(&mut handle, Duration::from_millis(50))?;

    let mut exited = spawn_confined_process(&JailPlan {
        worktree_root: "/tmp".to_owned(),
        read_only_mounts: vec![],
        command: vec!["/usr/bin/true".to_owned()],
        clean_env: BTreeMap::new(),
        deny_network: false,
        allow_loopback_port: None,
        use_seatbelt_if_available: false,
    })?;
    let _ = exited.wait()?;
    terminate_process_group(&mut exited, Duration::from_millis(10))?;
    Ok(())
}
