//! Wave 4 Zed collab UI tests: peer presence, follow mode, channels, calls (`FF-105`, `FF-163`).

use srx_kit::SurfaceError;
use srx_ui::{CollabWorkbenchModel, UiPeerPresence};

#[test]
fn collab_workbench_syncs_presence_channels_calls_and_blocks_zed_cloud() -> Result<(), SurfaceError>
{
    let mut c = CollabWorkbenchModel::new("alice");
    assert!(c.set_relay_url("wss://collab.zed.dev", false).is_err());
    c.set_relay_url("https://relay.sharbh.local", false)?;

    // Read-only peer presence update allowed on TV kiosks.
    c.upsert_peer_presence(UiPeerPresence {
        peer_id: "bob".to_owned(),
        display_name: "Bob".to_owned(),
        doc_path: "src/lib.rs".to_owned(),
        line: 14,
        col: 2,
        muted: false,
        deafened: false,
    })?;
    assert_eq!(c.remote_cursors_for_doc("src/lib.rs").len(), 1);

    // Follow cycle blocked.
    c.set_peer_follow("bob", Some("alice".to_owned()));
    assert!(c.follow_peer("bob").is_err());
    c.set_peer_follow("bob", None);
    c.follow_peer("bob")?;
    assert_eq!(c.synced_cursor(), Some(("src/lib.rs", 14, 2)));
    assert!(c.on_local_edit());
    assert!(c.following_peer.is_none());

    // Channels and audio-first call guards.
    assert!(matches!(
        c.create_channel("eng", "Engineering", true),
        Err(SurfaceError::TvKioskReadOnly)
    ));
    c.create_channel("eng", "Engineering", false)?;
    assert_eq!(c.channels().len(), 1);

    assert!(matches!(
        c.join_call(true),
        Err(SurfaceError::TvKioskReadOnly)
    ));
    c.join_call(false)?;
    assert!(c.in_call && !c.screen_share_active);
    assert!(c.toggle_deafen(false)?);
    assert!(c.local_muted);
    c.leave_call(false)?;
    assert!(!c.in_call);
    Ok(())
}
