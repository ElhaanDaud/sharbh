//! Wave 4 live P2P collaboration tests: cursors, follow mode, channels, and calls (`FF-105`, `FF-163`).

use srx_collab::{
    AudioCallRoom, CollabChannelTree, CollabError, CollabSurfaceKind, FollowModeState,
    PeerCursorState, PeerIdentity, SdpGlareRole, reject_zed_cloud_endpoint,
};

#[test]
fn follow_mode_prevents_cycles_and_auto_unfollows_on_local_edit() -> Result<(), CollabError> {
    let a = [1u8; 32];
    let b = [2u8; 32];
    let c = [3u8; 32];
    let mut follow = FollowModeState::new(a);

    assert!(follow.start_following(a).is_err());

    // B -> C -> A cycle blocked
    follow.set_peer_follow(b, Some(c));
    follow.set_peer_follow(c, Some(a));
    assert!(follow.start_following(b).is_err());

    // Break cycle
    follow.set_peer_follow(c, None);
    follow.start_following(b)?;
    follow.update_cursor(PeerCursorState {
        node_id: b,
        device_label: "laptop".to_owned(),
        doc_id: "src/main.rs".to_owned(),
        line: 24,
        col: 8,
        selection_end: None,
        updated_lamport: 5,
    })?;
    assert_eq!(follow.synced_viewport(), Some(("src/main.rs", 24, 8)));

    assert!(follow.on_local_edit());
    assert!(follow.following().is_none());
    Ok(())
}

#[test]
fn channels_audio_call_room_and_no_zed_cloud_urls() -> Result<(), CollabError> {
    assert!(reject_zed_cloud_endpoint("wss://collab.zed.dev/ws").is_err());
    assert!(reject_zed_cloud_endpoint("https://relay.example.org/p2p").is_ok());

    let alice = PeerIdentity {
        node_id: [1u8; 32],
        device_label: "alice-mac".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    };
    let bob = PeerIdentity {
        node_id: [2u8; 32],
        device_label: "bob-linux".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    };

    let mut tree = CollabChannelTree::new();
    tree.create_channel("eng", "Engineering", None)?;
    tree.create_channel("rust", "Rust", Some("eng".to_owned()))?;
    tree.join_channel("rust", alice.node_id)?;
    tree.post_message("rust", alice.node_id, "Ready to pair", 1)?;
    assert_eq!(tree.messages_for("rust").len(), 1);
    assert!(
        tree.post_message("rust", alice.node_id, "bad\u{202E}msg", 2)
            .is_err()
    );

    let mut room = AudioCallRoom::new("pair-1")?;
    assert!(!room.screen_share_active);
    room.join(&alice)?;
    room.join(&bob)?;
    room.set_deafened(&bob.node_id, true)?;
    assert!(room.participants()[&bob.node_id].muted);
    let r1 = room.glare_role(&alice.node_id, &bob.node_id);
    let r2 = room.glare_role(&bob.node_id, &alice.node_id);
    assert_ne!(r1, r2);
    assert!(matches!(r1, SdpGlareRole::Polite | SdpGlareRole::Impolite));
    room.leave(&bob.node_id);
    room.leave(&alice.node_id);
    assert!(room.participants().is_empty());
    Ok(())
}
