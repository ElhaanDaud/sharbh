#[cfg(unix)]
use srx_pty_sys::format_socket_path;
use srx_pty_sys::validate_windows_batch_args;

#[test]
fn cve_2024_24576_blocks_unsafe_batch_args() {
    assert!(validate_windows_batch_args("run.cmd", &["ok".to_owned()]).is_ok());
    assert!(validate_windows_batch_args("run.cmd", &["a\"b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.BAT", &["%COMSPEC%".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.cmd", &["line1\nline2".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.cmd.", &["a&b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.cmd.", &["a|b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.cmd.", &["a^b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.cmd.", &["a>b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("cmd.exe", &["a&b".to_owned()]).is_err());
}

#[cfg(unix)]
#[test]
fn socket_path_fits_macos_sun_path() -> Result<(), Box<dyn std::error::Error>> {
    let p = format_socket_path("0123456789abcdef")?;
    assert!(p.as_os_str().len() < srx_pty_sys::MAX_MACOS_SUN_PATH_BYTES);
    assert!(format_socket_path("too-short").is_err());
    Ok(())
}

#[cfg(unix)]
#[test]
fn flock_claim_serializes_four_way_race() -> Result<(), Box<dyn std::error::Error>> {
    use srx_pty_sys::claim_socket_lock;
    use std::sync::{Arc, Barrier};

    let dir = std::env::temp_dir().join(format!("srx-pty-claim-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let sock = dir.join("grp.sock");
    let barrier = Arc::new(Barrier::new(4));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let b = barrier.clone();
        let s = sock.clone();
        handles.push(std::thread::spawn(move || {
            b.wait();
            let guard = claim_socket_lock(&s);
            std::thread::sleep(std::time::Duration::from_millis(20));
            guard.is_ok()
        }));
    }
    let mut winners = 0usize;
    for h in handles {
        if h.join().unwrap_or(false) {
            winners += 1;
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(winners, 1);
    Ok(())
}

#[cfg(unix)]
#[test]
fn pipe_log_nofollow_rejects_symlink() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("srx-pty-sym-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let target = dir.join("target.log");
    let link = dir.join("link.log");
    std::fs::write(&target, b"hello")?;
    std::os::unix::fs::symlink(&target, &link)?;

    assert!(srx_pty_sys::open_pipe_log_nofollow(&target).is_ok());
    assert!(srx_pty_sys::open_pipe_log_nofollow(&link).is_err());

    // FIFO rejected without blocking.
    let fifo = dir.join("pipe.log");
    let status = std::process::Command::new("mkfifo").arg(&fifo).status()?;
    if status.success() {
        assert!(srx_pty_sys::open_pipe_log_nofollow(&fifo).is_err());
    }

    // Symlinked parent directory rejected by claim_socket_lock.
    let real_parent = dir.join("real");
    let link_parent = dir.join("sym-parent");
    std::fs::create_dir_all(&real_parent)?;
    std::os::unix::fs::symlink(&real_parent, &link_parent)?;
    assert!(matches!(
        srx_pty_sys::claim_socket_lock(&link_parent.join("grp.sock")),
        Err(srx_pty_sys::PtySysError::SymlinkRejected(_))
    ));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(unix)]
#[test]
fn spawn_pty_and_instant_cancel() -> Result<(), Box<dyn std::error::Error>> {
    use srx_pty_sys::{
        SpawnPtyRequest, foreground_pgid, instant_cancel_200ms, is_echo_enabled, resize_pty,
        spawn_pty,
    };
    use std::collections::BTreeMap;

    let mut env = BTreeMap::new();
    env.insert("PATH".to_owned(), "/usr/bin:/bin".to_owned());
    let mut spawned = spawn_pty(&SpawnPtyRequest {
        program: "/bin/sleep".to_owned(),
        args: vec!["5".to_owned()],
        cwd: "/tmp".to_owned(),
        env,
        cols: 80,
        rows: 24,
        cell_width_px: 8,
        cell_height_px: 16,
    })?;
    resize_pty(&spawned.master, 100, 30, 8, 16)?;
    let _fg = foreground_pgid(&spawned.master)?;
    let _echo = is_echo_enabled(&spawned.master)?;

    let start = std::time::Instant::now();
    instant_cancel_200ms(spawned.pgid)?;
    let _ = spawned.wait()?;
    assert!(start.elapsed() < std::time::Duration::from_millis(500));
    Ok(())
}
