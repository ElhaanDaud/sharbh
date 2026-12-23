use srx_editor::{NotebookTrustGrant, TestCaseNode, TestCaseStatus, parse_lcov};
use srx_icons::theme::ThemeId;
use srx_kit::{PartRegion, SurfaceError};
use srx_ui::{
    BreakpointKind, DesktopShell, HeadlessDesktopBackend, MediaStreamRegistry, PluginListEntry,
    SubsystemAction,
};
use std::collections::BTreeMap;

#[test]
fn subsystems_debug_test_notebook_webview_plugins_and_guards() {
    let mut shell = DesktopShell::new(
        Box::new(HeadlessDesktopBackend::default()),
        false,
        ThemeId::SharbhDark,
    );
    assert_eq!(shell.webview_count(), 0);

    // DAP Debug: breakpoint, watch denial, scrubbed console.
    let _ = shell
        .dispatch_subsystem_action(SubsystemAction::DebugAddBreakpoint {
            path: "src/main.rs".to_owned(),
            line: 12,
            kind: BreakpointKind::Conditional {
                condition: "x > 3".to_owned(),
            },
        })
        .unwrap_or_else(|e| panic!("bp: {e}"));
    assert!(
        shell
            .dispatch_subsystem_action(SubsystemAction::DebugAddWatch {
                expr: "std::env::var(\"OPENAI_API_KEY\")".to_owned(),
            })
            .is_err()
    );
    let _ = shell
        .dispatch_subsystem_action(SubsystemAction::DebugAppendConsole {
            line: "token=sk-proj-1234567890abcdef1234567890abcdef".to_owned(),
        })
        .unwrap_or_else(|e| panic!("console: {e}"));
    assert!(!shell.subsystems().debug.console_lines[0].contains("sk-proj-"));

    // Test Explorer wrapping srx_editor::TestExplorerModel + coverage gutter.
    let _ = shell
        .dispatch_subsystem_action(SubsystemAction::TestUpsertCase {
            case: TestCaseNode {
                id: "t1".to_owned(),
                suite: "core".to_owned(),
                name: "adds".to_owned(),
                file_path: "src/lib.rs".to_owned(),
                line: 10,
                status: TestCaseStatus::Failed,
                duration_ms: 4,
            },
        })
        .unwrap_or_else(|e| panic!("test upsert: {e}"));
    let cov = parse_lcov("SF:src/lib.rs\nLF:10\nLH:8\nend_of_record\n")
        .unwrap_or_else(|e| panic!("lcov: {e}"));
    shell.subsystems_mut().tests.set_coverage(&cov);
    shell
        .subsystems_mut()
        .tests
        .set_file_gutter("src/lib.rs", BTreeMap::from([(10, 3)]));
    assert_eq!(shell.subsystems().tests.visible_cases().len(), 1);
    assert_eq!(
        shell
            .subsystems()
            .tests
            .model
            .coverage
            .coverage_pct_bps("src/lib.rs"),
        Some(8_000)
    );

    // Jupyter Notebook trust gate (BLAKE3-pinned).
    let ipynb = r##"{
        "nbformat": 4,
        "metadata": { "kernelspec": { "name": "python3" } },
        "cells": [
            { "cell_type": "markdown", "source": ["# Analysis\n"] },
            { "cell_type": "code", "source": ["print(1)\n"], "outputs": [] }
        ]
    }"##;
    let r_nb = shell
        .dispatch_subsystem_action(SubsystemAction::NotebookOpenIpynb {
            raw_json: ipynb.to_owned(),
        })
        .unwrap_or_else(|e| panic!("nb open: {e}"));
    assert!(r_nb.was_painted(PartRegion::MainStage));
    assert_eq!(r_nb.painted_count, 1);
    assert!(
        shell
            .subsystems()
            .notebook
            .authorize_kernel(None, 100)
            .is_err()
    );
    let digest = shell
        .subsystems()
        .notebook
        .document
        .as_ref()
        .unwrap_or_else(|| panic!("missing doc"))
        .content_blake3;
    let grant = NotebookTrustGrant {
        notebook_blake3: digest,
        granted_by: "user".to_owned(),
        issued_at_ns: 50,
        expires_at_ns: 500,
    };
    assert!(
        shell
            .subsystems()
            .notebook
            .authorize_kernel(Some(&grant), 100)
            .is_ok()
    );

    // Out-of-process Webview IPC bridge, Simple Browser SSRF guard, PDF, Markdown sync, Media Carousel.
    let _ = shell
        .dispatch_subsystem_action(SubsystemAction::WebviewSendJson {
            panel_id: "docs".to_owned(),
            payload_json: "{\"op\":\"ping\"}".to_owned(),
        })
        .unwrap_or_else(|e| panic!("webview ipc: {e}"));
    assert_eq!(shell.webview_count(), 0);
    assert!(
        shell
            .dispatch_subsystem_action(SubsystemAction::BrowserNavigate {
                url: "http://169.254.169.254/latest".to_owned(),
            })
            .is_err()
    );
    let _ = shell
        .dispatch_subsystem_action(SubsystemAction::BrowserNavigate {
            url: "https://main-abc123.localhost/index.html".to_owned(),
        })
        .unwrap_or_else(|e| panic!("browser nav: {e}"));
    shell.subsystems_mut().pdf_viewer.open("guide.pdf", 12);
    assert_eq!(shell.subsystems_mut().pdf_viewer.goto_page(99), 12);
    assert_eq!(shell.subsystems_mut().pdf_viewer.set_zoom(999), 400);
    shell.subsystems_mut().markdown_sync.anchors = vec![(0, 0), (20, 480)];
    assert_eq!(
        shell.subsystems_mut().markdown_sync.sync_from_source(25),
        480
    );
    assert_eq!(
        shell.subsystems_mut().markdown_sync.sync_from_preview(500),
        20
    );

    let mut media_reg = MediaStreamRegistry::new([0x55; 32]);
    shell
        .subsystems_mut()
        .media_carousel
        .add_item(
            &mut media_reg,
            "clip",
            "assets/clip.mp4",
            "video/mp4",
            64,
            5_000,
        )
        .unwrap_or_else(|e| panic!("carousel add: {e}"));
    assert_eq!(shell.subsystems().media_carousel.len(), 1);

    // WASI 0.3 Plugins view enforces signature verification.
    shell
        .subsystems_mut()
        .plugins
        .register(PluginListEntry {
            plugin_id: "unsigned.ext".to_owned(),
            display_name: "Unsigned".to_owned(),
            version: "0.1.0".to_owned(),
            signature_verified: false,
            installed: false,
            enabled: false,
            capabilities: vec!["read_scoped".to_owned()],
            max_fuel: 100_000,
            max_memory_bytes: 1_048_576,
        })
        .unwrap_or_else(|e| panic!("reg unsigned: {e}"));
    assert!(
        shell
            .dispatch_subsystem_action(SubsystemAction::PluginInstall {
                plugin_id: "unsigned.ext".to_owned(),
            })
            .is_err()
    );
    shell
        .subsystems_mut()
        .plugins
        .register(PluginListEntry {
            plugin_id: "signed.ext".to_owned(),
            display_name: "Signed".to_owned(),
            version: "0.1.0".to_owned(),
            signature_verified: true,
            installed: false,
            enabled: false,
            capabilities: vec!["read_scoped".to_owned()],
            max_fuel: 100_000,
            max_memory_bytes: 1_048_576,
        })
        .unwrap_or_else(|e| panic!("reg signed: {e}"));
    let _ = shell
        .dispatch_subsystem_action(SubsystemAction::PluginInstall {
            plugin_id: "signed.ext".to_owned(),
        })
        .unwrap_or_else(|e| panic!("install signed: {e}"));

    // Kiosk TV denies mutating subsystem actions.
    let mut kiosk = DesktopShell::new(
        Box::new(HeadlessDesktopBackend::default()),
        true,
        ThemeId::SharbhDark,
    );
    assert!(matches!(
        kiosk.dispatch_subsystem_action(SubsystemAction::TestToggleWatch),
        Err(SurfaceError::TvKioskReadOnly)
    ));
}
