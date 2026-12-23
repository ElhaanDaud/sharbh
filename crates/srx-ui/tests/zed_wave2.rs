//! Wave 2 Zed AI workbench tests: Edit Prediction, Inline Assistant, Agent Panel (`FF-160`, `FF-161`).

use srx_editor::{RopeBuffer, TextBuffer};
use srx_kit::SurfaceError;
use srx_policy::PolicyVerdict;
use srx_proto::ByteOffset;
use srx_ui::{
    AgentPanelController, AgentProfileKind, ContextMention, EditPredictionController,
    EditPredictionMode, InlineAssistantController,
};

#[test]
fn edit_prediction_partial_accepts_and_rejects_stale_or_kiosk() -> Result<(), SurfaceError> {
    let mut buf = RopeBuffer::from_str("fn ");
    let mut ctrl = EditPredictionController::new(EditPredictionMode::Subtle);
    ctrl.propose(
        buf.rev(),
        "src/lib.rs",
        3,
        "hello_world() {\n    42\n}",
        "complete fn",
    );
    assert!(matches!(
        ctrl.accept_next_word(&mut buf, true),
        Err(SurfaceError::TvKioskReadOnly)
    ));
    let w = ctrl.accept_next_word(&mut buf, false)?;
    assert_eq!(w.as_deref(), Some("hello_world"));
    let line = ctrl.accept_next_line(&mut buf, false)?;
    assert_eq!(line.as_deref(), Some("() {\n"));
    let full = ctrl.accept_full(&mut buf, false)?;
    assert_eq!(full.as_deref(), Some("    42\n}"));
    let text = buf
        .slice_utf8(ByteOffset(0)..buf.len_bytes())
        .map_err(|e| SurfaceError::Platform(e.to_string()))?;
    assert_eq!(text, "fn hello_world() {\n    42\n}");

    // Stale revision rejected
    let old_rev = buf.rev();
    ctrl.propose(old_rev, "src/lib.rs", 0, "// stale\n", "stale");
    buf.apply_batch(
        old_rev,
        &[srx_editor::TextEdit {
            range: ByteOffset(0)..ByteOffset(0),
            replacement: "// moved\n".to_owned(),
        }],
    )
    .map_err(|e| SurfaceError::Platform(e.to_string()))?;
    assert!(ctrl.accept_full(&mut buf, false).is_err());
    Ok(())
}

#[test]
fn inline_assistant_and_agent_panel_profiles_enforce_policy_and_kiosk() -> Result<(), SurfaceError>
{
    let mut buf = RopeBuffer::from_str("let x = 1;");
    let mut ia = InlineAssistantController::default();
    ia.start("rename", buf.rev(), 4, 5, "count", false)?;
    ia.regenerate("total", false)?;
    assert_eq!(ia.draft().map(|d| d.generation), Some(2));
    ia.accept(&mut buf, false)?;
    let out = buf
        .slice_utf8(ByteOffset(0)..buf.len_bytes())
        .map_err(|e| SurfaceError::Platform(e.to_string()))?;
    assert_eq!(out, "let total = 1;");

    let mut panel = AgentPanelController::new(AgentProfileKind::Write);
    panel.push_message(
        "user",
        "Check diagnostics",
        vec![ContextMention::Diagnostics, ContextMention::Diff],
        false,
    )?;
    assert_eq!(panel.transcript().len(), 1);
    assert!(matches!(
        panel.authorize_tool_call("edit_file", true, true),
        Err(SurfaceError::TvKioskReadOnly)
    ));
    let _write_verdict = panel.authorize_tool_call("src/lib.rs", true, false)?;

    // Switch to Ask -> mutating tools denied
    assert_eq!(panel.cycle_profile(false)?, AgentProfileKind::Ask);
    assert!(matches!(
        panel.authorize_tool_call("src/lib.rs", true, false)?,
        PolicyVerdict::Forbid { .. }
    ));

    // Switch to Minimal -> all tools denied
    assert_eq!(panel.cycle_profile(false)?, AgentProfileKind::Minimal);
    assert!(matches!(
        panel.authorize_tool_call("src/lib.rs", false, false)?,
        PolicyVerdict::Forbid { .. }
    ));
    Ok(())
}
