//! Safe pure-Rust host hardware, power, thermal, and remote-session probes (`#![forbid(unsafe_code)]`).
//!
//! Keeps `srx-sys` free of `wgpu` and unsafe FFI (`K-INV-15`). Unprobed OS APIs report
//! [`RawProbeStatus::Unsupported`] so callers fail closed.

/// Per-signal probe availability status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawProbeStatus {
    Live,
    Degraded,
    Unsupported,
}

/// Host power delivery state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawPowerState {
    Ac,
    Battery,
    LowPower,
    Unknown,
}

/// Host thermal throttle state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawThermalState {
    Nominal,
    Fair,
    Serious,
    Critical,
    Unknown,
}

/// Host session locality classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawRemoteState {
    Local,
    Ssh,
    Rdp,
    VirtualDisplay,
    Unknown,
}

/// Pure-Rust snapshot of host hardware, power, thermal, and environment probes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RawHostProbes {
    pub total_ram_bytes: Option<u64>,
    pub available_ram_bytes: Option<u64>,
    pub psi_some_avg10_bps: u16,
    pub cpu_cores: u32,
    pub memory_status: RawProbeStatus,
    pub power_state: RawPowerState,
    pub power_status: RawProbeStatus,
    pub thermal_state: RawThermalState,
    pub thermal_status: RawProbeStatus,
    pub remote_state: RawRemoteState,
    pub remote_status: RawProbeStatus,
    pub term_dumb: bool,
    pub no_color: bool,
    pub has_display: bool,
}

/// Returns `true` when `name` matches a known software rasterizer adapter.
pub fn is_software_rasterizer_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [
        "llvmpipe",
        "lavapipe",
        "lvp",
        "softpipe",
        "swiftshader",
        "microsoft basic render driver",
        "warp",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Returns `true` when `name` matches a known virtual streaming display driver.
pub fn is_virtual_display_driver_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [
        "parsec virtual display",
        "iddsampledriver",
        "virtual display",
        "moonlight",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Classifies session locality from standard remote environment variables.
pub fn classify_remote_env(
    ssh_connection: Option<&str>,
    ssh_tty: Option<&str>,
    session_name: Option<&str>,
    display: Option<&str>,
    wayland_display: Option<&str>,
) -> RawRemoteState {
    if ssh_connection.is_some_and(|v| !v.is_empty()) || ssh_tty.is_some_and(|v| !v.is_empty()) {
        return RawRemoteState::Ssh;
    }
    if session_name.is_some_and(|v| v.to_ascii_uppercase().starts_with("RDP-")) {
        return RawRemoteState::Rdp;
    }
    let has_wayland = wayland_display.is_some_and(|v| !v.is_empty());
    if !has_wayland
        && let Some(disp) = display
        && !disp.is_empty()
        && !disp.starts_with(':')
        && !disp.starts_with('/')
    {
        return RawRemoteState::Ssh;
    }
    RawRemoteState::Local
}

/// Samples available safe OS probes without `unsafe` or GPU crate dependencies.
pub fn detect_host_probes() -> RawHostProbes {
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1);
    let term_dumb = std::env::var("TERM").ok().as_deref() == Some("dumb");
    let no_color = std::env::var("NO_COLOR").is_ok_and(|v| !v.is_empty());
    let ssh_conn = std::env::var("SSH_CONNECTION").ok();
    let ssh_tty = std::env::var("SSH_TTY").ok();
    let session_name = std::env::var("SESSIONNAME").ok();
    let display = std::env::var("DISPLAY").ok();
    let wayland_display = std::env::var("WAYLAND_DISPLAY").ok();
    let remote_state = classify_remote_env(
        ssh_conn.as_deref(),
        ssh_tty.as_deref(),
        session_name.as_deref(),
        display.as_deref(),
        wayland_display.as_deref(),
    );

    #[cfg(target_os = "linux")]
    let (
        total_ram_bytes,
        available_ram_bytes,
        psi_some_avg10_bps,
        memory_status,
        power_state,
        power_status,
        thermal_state,
        thermal_status,
        has_display,
    ) = {
        use crate::memory::MemoryPressureProbe;
        let (total, avail, psi, mem_status) = match crate::memory::SystemMemoryProbe.sample() {
            Ok(s) => (
                Some(s.total_bytes),
                Some(s.available_bytes),
                s.psi_some_avg10_bps,
                RawProbeStatus::Live,
            ),
            Err(_) => (None, None, 0, RawProbeStatus::Unsupported),
        };
        let (pwr, pwr_status) = probe_linux_power();
        let (therm, therm_status) = probe_linux_thermal();
        let has_disp = display.as_deref().is_some_and(|v| !v.is_empty())
            || wayland_display.as_deref().is_some_and(|v| !v.is_empty());
        (
            total,
            avail,
            psi,
            mem_status,
            pwr,
            pwr_status,
            therm,
            therm_status,
            has_disp,
        )
    };

    #[cfg(target_os = "macos")]
    let (
        total_ram_bytes,
        available_ram_bytes,
        psi_some_avg10_bps,
        memory_status,
        power_state,
        power_status,
        thermal_state,
        thermal_status,
        has_display,
    ) = {
        let total = std::process::Command::new("/usr/sbin/sysctl")
            .args(["-n", "hw.memsize"])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .and_then(|out| {
                String::from_utf8_lossy(&out.stdout)
                    .trim()
                    .parse::<u64>()
                    .ok()
            });
        let mem_status = if total.is_some() {
            RawProbeStatus::Degraded
        } else {
            RawProbeStatus::Unsupported
        };
        (
            total,
            None,
            0,
            mem_status,
            RawPowerState::Unknown,
            RawProbeStatus::Unsupported,
            RawThermalState::Unknown,
            RawProbeStatus::Unsupported,
            !matches!(remote_state, RawRemoteState::Ssh),
        )
    };

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let (
        total_ram_bytes,
        available_ram_bytes,
        psi_some_avg10_bps,
        memory_status,
        power_state,
        power_status,
        thermal_state,
        thermal_status,
        has_display,
    ) = (
        None,
        None,
        0,
        RawProbeStatus::Unsupported,
        RawPowerState::Unknown,
        RawProbeStatus::Unsupported,
        RawThermalState::Unknown,
        RawProbeStatus::Unsupported,
        !matches!(remote_state, RawRemoteState::Ssh),
    );

    RawHostProbes {
        total_ram_bytes,
        available_ram_bytes,
        psi_some_avg10_bps,
        cpu_cores,
        memory_status,
        power_state,
        power_status,
        thermal_state,
        thermal_status,
        remote_state,
        remote_status: RawProbeStatus::Live,
        term_dumb,
        no_color,
        has_display,
    }
}

#[cfg(target_os = "linux")]
fn probe_linux_power() -> (RawPowerState, RawProbeStatus) {
    let Ok(entries) = std::fs::read_dir("/sys/class/power_supply") else {
        return (RawPowerState::Unknown, RawProbeStatus::Unsupported);
    };
    let mut saw_online = false;
    let mut any_ac = false;
    for entry in entries.flatten() {
        let online_path = entry.path().join("online");
        if let Ok(raw) = std::fs::read_to_string(online_path) {
            saw_online = true;
            if raw.trim() == "1" {
                any_ac = true;
            }
        }
    }
    if !saw_online {
        (RawPowerState::Unknown, RawProbeStatus::Unsupported)
    } else if any_ac {
        (RawPowerState::Ac, RawProbeStatus::Live)
    } else {
        (RawPowerState::Battery, RawProbeStatus::Live)
    }
}

#[cfg(target_os = "linux")]
fn probe_linux_thermal() -> (RawThermalState, RawProbeStatus) {
    let Ok(entries) = std::fs::read_dir("/sys/class/thermal") else {
        return (RawThermalState::Unknown, RawProbeStatus::Unsupported);
    };
    let mut max_mc: Option<i64> = None;
    for entry in entries.flatten() {
        let name = entry.file_name();
        if !name.to_string_lossy().starts_with("thermal_zone") {
            continue;
        }
        let temp_path = entry.path().join("temp");
        if let Ok(raw) = std::fs::read_to_string(temp_path)
            && let Ok(mc) = raw.trim().parse::<i64>()
        {
            max_mc = Some(max_mc.map_or(mc, |prev| prev.max(mc)));
        }
    }
    let Some(mc) = max_mc else {
        return (RawThermalState::Unknown, RawProbeStatus::Unsupported);
    };
    let state = if mc < 70_000 {
        RawThermalState::Nominal
    } else if mc < 85_000 {
        RawThermalState::Fair
    } else if mc < 95_000 {
        RawThermalState::Serious
    } else {
        RawThermalState::Critical
    };
    (state, RawProbeStatus::Live)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denylists_match_software_rasterizers_and_vdd() {
        assert!(is_software_rasterizer_name(
            "llvmpipe (LLVM 18.1, 256 bits)"
        ));
        assert!(is_software_rasterizer_name("Microsoft Basic Render Driver"));
        assert!(is_software_rasterizer_name("SwiftShader Device"));
        assert!(!is_software_rasterizer_name("Apple M1 Max"));
        assert!(!is_software_rasterizer_name("NVIDIA GeForce RTX 4090"));

        assert!(is_virtual_display_driver_name(
            "Parsec Virtual Display Adapter"
        ));
        assert!(is_virtual_display_driver_name("IddSampleDriver"));
        assert!(!is_virtual_display_driver_name("Studio Display"));
    }

    #[test]
    fn classify_remote_env_detects_ssh_rdp_x11_and_local() {
        assert_eq!(
            classify_remote_env(
                Some("10.0.0.1 1234 10.0.0.2 22"),
                None,
                None,
                Some(":0"),
                None
            ),
            RawRemoteState::Ssh
        );
        assert_eq!(
            classify_remote_env(None, Some("/dev/pts/0"), None, None, None),
            RawRemoteState::Ssh
        );
        assert_eq!(
            classify_remote_env(None, None, Some("RDP-Tcp#0"), None, None),
            RawRemoteState::Rdp
        );
        assert_eq!(
            classify_remote_env(None, None, None, Some("10.0.0.5:0.0"), None),
            RawRemoteState::Ssh
        );
        assert_eq!(
            classify_remote_env(None, None, None, Some(":0"), None),
            RawRemoteState::Local
        );
        assert_eq!(
            classify_remote_env(None, None, None, Some("10.0.0.5:0.0"), Some("wayland-0")),
            RawRemoteState::Local
        );
    }

    #[test]
    fn detect_host_probes_returns_non_zero_cores_and_live_remote() {
        let probes = detect_host_probes();
        assert!(probes.cpu_cores >= 1);
        assert_eq!(probes.remote_status, RawProbeStatus::Live);
    }
}
