#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

#[cfg(unix)]
use srx_sys::{AdvisoryFileLock, FileLock};
use srx_sys::{CowClone, DeterministicTarArchive, NativeCowClone, SysError, TarArchive};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn unique_dir(label: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-sys-hard-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    if let Err(e) = fs::create_dir_all(&dir) {
        panic!("create temp dir failed: {e}");
    }
    dir
}

#[test]
fn deterministic_tar_supports_ustar_prefix_and_rejects_fifo_and_dir_dst() {
    let src = unique_dir("tar-src");
    let out = unique_dir("tar-out");
    let deep_dir = src
        .join("a".repeat(45))
        .join("b".repeat(45))
        .join("c".repeat(30));
    if let Err(e) = fs::create_dir_all(&deep_dir) {
        panic!("mkdir deep_dir failed: {e}");
    }
    let file_path = deep_dir.join("payload.txt");
    if let Err(e) = fs::write(&file_path, b"ustar-prefix-ok") {
        panic!("write deep file failed: {e}");
    }

    let archiver = DeterministicTarArchive;
    let tar1 = out.join("1.tar");
    let tar2 = out.join("2.tar");
    if let Err(e) = archiver.write_deterministic(&src.to_string_lossy(), &tar1.to_string_lossy()) {
        panic!("tar1 failed: {e}");
    }
    if let Err(e) = archiver.write_deterministic(&src.to_string_lossy(), &tar2.to_string_lossy()) {
        panic!("tar2 failed: {e}");
    }
    let b1 = match fs::read(&tar1) {
        Ok(b) => b,
        Err(e) => panic!("read tar1 failed: {e}"),
    };
    let b2 = match fs::read(&tar2) {
        Ok(b) => b,
        Err(e) => panic!("read tar2 failed: {e}"),
    };
    assert_eq!(b1, b2);

    // Check USTAR name (0..100) and prefix (345..500) contain split segments.
    let name_field = match std::str::from_utf8(&b1[..100]) {
        Ok(s) => s.trim_end_matches('\0'),
        Err(e) => panic!("name utf8: {e}"),
    };
    let prefix_field = match std::str::from_utf8(&b1[345..500]) {
        Ok(s) => s.trim_end_matches('\0'),
        Err(e) => panic!("prefix utf8: {e}"),
    };
    assert!(!prefix_field.is_empty());
    assert!(name_field.ends_with("payload.txt"));

    // Existing directory destination must fail closed.
    let dir_dst = out.join("existing-dir");
    if let Err(e) = fs::create_dir_all(&dir_dst) {
        panic!("mkdir dir_dst failed: {e}");
    }
    assert!(matches!(
        archiver.write_deterministic(&src.to_string_lossy(), &dir_dst.to_string_lossy()),
        Err(SysError::PathTraversal(_))
    ));

    // FIFO inside source must fail closed without hanging.
    #[cfg(unix)]
    {
        let fifo_src = unique_dir("tar-fifo");
        let fifo = fifo_src.join("pipe");
        let status = std::process::Command::new("mkfifo").arg(&fifo).status();
        if let Ok(st) = status
            && st.success()
        {
            let started = std::time::Instant::now();
            let res =
                archiver.write_deterministic(&fifo_src.to_string_lossy(), &tar1.to_string_lossy());
            assert!(started.elapsed() < std::time::Duration::from_secs(2));
            assert!(matches!(res, Err(SysError::PathTraversal(_))));
        }
        let _ = fs::remove_dir_all(&fifo_src);
    }

    let _ = fs::remove_dir_all(&src);
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn native_cow_clone_copies_safely_and_rejects_symlink_dst_and_fifo() {
    let src = unique_dir("clone-src");
    let dst = unique_dir("clone-dst");
    if let Err(e) = fs::create_dir_all(src.join("empty")) {
        panic!("mkdir empty failed: {e}");
    }
    if let Err(e) = fs::create_dir_all(src.join("sub")) {
        panic!("mkdir sub failed: {e}");
    }
    if let Err(e) = fs::write(src.join("sub/data.txt"), b"confined-copy") {
        panic!("write data.txt failed: {e}");
    }

    let cloner = NativeCowClone;
    if let Err(e) = cloner.clone_tree(&src.to_string_lossy(), &dst.to_string_lossy()) {
        panic!("clone_tree failed: {e}");
    }
    assert!(dst.join("empty").is_dir());
    let copied = match fs::read(dst.join("sub/data.txt")) {
        Ok(b) => b,
        Err(e) => panic!("read copied file failed: {e}"),
    };
    assert_eq!(copied, b"confined-copy");

    #[cfg(unix)]
    {
        let outside = unique_dir("clone-out");
        let secret = outside.join("secret.txt");
        if let Err(e) = fs::write(&secret, b"KEEP") {
            panic!("write secret failed: {e}");
        }

        // Symlinked destination root directory is rejected.
        let link_dst = unique_dir("clone-parent").join("link-dst");
        if let Err(e) = std::os::unix::fs::symlink(&outside, &link_dst) {
            panic!("symlink dst failed: {e}");
        }
        assert!(matches!(
            cloner.clone_tree(&src.to_string_lossy(), &link_dst.to_string_lossy()),
            Err(SysError::PathTraversal(_))
        ));
        assert!(!outside.join("sub/data.txt").exists());
        if let Some(p) = link_dst.parent() {
            let _ = fs::remove_dir_all(p);
        }

        // Pre-existing symlink leaf file inside dst is rejected without overwriting target.
        let dst2 = unique_dir("clone-dst2");
        if let Err(e) = fs::create_dir_all(dst2.join("sub")) {
            panic!("mkdir dst2/sub failed: {e}");
        }
        if let Err(e) = std::os::unix::fs::symlink(&secret, dst2.join("sub/data.txt")) {
            panic!("symlink leaf failed: {e}");
        }
        assert!(matches!(
            cloner.clone_tree(&src.to_string_lossy(), &dst2.to_string_lossy()),
            Err(SysError::PathTraversal(_))
        ));
        let kept = match fs::read(&secret) {
            Ok(b) => b,
            Err(e) => panic!("read secret failed: {e}"),
        };
        assert_eq!(kept, b"KEEP");
        let _ = fs::remove_dir_all(&dst2);

        // FIFO inside source is rejected without hanging.
        let fifo_src = unique_dir("clone-fifo");
        let fifo = fifo_src.join("pipe");
        let dst3 = unique_dir("clone-dst3");
        let status = std::process::Command::new("mkfifo").arg(&fifo).status();
        if let Ok(st) = status
            && st.success()
        {
            let started = std::time::Instant::now();
            let res = cloner.clone_tree(&fifo_src.to_string_lossy(), &dst3.to_string_lossy());
            assert!(started.elapsed() < std::time::Duration::from_secs(2));
            assert!(matches!(res, Err(SysError::PathTraversal(_))));
        }
        let _ = fs::remove_dir_all(&fifo_src);
        let _ = fs::remove_dir_all(&dst3);
        let _ = fs::remove_dir_all(&outside);
    }

    let _ = fs::remove_dir_all(&src);
    let _ = fs::remove_dir_all(&dst);
}

#[cfg(unix)]
#[test]
fn advisory_file_lock_rejects_symlink_lock_path() {
    let dir = unique_dir("lock");
    let target = dir.join("real.lock");
    let link = dir.join("link.lock");
    if let Err(e) = fs::write(&target, b"") {
        panic!("write target lock failed: {e}");
    }
    if let Err(e) = std::os::unix::fs::symlink(&target, &link) {
        panic!("symlink lock failed: {e}");
    }
    let locker = AdvisoryFileLock::new();
    assert!(matches!(
        locker.try_lock_exclusive(&link.to_string_lossy()),
        Err(SysError::PathTraversal(_))
    ));
    let _ = fs::remove_dir_all(&dir);
}
