//! Non-destructive 3-OS host sandbox capability probes.

use serde::{Deserialize, Serialize};

/// Detected host OS confinement capabilities for `srx doctor`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostSandboxProbe {
    pub os: String,
    pub arch: String,
    pub kernel_version: Option<String>,
    pub has_kvm: bool,
    pub landlock_abi: Option<u32>,
    pub has_bwrap: bool,
    pub ptrace_scope: Option<u32>,
    pub has_cgroup_v2: bool,
    pub has_seatbelt: bool,
    pub macos_major: Option<u32>,
    pub has_apple_container: bool,
    pub windows_job_objects: bool,
    pub windows_restricted_tokens: bool,
    pub can_enforce_airgap_alone: bool,
    pub same_uid_ptrace_isolated: bool,
    pub notes: Vec<String>,
}

/// Executes non-destructive capability probes on the current host.
pub fn probe_host_sandbox() -> HostSandboxProbe {
    #[cfg(target_os = "linux")]
    {
        probe_linux()
    }
    #[cfg(target_os = "macos")]
    {
        probe_macos()
    }
    #[cfg(target_os = "windows")]
    {
        probe_windows()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        HostSandboxProbe {
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
            kernel_version: None,
            has_kvm: false,
            landlock_abi: None,
            has_bwrap: false,
            ptrace_scope: None,
            has_cgroup_v2: false,
            has_seatbelt: false,
            macos_major: None,
            has_apple_container: false,
            windows_job_objects: false,
            windows_restricted_tokens: false,
            can_enforce_airgap_alone: false,
            same_uid_ptrace_isolated: false,
            notes: vec!["Unsupported OS target; confinement stays worktree-only.".to_owned()],
        }
    }
}

#[cfg(unix)]
fn fixed_system_executable(candidates: &[&str]) -> bool {
    candidates.iter().any(|path| {
        let p = std::path::Path::new(path);
        match std::fs::symlink_metadata(p) {
            Ok(meta) => meta.file_type().is_file(),
            Err(_) => false,
        }
    })
}

/// Host RF radio status reported for `srx doctor --airgap` (`ADR-0017`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HostRadioProbe {
    Clear,
    Active,
    Partial,
}

/// Checks local RF radio state without linking `CoreBluetooth` or wireless SDKs.
pub fn probe_host_radio_advisory() -> HostRadioProbe {
    #[cfg(target_os = "linux")]
    {
        let Ok(entries) = std::fs::read_dir("/sys/class/rfkill") else {
            return HostRadioProbe::Partial;
        };
        let mut saw_any = false;
        for entry in entries.flatten() {
            let state_path = entry.path().join("state");
            if let Ok(raw) = std::fs::read_to_string(state_path) {
                saw_any = true;
                if raw.trim() == "1" {
                    return HostRadioProbe::Active;
                }
            }
        }
        if saw_any {
            HostRadioProbe::Clear
        } else {
            HostRadioProbe::Partial
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        HostRadioProbe::Partial
    }
}

/// Checks Linux network interface operational states (treating `"up"` and `"unknown"` as active).
#[cfg(target_os = "linux")]
pub fn has_active_non_loopback_iface() -> bool {
    let Ok(entries) = std::fs::read_dir("/sys/class/net") else {
        return false;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name == "lo" {
            continue;
        }
        if let Ok(state) = std::fs::read_to_string(entry.path().join("operstate")) {
            let trimmed = state.trim();
            if trimmed == "up" || trimmed == "unknown" {
                return true;
            }
        }
    }
    false
}

/// Checks Linux IPv4 routing table for non-loopback default routes (`0.0.0.0/0`).
#[cfg(target_os = "linux")]
pub fn has_default_ipv4_route() -> bool {
    let Ok(contents) = std::fs::read_to_string("/proc/net/route") else {
        return false;
    };
    contents.lines().skip(1).any(|line| {
        let cols: Vec<&str> = line.split_whitespace().collect();
        cols.len() >= 8 && cols[0] != "lo" && cols[1] == "00000000" && cols[7] == "00000000"
    })
}

/// Checks Linux IPv6 routing table for non-loopback default routes (`::/0`).
#[cfg(target_os = "linux")]
pub fn has_default_ipv6_route() -> bool {
    let Ok(contents) = std::fs::read_to_string("/proc/net/ipv6_route") else {
        return false;
    };
    contents.lines().any(|line| {
        let mut cols = line.split_whitespace();
        let Some(dst) = cols.next() else {
            return false;
        };
        let Some(dst_prefix) = cols.next() else {
            return false;
        };
        let iface = cols.nth(7).unwrap_or("");
        dst == "00000000000000000000000000000000" && dst_prefix == "00" && iface != "lo"
    })
}

/// Checks whether the host has an active non-loopback interface or default IPv4/IPv6 route.
pub fn has_active_network_route_or_iface() -> bool {
    #[cfg(target_os = "linux")]
    {
        has_active_non_loopback_iface() || has_default_ipv4_route() || has_default_ipv6_route()
    }
    #[cfg(target_os = "macos")]
    {
        macos_route_has_non_loopback_default(&["-n", "get", "default"])
            || macos_route_has_non_loopback_default(&["-n", "get", "-inet6", "default"])
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        false
    }
}

#[cfg(target_os = "macos")]
fn macos_route_has_non_loopback_default(args: &[&str]) -> bool {
    let Ok(output) = std::process::Command::new("/sbin/route")
        .args(args)
        .output()
    else {
        return false;
    };
    if !output.status.success() {
        return false;
    }
    let Ok(text) = std::str::from_utf8(&output.stdout) else {
        return false;
    };
    text.lines().any(|line| {
        let trimmed = line.trim();
        trimmed
            .strip_prefix("interface:")
            .map(str::trim)
            .is_some_and(|iface| !iface.is_empty() && iface != "lo0")
    })
}

#[cfg(target_os = "linux")]
fn probe_linux() -> HostSandboxProbe {
    let kernel_version = std::fs::read_to_string("/proc/version")
        .ok()
        .map(|s| s.trim().to_owned());
    let has_kvm = std::path::Path::new("/dev/kvm").exists()
        && std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/kvm")
            .is_ok();
    let landlock_abi = detect_landlock_abi();
    let has_bwrap = fixed_system_executable(&["/usr/bin/bwrap"]);
    let ptrace_scope = std::fs::read_to_string("/proc/sys/kernel/yama/ptrace_scope")
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok());
    let has_cgroup_v2 = std::path::Path::new("/sys/fs/cgroup/cgroup.controllers").exists();
    let can_enforce_airgap_alone = has_kvm || landlock_abi.is_some_and(|v| v >= 4);
    let same_uid_ptrace_isolated = ptrace_scope.is_some_and(|s| s >= 1);

    let mut notes = Vec::new();
    if landlock_abi.is_some_and(|v| v < 4) {
        notes.push(
            "Landlock ABI is older than v4 (Linux 6.7); TCP egress rules need netns or SandboxTier 1."
                .to_owned(),
        );
    }
    if !same_uid_ptrace_isolated {
        notes.push("Yama ptrace_scope is 0 or absent; same-UID ptrace risk applies.".to_owned());
    }

    HostSandboxProbe {
        os: "linux".to_owned(),
        arch: std::env::consts::ARCH.to_owned(),
        kernel_version,
        has_kvm,
        landlock_abi,
        has_bwrap,
        ptrace_scope,
        has_cgroup_v2,
        has_seatbelt: false,
        macos_major: None,
        has_apple_container: false,
        windows_job_objects: false,
        windows_restricted_tokens: false,
        can_enforce_airgap_alone,
        same_uid_ptrace_isolated,
        notes,
    }
}

#[cfg(target_os = "linux")]
fn detect_landlock_abi() -> Option<u32> {
    const LANDLOCK_CREATE_RULESET_VERSION: u32 = 1;
    let rc = {
        #[allow(unsafe_code)]
        // SAFETY: Calling SYS_landlock_create_ruleset with NULL attr and size 0
        // queries the kernel ABI version without mutating process state.
        unsafe {
            libc::syscall(
                libc::SYS_landlock_create_ruleset,
                std::ptr::null::<libc::c_void>(),
                0usize,
                LANDLOCK_CREATE_RULESET_VERSION,
            )
        }
    };
    if rc > 0 { u32::try_from(rc).ok() } else { None }
}

#[cfg(target_os = "macos")]
fn probe_macos() -> HostSandboxProbe {
    let kernel_version = std::process::Command::new("/usr/bin/uname")
        .arg("-r")
        .output()
        .ok()
        .and_then(|o| {
            if o.status.success() {
                String::from_utf8(o.stdout)
                    .ok()
                    .map(|s| s.trim().to_owned())
            } else {
                None
            }
        });
    let macos_major = std::process::Command::new("/usr/bin/sw_vers")
        .arg("-productVersion")
        .output()
        .ok()
        .and_then(|o| {
            if o.status.success() {
                let text = String::from_utf8(o.stdout).ok()?;
                text.trim().split('.').next()?.parse::<u32>().ok()
            } else {
                None
            }
        });
    let has_seatbelt = std::path::Path::new("/usr/bin/sandbox-exec").is_file()
        && std::process::Command::new("/usr/bin/sandbox-exec")
            .args(["-p", "(version 1)(allow default)", "/usr/bin/true"])
            .status()
            .is_ok_and(|s| s.success());
    let has_apple_container = cfg!(target_arch = "aarch64")
        && macos_major.is_some_and(|v| v >= 26)
        && fixed_system_executable(&["/usr/local/bin/container", "/usr/bin/container"]);

    let mut notes = Vec::new();
    if has_seatbelt && !has_apple_container {
        notes.push(
            "macOS Seatbelt cannot enforce strict airgap alone due to Mach/XPC IPC.".to_owned(),
        );
    }
    if !has_seatbelt {
        notes.push("macOS /usr/bin/sandbox-exec is unavailable.".to_owned());
    }

    HostSandboxProbe {
        os: "macos".to_owned(),
        arch: std::env::consts::ARCH.to_owned(),
        kernel_version,
        has_kvm: false,
        landlock_abi: None,
        has_bwrap: false,
        ptrace_scope: None,
        has_cgroup_v2: false,
        has_seatbelt,
        macos_major,
        has_apple_container,
        windows_job_objects: false,
        windows_restricted_tokens: false,
        can_enforce_airgap_alone: has_apple_container,
        same_uid_ptrace_isolated: false,
        notes,
    }
}

#[cfg(target_os = "windows")]
fn probe_windows() -> HostSandboxProbe {
    let windows_job_objects = probe_windows_job_object();
    let notes = vec![
        "Windows Job Objects provide BestEffort confinement; strict airgap uses Tier1MicroVm."
            .to_owned(),
    ];
    HostSandboxProbe {
        os: "windows".to_owned(),
        arch: std::env::consts::ARCH.to_owned(),
        kernel_version: None,
        has_kvm: false,
        landlock_abi: None,
        has_bwrap: false,
        ptrace_scope: None,
        has_cgroup_v2: false,
        has_seatbelt: false,
        macos_major: None,
        has_apple_container: false,
        windows_job_objects,
        windows_restricted_tokens: windows_job_objects,
        can_enforce_airgap_alone: false,
        same_uid_ptrace_isolated: false,
        notes,
    }
}

#[cfg(target_os = "windows")]
fn probe_windows_job_object() -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::JobObjects::CreateJobObjectW;
    let handle = {
        #[allow(unsafe_code)]
        // SAFETY: Creating and closing an anonymous Job Object with null security
        // attributes performs no persistent host change.
        unsafe {
            CreateJobObjectW(std::ptr::null(), std::ptr::null())
        }
    };
    if handle.is_null() {
        return false;
    }
    {
        #[allow(unsafe_code)]
        // SAFETY: `handle` is non-null and owned by this function.
        unsafe {
            CloseHandle(handle);
        }
    }
    true
}
