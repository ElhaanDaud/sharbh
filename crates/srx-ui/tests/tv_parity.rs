//! Verifies `srx-ui --kiosk-tv` uses the exact same canonical 10-foot TV focus transitions as `srx-kit::tv`.

use srx_icons::theme::ThemeId;
use srx_kit::{DpadDir, TvFocusProfile, UiIntent};
use srx_ui::{DesktopShell, GpuBackend, HeadlessDesktopBackend};

#[test]
fn kiosk_tv_shell_matches_canonical_tv_focus_profile() {
    let mut shell = DesktopShell::new(
        Box::new(HeadlessDesktopBackend::new(1920, 1080, GpuBackend::Metal)),
        true,
        ThemeId::SharbhDark,
    );
    let mut profile = TvFocusProfile::wallboard_1080p();
    assert_eq!(shell.tv_grid, profile.grid);
    assert_eq!(shell.tv_focus, Some(profile.active_tile));

    for dir in [
        DpadDir::Right,
        DpadDir::Down,
        DpadDir::Left,
        DpadDir::Up,
        DpadDir::Up,
        DpadDir::Left,
    ] {
        let _ = profile.step(dir);
        let _ = shell.dispatch_intent(UiIntent::TvNavigate(dir));
        assert_eq!(
            shell.tv_focus,
            Some(profile.active_tile),
            "TV focus diverged after {dir:?}"
        );
    }
}
