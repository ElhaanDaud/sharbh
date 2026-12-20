//! Default clock, env, CoW/copy tree cloner, and loopback port scanner adapters.

use crate::{ConfinedDir, CowClone, OsClock, OsEnv, PortScanner, SysError};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Wall-clock nanosecond provider backed by `std::time::SystemTime`.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl OsClock for SystemClock {
    fn now_ns(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
            .unwrap_or(0)
    }
}

/// Process environment reader backed by `std::env::var`.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemEnv;

impl OsEnv for SystemEnv {
    fn get(&self, key: &str) -> Option<String> {
        std::env::var(key).ok()
    }
}

/// Symlink-rejecting recursive tree cloner (safe fallback copy without hardlinks).
#[derive(Debug, Default, Clone, Copy)]
pub struct NativeCowClone;

impl CowClone for NativeCowClone {
    fn clone_tree(&self, src: &str, dst: &str) -> Result<(), SysError> {
        let src_dir = ConfinedDir::open(Path::new(src))?;
        let dst_path = Path::new(dst);
        fs::create_dir_all(dst_path)
            .map_err(|e| SysError::Io(format!("create dst `{dst}` failed: {e}")))?;
        copy_recursive(src_dir.as_path(), dst_path)
    }
}

fn copy_recursive(src: &Path, dst: &Path) -> Result<(), SysError> {
    for entry in fs::read_dir(src).map_err(|e| SysError::Io(format!("read_dir failed: {e}")))? {
        let entry = entry.map_err(|e| SysError::Io(format!("dir entry failed: {e}")))?;
        let src_path = entry.path();
        let meta = fs::symlink_metadata(&src_path)
            .map_err(|e| SysError::Io(format!("stat {}: {e}", src_path.display())))?;
        if meta.file_type().is_symlink() {
            return Err(SysError::PathTraversal(format!(
                "symlink rejected during clone: {}",
                src_path.display()
            )));
        }
        let dst_path = dst.join(entry.file_name());
        if meta.file_type().is_dir() {
            fs::create_dir_all(&dst_path)
                .map_err(|e| SysError::Io(format!("mkdir {}: {e}", dst_path.display())))?;
            copy_recursive(&src_path, &dst_path)?;
        } else if meta.file_type().is_file() {
            fs::copy(&src_path, &dst_path)
                .map_err(|e| SysError::Io(format!("copy {}: {e}", src_path.display())))?;
        }
    }
    Ok(())
}

/// Loopback TCP port scanner.
#[derive(Debug, Default, Clone, Copy)]
pub struct LoopbackPortScanner;

impl PortScanner for LoopbackPortScanner {
    fn list_loopback_ports(&self) -> Result<Vec<u16>, SysError> {
        #[cfg(target_os = "linux")]
        {
            let text = fs::read_to_string("/proc/net/tcp")
                .map_err(|e| SysError::Io(format!("read /proc/net/tcp: {e}")))?;
            let mut ports = Vec::new();
            for line in text.lines().skip(1) {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 4
                    && cols[3] == "0A"
                    && let Some((addr, hex_port)) = cols[1].split_once(':')
                    && addr == "0100007F"
                    && let Ok(port) = u16::from_str_radix(hex_port, 16)
                {
                    ports.push(port);
                }
            }
            ports.sort_unstable();
            ports.dedup();
            Ok(ports)
        }
        #[cfg(not(target_os = "linux"))]
        {
            Ok(Vec::new())
        }
    }
}
