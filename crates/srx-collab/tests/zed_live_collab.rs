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

#[test]
fn hardens_endpoint_follow_channels_and_call_room_guards() -> Result<(), CollabError> {
    use srx_collab::{MAX_CHANNEL_DEPTH, MAX_FOLLOW_PEERS};

    for bad_url in [
        "wss://collab.zed\u{200B}.dev/ws",
        "http://relay.example.org/p2p",
        "javascript:alert(1)",
        "https://user:pass@relay.example.org/p2p",
        "https://zed.industries/collab",
    ] {
        assert!(
            reject_zed_cloud_endpoint(bad_url).is_err(),
            "expected rejection for {bad_url:?}"
        );
    }

    let local = [9u8; 32];
    let mut follow = FollowModeState::new(local);
    assert!(follow.start_following([0u8; 32]).is_err());
    for i in 1..=MAX_FOLLOW_PEERS {
        let mut id = [0u8; 32];
        let idx = i as u16;
        id[0] = (idx & 0xff) as u8;
        id[1] = (idx >> 8) as u8;
        follow.update_cursor(PeerCursorState {
            node_id: id,
            device_label: format!("peer-{i}"),
            doc_id: "src/lib.rs".to_owned(),
            line: i,
            col: 0,
            selection_end: None,
            updated_lamport: i as u64,
        })?;
    }
    let overflow = [0xfe; 32];
    assert!(
        follow
            .update_cursor(PeerCursorState {
                node_id: overflow,
                device_label: "overflow".to_owned(),
                doc_id: "src/lib.rs".to_owned(),
                line: 1,
                col: 0,
                selection_end: None,
                updated_lamport: 999,
            })
            .is_err()
    );

    let alice = [1u8; 32];
    let bob = [2u8; 32];
    let mut tree = CollabChannelTree::new();
    tree.create_channel("c0", "Root", None)?;
    assert!(tree.create_channel("c0", "Dup", None).is_err());
    assert!(tree.join_channel("c0", [0u8; 32]).is_err());
    assert!(tree.post_message("c0", [0u8; 32], "hi", 1).is_err());
    assert!(tree.post_message("c0", bob, "unjoined", 1).is_err());
    tree.join_channel("c0", alice)?;
    let _ = tree.post_message("c0", alice, "joined", 2)?;

    let mut parent = "c0".to_owned();
    for d in 1..MAX_CHANNEL_DEPTH {
        let cid = format!("c{d}");
        tree.create_channel(&cid, &cid, Some(parent))?;
        parent = cid;
    }
    assert!(
        tree.create_channel("too-deep", "Too Deep", Some(parent))
            .is_err()
    );

    let mut room = AudioCallRoom::new("safe-room")?;
    let revoked = PeerIdentity {
        node_id: [3u8; 32],
        device_label: "revoked".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: true,
    };
    let zero_peer = PeerIdentity {
        node_id: [0u8; 32],
        device_label: "zero".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    };
    let bad_label = PeerIdentity {
        node_id: [4u8; 32],
        device_label: "bad\u{E0001}label".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    };
    assert!(room.join(&revoked).is_err());
    assert!(room.join(&zero_peer).is_err());
    assert!(room.join(&bad_label).is_err());
    Ok(())
}
