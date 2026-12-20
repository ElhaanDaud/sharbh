//! Confined child process launch, Linux jail hook, and tree termination.

use crate::SandboxSysError;
use crate::env::scrub_child_env;
use std::collections::BTreeMap;
use std::time::Duration;

/// Plan describing one OS-confined process execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JailPlan {
    pub worktree_root: String,
    pub read_only_mounts: Vec<String>,
    pub command: Vec<String>,
    pub clean_env: BTreeMap<String, String>,
    pub deny_network: bool,
    pub allow_loopback_port: Option<u16>,
    pub use_seatbelt_if_available: bool,
}

/// Handle to one launched confined child process tree.
#[derive(Debug)]
pub struct ChildProcessHandle {
    pub pid: u32,
    #[cfg(unix)]
    pub pgid: i32,
    child: std::process::Child,
}

impl ChildProcessHandle {
    /// Returns the child exit code if the process exited already.
    pub fn try_wait(&mut self) -> Result<Option<i32>, SandboxSysError> {
        self.child
            .try_wait()
            .map(|opt| opt.map(|s| s.code().unwrap_or(-1)))
            .map_err(|e| SandboxSysError::SpawnFailed(e.to_string()))
    }

    /// Waits until the child exits and returns the exit code.
    pub fn wait(&mut self) -> Result<i32, SandboxSysError> {
        self.child
            .wait()
            .map(|s| s.code().unwrap_or(-1))
            .map_err(|e| SandboxSysError::SpawnFailed(e.to_string()))
    }
}

/// Validates `.cmd`, `.bat`, and `cmd.exe` arguments against CVE-2024-24576 command injection.
pub fn validate_windows_batch_args(program: &str, args: &[String]) -> Result<(), SandboxSysError> {
    let trimmed = program.trim_end_matches([' ', '.']).to_ascii_lowercase();
    let basename = trimmed.rsplit(['\\', '/']).next().unwrap_or(&trimmed);
    let is_batch = trimmed.ends_with(".cmd")
        || trimmed.ends_with(".bat")
        || basename == "cmd"
        || basename == "cmd.exe";
    if !is_batch {
        return Ok(());
    }
    for arg in args {
        if arg.contains([
            '\r', '\n', '\0', '"', '%', '&', '|', '<', '>', '^', '!', '(', ')', ';',
        ]) {
            return Err(SandboxSysError::UnsafeBatchArgument(arg.clone()));
        }
    }
    Ok(())
}

/// Spawns a confined child process with cleared environment and isolated process group.
pub fn spawn_confined_process(plan: &JailPlan) -> Result<ChildProcessHandle, SandboxSysError> {
    let Some((program, args)) = plan.command.split_first() else {
        return Err(SandboxSysError::EmptyCommand);
    };
    validate_windows_batch_args(program, args)?;
    let scrubbed = scrub_child_env(&plan.clean_env);

    #[cfg(target_os = "macos")]
    let mut cmd = if plan.use_seatbelt_if_available
        && std::path::Path::new("/usr/bin/sandbox-exec").is_file()
    {
        let profile = crate::sbpl::generate_sbpl_profile(&crate::sbpl::SbplConfig {
            worktree_root: plan.worktree_root.clone(),
            read_only_mounts: plan.read_only_mounts.clone(),
            deny_network: plan.deny_network,
            allow_loopback_port: plan.allow_loopback_port,
        });
        let mut c = std::process::Command::new("/usr/bin/sandbox-exec");
        c.arg("-p").arg(profile).arg(program).args(args);
        c
    } else {
        let mut c = std::process::Command::new(program);
        c.args(args);
        c
    };

    #[cfg(not(target_os = "macos"))]
    let mut cmd = {
        let mut c = std::process::Command::new(program);
        c.args(args);
        c
    };

    cmd.current_dir(&plan.worktree_root);
    cmd.env_clear();
    cmd.envs(&scrubbed);

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: `setpgid(0, 0)` is async-signal-safe and allocates zero memory.
        #[allow(unsafe_code)]
        unsafe {
            cmd.pre_exec(|| {
                if libc::setpgid(0, 0) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }

    let child = cmd
        .spawn()
        .map_err(|e| SandboxSysError::SpawnFailed(e.to_string()))?;
    let pid = child.id();
    #[cfg(unix)]
    let pgid =
        i32::try_from(pid).map_err(|_| SandboxSysError::SpawnFailed("invalid pid".into()))?;
    Ok(ChildProcessHandle {
        pid,
        #[cfg(unix)]
        pgid,
        child,
    })
}

/// Terminates a spawned process group using graceful `SIGTERM` then `SIGKILL`.
pub fn terminate_process_group(
    handle: &mut ChildProcessHandle,
    grace: Duration,
) -> Result<(), SandboxSysError> {
    #[cfg(unix)]
    {
        if handle.try_wait()?.is_some() {
            return Ok(());
        }
        let _ = {
            #[allow(unsafe_code)]
            // SAFETY: Negative pgid targets the isolated child process group created in `pre_exec`.
            unsafe {
                libc::kill(-handle.pgid, libc::SIGTERM)
            }
        };
        let deadline = std::time::Instant::now() + grace;
        while std::time::Instant::now() < deadline {
            if handle.try_wait()?.is_some() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        if handle.try_wait()?.is_some() {
            return Ok(());
        }
        let _ = {
            #[allow(unsafe_code)]
            // SAFETY: Negative pgid targets the isolated child process group created in `pre_exec`.
            unsafe {
                libc::kill(-handle.pgid, libc::SIGKILL)
            }
        };
        let _ = handle.wait();
        Ok(())
    }
    #[cfg(windows)]
    {
        let _ = grace;
        handle
            .child
            .kill()
            .map_err(|e| SandboxSysError::SpawnFailed(e.to_string()))?;
        let _ = handle.wait();
        Ok(())
    }
}

/// Applies Linux Landlock and `seccompiler` BPF restrictions in the current process.
///
/// Intended exclusively for the single-threaded `srx-jail` helper right before `exec`.
#[cfg(all(target_os = "linux", feature = "jail"))]
pub fn apply_linux_jail_in_current_process(plan: &JailPlan) -> Result<(), SandboxSysError> {
    use landlock::{
        ABI, Access, AccessFs, AccessNet, CompatLevel, Compatible, NetPort, PathBeneath, PathFd,
        Ruleset, RulesetAttr, RulesetCreatedAttr,
    };
    use std::path::Path;

    let abi = ABI::V5;
    let mut builder = Ruleset::default()
        .set_compatibility(CompatLevel::BestEffort)
        .handle_access(AccessFs::from_all(abi))
        .map_err(|e| SandboxSysError::JailFailed(format!("landlock handle_access: {e}")))?;
    if plan.deny_network {
        builder = builder
            .handle_access(AccessNet::from_all(abi))
            .map_err(|e| SandboxSysError::JailFailed(format!("landlock handle_net: {e}")))?;
    }
    let mut ruleset = builder
        .create()
        .map_err(|e| SandboxSysError::JailFailed(format!("landlock create: {e}")))?;

    if plan.deny_network
        && let Some(port) = plan.allow_loopback_port
    {
        ruleset = ruleset
            .add_rule(NetPort::new(port, AccessNet::ConnectTcp))
            .map_err(|e| SandboxSysError::JailFailed(format!("landlock net port {port}: {e}")))?;
    }

    for ro in ["/usr", "/bin", "/lib", "/lib64", "/etc", "/dev/null"] {
        if Path::new(ro).exists() {
            let fd = PathFd::new(ro)
                .map_err(|e| SandboxSysError::JailFailed(format!("landlock fd {ro}: {e}")))?;
            ruleset = ruleset
                .add_rule(PathBeneath::new(fd, AccessFs::from_read(abi)))
                .map_err(|e| SandboxSysError::JailFailed(format!("landlock ro {ro}: {e}")))?;
        }
    }

    let wt_fd = PathFd::new(&plan.worktree_root)
        .map_err(|e| SandboxSysError::JailFailed(format!("landlock worktree fd: {e}")))?;
    ruleset = ruleset
        .add_rule(PathBeneath::new(wt_fd, AccessFs::from_all(abi)))
        .map_err(|e| SandboxSysError::JailFailed(format!("landlock worktree rule: {e}")))?;

    for ro in &plan.read_only_mounts {
        if Path::new(ro).exists() {
            let fd = PathFd::new(ro)
                .map_err(|e| SandboxSysError::JailFailed(format!("landlock mount fd: {e}")))?;
            ruleset = ruleset
                .add_rule(PathBeneath::new(fd, AccessFs::from_read(abi)))
                .map_err(|e| SandboxSysError::JailFailed(format!("landlock mount rule: {e}")))?;
        }
    }

    ruleset
        .restrict_self()
        .map_err(|e| SandboxSysError::JailFailed(format!("landlock restrict_self: {e}")))?;

    let nnp_rc = {
        #[allow(unsafe_code)]
        // SAFETY: PR_SET_NO_NEW_PRIVS takes constant integer arguments and cannot cause UB.
        unsafe {
            libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0)
        }
    };
    if nnp_rc != 0 {
        return Err(SandboxSysError::JailFailed(format!(
            "prctl PR_SET_NO_NEW_PRIVS failed: {}",
            std::io::Error::last_os_error()
        )));
    }

    apply_seccomp_filter()?;
    Ok(())
}

#[cfg(all(target_os = "linux", feature = "jail"))]
fn apply_seccomp_filter() -> Result<(), SandboxSysError> {
    use seccompiler::{
        BpfMap, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter,
        SeccompRule, TargetArch, apply_filter,
    };
    use std::collections::BTreeMap;

    let arch = if cfg!(target_arch = "x86_64") {
        TargetArch::x86_64
    } else if cfg!(target_arch = "aarch64") {
        TargetArch::aarch64
    } else {
        return Err(SandboxSysError::JailFailed(
            "unsupported Linux architecture for seccompiler".to_owned(),
        ));
    };

    let mut rules = BTreeMap::new();
    for nr in [
        libc::SYS_io_uring_setup,
        libc::SYS_io_uring_enter,
        libc::SYS_io_uring_register,
        libc::SYS_bpf,
        libc::SYS_userfaultfd,
        libc::SYS_ptrace,
        libc::SYS_keyctl,
    ] {
        rules.insert(nr, vec![]);
    }

    // Block TIOCSTI (0x5412) terminal input injection via ioctl.
    let tiocsti_cond = SeccompCondition::new(1, SeccompCmpArgLen::Dword, SeccompCmpOp::Eq, 0x5412)
        .map_err(|e| SandboxSysError::JailFailed(format!("seccomp tiocsti cond: {e}")))?;
    let tiocsti_rule = SeccompRule::new(vec![tiocsti_cond])
        .map_err(|e| SandboxSysError::JailFailed(format!("seccomp tiocsti rule: {e}")))?;
    rules.insert(libc::SYS_ioctl, vec![tiocsti_rule]);

    let filter = SeccompFilter::new(
        rules,
        SeccompAction::Allow,
        SeccompAction::Errno(libc::EPERM as u32),
        arch,
    )
    .map_err(|e| SandboxSysError::JailFailed(format!("seccomp filter build: {e}")))?;
    let bpf: BpfMap = BpfMap::from([(
        "srx_jail".to_owned(),
        filter
            .try_into()
            .map_err(|e| SandboxSysError::JailFailed(format!("seccomp compile: {e}")))?,
    )]);
    if let Some(program) = bpf.get("srx_jail") {
        apply_filter(program)
            .map_err(|e| SandboxSysError::JailFailed(format!("seccomp apply: {e}")))?;
    }
    Ok(())
}
