//! Wave 3 Zed runtime UI tests: DAP, REPL, Remote (SSH/WSL2/DevContainer), and WASI extensions.

use srx_kit::SurfaceError;
use srx_ui::{
    DapBreakpointKind, DapStepAction, DapWorkbenchModel, ExtensionWorkbenchModel,
    RemoteSessionEntry, RemoteTargetKind, RemoteWorkbenchModel, ReplWorkbenchModel,
    WasiExtensionEntry,
};

#[test]
fn dap_watch_console_scrubbing_and_kiosk_guards() -> Result<(), SurfaceError> {
    let mut dap = DapWorkbenchModel::default();
    assert!(matches!(
        dap.add_breakpoint("src/main.rs", 10, DapBreakpointKind::Line, true),
        Err(SurfaceError::TvKioskReadOnly)
    ));
    let id = dap.add_breakpoint(
        "src/main.rs",
        10,
        DapBreakpointKind::Conditional("x > 3".to_owned()),
        false,
    )?;
    assert!(!dap.toggle_breakpoint(id, false)?);
    assert!(
        dap.add_watch("std::process::Command::new(\"sh\")", false)
            .is_err()
    );
    dap.add_watch("counter", false)?;
    dap.step(DapStepAction::StepOver, false)?;
    assert!(dap.active && dap.paused);
    dap.push_console_line("\x1b[31merr\x1b[0m\u{202E}ok\x1b]0;title\x07");
    assert_eq!(dap.console().front().map(String::as_str), Some("errok"));
    Ok(())
}

#[test]
fn repl_remote_and_extension_trust_invariants() -> Result<(), SurfaceError> {
    let mut repl = ReplWorkbenchModel::default();
    assert!(repl.queue_cell("1 + 1", "2", false).is_err());
    repl.grant_trust("sarvex", false)?;
    let _ = repl.queue_cell("1 + 1", "\x1b[32m2\x1b[0m", false)?;
    assert_eq!(repl.cells()[0].output, "2");
    assert!(matches!(
        repl.interrupt(true),
        Err(SurfaceError::TvKioskReadOnly)
    ));

    let mut remote = RemoteWorkbenchModel::default();
    assert!(
        remote
            .connect(
                RemoteSessionEntry {
                    id: "wsl1".to_owned(),
                    label: "Ubuntu".to_owned(),
                    kind: RemoteTargetKind::Wsl2Vsock,
                    transport: "tcp".to_owned(),
                    trusted: true,
                    connected: false,
                    forwarded_ports: Vec::new(),
                },
                false,
            )
            .is_err()
    );
    assert!(
        remote
            .connect(
                RemoteSessionEntry {
                    id: "dc1".to_owned(),
                    label: "Rust DC".to_owned(),
                    kind: RemoteTargetKind::DevContainer,
                    transport: "docker".to_owned(),
                    trusted: false,
                    connected: false,
                    forwarded_ports: Vec::new(),
                },
                false,
            )
            .is_err()
    );
    remote.connect(
        RemoteSessionEntry {
            id: "ssh1".to_owned(),
            label: "devbox".to_owned(),
            kind: RemoteTargetKind::Ssh,
            transport: "ssh".to_owned(),
            trusted: true,
            connected: false,
            forwarded_ports: Vec::new(),
        },
        false,
    )?;
    remote.forward_port("ssh1", 8080, false)?;
    assert_eq!(remote.sessions()[0].forwarded_ports, vec![8080]);

    let mut ext = ExtensionWorkbenchModel::default();
    assert!(
        ext.install(
            WasiExtensionEntry {
                id: "bad".to_owned(),
                version: "0.1.0".to_owned(),
                verified_signature: false,
                capabilities: vec![],
                enabled: true,
            },
            false,
        )
        .is_err()
    );
    ext.install(
        WasiExtensionEntry {
            id: "rust-fmt".to_owned(),
            version: "1.0.0".to_owned(),
            verified_signature: true,
            capabilities: vec!["format".to_owned()],
            enabled: true,
        },
        false,
    )?;
    assert!(!ext.toggle_enabled("rust-fmt", false)?);
    ext.uninstall("rust-fmt", false)?;
    assert!(ext.extensions().is_empty());
    Ok(())
}
