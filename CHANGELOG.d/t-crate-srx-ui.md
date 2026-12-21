# Changelog Fragment: `t-crate-srx-ui`

Author: Sarvex ☠ Jatasra
Version: 0.0.1
Status: Draft
Standard: ASD-STE100 Issue 9

## Summary

* Added a `ThemeId::is_high_contrast()` verification test for all 22 themes in `crates/srx-icons/tests/theme.rs`.
* Added `PartRegion`, `PartViewHost`, `PartFlushReport`, `FocusRegionRing`, and `RovingTabIndex` in `crates/srx-kit/src/part.rs` (`FF-058`).
* Added `PART_PANE_ID_BASE` so workbench region IDs stay disjoint from `LayoutTree` pane IDs.
* Added sanitized live-region announcements (`LiveRegionPoliteness`, `LiveRegionAnnouncement`, `ThrottledA11yAdapter::announce_live_region`) in `crates/srx-kit/src/overlay.rs` (`FF-068`).
* Added `F6` and `Shift+F6` keybindings, `OverlayDispatcher::has_focus_trap`, and `UiIntent::CycleFocusLandmark`.
* Wired private `PartViewHost`, `FocusRegionRing`, and `ThrottledA11yAdapter` into headless `DesktopShell` with read-only accessors, `sync_layout_mode`, `high_contrast_border`, and TV kiosk guards.
* Updated `srx-ui/src/main.rs` to call `sync_layout_mode` and `srx-ui/src/gpui_app.rs` to route `toggle_workspace_mode` through `DesktopShell::morph_workspace`.
* Added `DiffBoundingBox`, `PixelDiffVisual`, `diff_images_visual`, and pre-allocation input guards in `crates/srx-drive/src/pixeldiff.rs` (`FF-053`).
* Added `VerSurf55Report` and `DriveRunner::run_ver_surf_55` with a zero-allocation ASCII pre-filter in `crates/srx-drive/src/workloads.rs` (`FF-067`).
* Wired `ver-surf-55` in `crates/srx-drive/src/main.rs`, routed `DriveOpcode::MorphWorkspace` through `dispatch_intent`, and increased `IO_TIMEOUT` to 30 seconds.
* Scope note: headless `srx-kit`, `DesktopShell`, and `srx-drive` manage workbench parts, focus order, and live-region delivery.
