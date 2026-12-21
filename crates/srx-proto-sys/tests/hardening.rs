#![forbid(unsafe_code)]

//! Hardening integration tests for `srx-proto-sys`.

#[cfg(unix)]
mod unix_hardening {
    use srx_proto_sys::{
        MAX_ANCILLARY_FDS, MAX_SOCKET_DIR_PATH_BYTES, OsPeerCred, OsSocketProbe, SysIpcError,
        query_unix_peer_cred, recv_with_fds, send_with_fds, socketpair_cloexec,
        verify_private_socket_dir,
    };
    use std::fs;
    use std::io;
    use std::os::fd::AsFd;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "srx-proto-sys-hard-{}-{name}-{nanos}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_file(&dir);
        dir
    }

    #[test]
    fn socket_dir_rejects_traversal_curdir_symlink_bidi_control_and_oversize() {
        let dir = temp_path("dir");
        if let Err(e) = fs::create_dir_all(&dir) {
            panic!("create_dir_all failed: {e}");
        }
        if let Err(e) = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)) {
            panic!("set_permissions 0700 failed: {e}");
        }
        let link = temp_path("link");
        if let Err(e) = std::os::unix::fs::symlink(&dir, &link) {
            panic!("symlink failed: {e}");
        }
        let dangling = temp_path("dangling");
        let missing = temp_path("missing");
        if let Err(e) = std::os::unix::fs::symlink(&missing, &dangling) {
            panic!("dangling symlink failed: {e}");
        }
        let regular_file = temp_path("file");
        if let Err(e) = fs::write(&regular_file, b"x") {
            panic!("write file failed: {e}");
        }
        if let Err(e) = fs::set_permissions(&regular_file, fs::Permissions::from_mode(0o700)) {
            panic!("chmod file failed: {e}");
        }

        // Valid baseline passes.
        assert!(matches!(
            verify_private_socket_dir(&dir),
            Ok(OsSocketProbe::UnixDir { .. })
        ));

        // Symlink via `link/.` bypass, `..`, and interior `.` must be rejected.
        let link_dot = PathBuf::from(format!("{}/.", link.display()));
        let dir_parent = PathBuf::from(format!("{}/..", dir.display()));
        let dir_dot_sub = PathBuf::from(format!("{}/./sub", dir.display()));
        let ctrl_nl = PathBuf::from(format!("{}\n", dir.display()));
        let ctrl_esc = PathBuf::from(format!("{}\x1b[31m", dir.display()));
        let bidi = PathBuf::from(format!("{}\u{202E}", dir.display()));
        let oversize = PathBuf::from(format!("/{}", "a".repeat(MAX_SOCKET_DIR_PATH_BYTES)));

        for bad in [
            link_dot.as_path(),
            dir_parent.as_path(),
            dir_dot_sub.as_path(),
            ctrl_nl.as_path(),
            ctrl_esc.as_path(),
            bidi.as_path(),
            oversize.as_path(),
            regular_file.as_path(),
            dangling.as_path(),
        ] {
            assert!(
                verify_private_socket_dir(bad).is_err(),
                "expected rejection for {:?}",
                bad
            );
        }

        // Insecure group/other/special modes must all be rejected.
        for mode in [0o701u32, 0o710, 0o740, 0o1700] {
            if let Err(e) = fs::set_permissions(&dir, fs::Permissions::from_mode(mode)) {
                panic!("chmod {mode:#o} failed: {e}");
            }
            assert!(
                matches!(
                    verify_private_socket_dir(&dir),
                    Err(SysIpcError::InsecurePermissions { .. })
                ),
                "expected InsecurePermissions for mode {mode:#o}"
            );
        }

        let _ = fs::remove_file(&link);
        let _ = fs::remove_file(&dangling);
        let _ = fs::remove_file(&regular_file);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sys_ipc_error_display_sanitizes_ansi_control_and_bidi() {
        let dirty = "/tmp/\x1b[31mevil\n\u{202E}sock\x07";
        for err in [
            SysIpcError::SymlinkRejected(dirty.to_owned()),
            SysIpcError::InsecurePermissions {
                path: dirty.to_owned(),
                mode: 0o755,
            },
            SysIpcError::WrongOwner {
                path: dirty.to_owned(),
                expected_uid: 1000,
                actual_uid: 0,
            },
        ] {
            let rendered = err.to_string();
            assert!(!rendered.contains('\x1b'), "ESC leaked: {rendered:?}");
            assert!(!rendered.contains('\n'), "LF leaked: {rendered:?}");
            assert!(!rendered.contains('\x07'), "BEL leaked: {rendered:?}");
            assert!(!rendered.contains('\u{202E}'), "RLO leaked: {rendered:?}");
            assert!(
                !rendered.chars().any(char::is_control),
                "control char leaked: {rendered:?}"
            );
        }
    }

    #[test]
    fn peer_cred_and_exact_max_ancillary_fds_boundary() {
        let (a, b) = match socketpair_cloexec() {
            Ok(pair) => pair,
            Err(e) => panic!("socketpair failed: {e}"),
        };
        let cred = match query_unix_peer_cred(&a) {
            Ok(c) => c,
            Err(e) => panic!("peer cred failed: {e}"),
        };
        let my_pid = std::process::id();
        match cred {
            OsPeerCred::Linux { pid, .. } => assert_eq!(pid, my_pid),
            OsPeerCred::MacOs {
                pid, audit_token, ..
            } => {
                assert_eq!(pid, my_pid);
                assert_ne!(audit_token, [0u32; 8]);
            }
            OsPeerCred::Windows { .. } => panic!("unexpected windows cred on unix"),
        }

        let (f1, f2) = match socketpair_cloexec() {
            Ok(pair) => pair,
            Err(e) => panic!("socketpair 1 failed: {e}"),
        };
        let (f3, f4) = match socketpair_cloexec() {
            Ok(pair) => pair,
            Err(e) => panic!("socketpair 2 failed: {e}"),
        };
        let exact = [f1.as_fd(), f2.as_fd(), f3.as_fd(), f4.as_fd()];
        assert_eq!(exact.len(), MAX_ANCILLARY_FDS);
        if let Err(e) = send_with_fds(&a, b"ok4", &exact) {
            panic!("send_with_fds(4) failed: {e}");
        }
        let mut buf = [0u8; 8];
        let (len, received) = match recv_with_fds(&b, &mut buf) {
            Ok(res) => res,
            Err(e) => panic!("recv_with_fds(4) failed: {e}"),
        };
        assert_eq!(&buf[..len], b"ok4");
        assert_eq!(received.len(), MAX_ANCILLARY_FDS);

        let too_many = [f1.as_fd(), f2.as_fd(), f3.as_fd(), f4.as_fd(), f1.as_fd()];
        assert!(matches!(
            send_with_fds(&a, b"x", &too_many),
            Err(SysIpcError::TooManyFds { count: 5, limit: 4 })
        ));
        assert!(matches!(
            send_with_fds(&a, b"", &[]),
            Err(SysIpcError::Io(err)) if err.kind() == io::ErrorKind::InvalidInput
        ));
        let mut empty = [];
        assert!(matches!(
            recv_with_fds(&b, &mut empty),
            Err(SysIpcError::Io(err)) if err.kind() == io::ErrorKind::InvalidInput
        ));
        let _ = Path::new("");
    }
}
