#![cfg(feature = "blob-bt")]
#![forbid(unsafe_code)]

//! Integration & security tests for Phase 5 clean-room `BEP 52` BitTorrent v2 engine (`ADR-0016`).

use srx_collab::bt::{
    BEP52_BLOCK_BYTES, BT_HANDSHAKE_LEN, BtHandshake, BtLeechClient, BtMessage, BtSessionConfig,
    MAX_BT_MESSAGE_BYTES, announce_http_tracker_checked, compute_bep52_merkle_root_from_pieces,
    compute_bep52_piece_hash, parse_compact_tracker_peers, read_bt_message,
    validate_and_resolve_tracker, validate_peer_addr, write_bt_message,
};
use srx_sandbox::SsrfPolicy;
use std::fs;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn unique_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-bt-phase5-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

fn build_test_payload(
    piece_length: usize,
    num_pieces: usize,
) -> (Vec<u8>, Vec<[u8; 32]>, [u8; 32]) {
    let total = piece_length * num_pieces;
    let mut data = Vec::with_capacity(total);
    for i in 0..total {
        data.push(((i * 31 + 17) & 0xFF) as u8);
    }
    let piece_hashes: Vec<[u8; 32]> = data
        .chunks(piece_length)
        .map(compute_bep52_piece_hash)
        .collect();
    let root = compute_bep52_merkle_root_from_pieces(&piece_hashes);
    (data, piece_hashes, root)
}

#[tokio::test]
async fn private_swarm_forbids_dht_lsd_pex_and_udp_trackers() {
    let bad_private = BtSessionConfig {
        dht_enabled: true,
        ..BtSessionConfig::default()
    };
    assert!(bad_private.validate().is_err());

    let bad_lsd = BtSessionConfig {
        lsd_enabled: true,
        ..BtSessionConfig::default()
    };
    assert!(bad_lsd.validate().is_err());

    let bad_pex = BtSessionConfig {
        pex_enabled: true,
        ..BtSessionConfig::default()
    };
    assert!(bad_pex.validate().is_err());

    let airgap = BtSessionConfig {
        ssrf_policy: SsrfPolicy::AirgapLocal,
        ..BtSessionConfig::default()
    };
    assert!(airgap.validate().is_err());

    let internet = BtSessionConfig {
        private: false,
        ssrf_policy: SsrfPolicy::InternetRelay,
        allow_loopback_for_tests: false,
        ..BtSessionConfig::default()
    };
    assert!(
        validate_and_resolve_tracker("udp://tracker.example:6969/announce", &internet)
            .await
            .is_err()
    );
    assert!(
        validate_peer_addr(
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254)), 6881),
            &internet
        )
        .is_err()
    );
    assert!(
        validate_peer_addr(
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 6881),
            &internet
        )
        .is_err()
    );
    assert!(
        validate_peer_addr(
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), 6881),
            &internet
        )
        .is_err()
    );

    // Compact tracker response: 1 IPv4 + 1 IPv6.
    let mut bencoded = Vec::new();
    bencoded.extend_from_slice(b"d5:peers6:");
    bencoded.extend_from_slice(&[198, 51, 100, 7, 0x1A, 0xE1]); // 198.51.100.7:6881
    bencoded.extend_from_slice(b"6:peers618:");
    bencoded.extend_from_slice(&Ipv6Addr::new(0x2001, 0x0db8, 0, 0, 0, 0, 0, 1).octets());
    bencoded.extend_from_slice(&[0x1A, 0xE2]); // :6882
    bencoded.push(b'e');
    let parsed = parse_compact_tracker_peers(&bencoded)
        .unwrap_or_else(|e| panic!("parse_compact_tracker_peers: {e}"));
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].port(), 6881);
    assert_eq!(parsed[1].port(), 6882);

    let fail_resp = b"d14:failure reason12:access denied";
    assert!(parse_compact_tracker_peers(fail_resp).is_err());
}

#[tokio::test]
async fn bt_handshake_and_message_codec_reject_oversized_and_bad_infohash() {
    let root = [0xABu8; 32];
    let peer_id = [0x11u8; 20];
    let hs = BtHandshake::new_v2(root, peer_id);
    assert!(hs.supports_v2());
    let decoded = BtHandshake::decode(&hs.encode()).unwrap_or_else(|e| panic!("decode hs: {e}"));
    assert_eq!(decoded, hs);

    let mut bad_hs = hs.encode();
    bad_hs[1] = b'X';
    assert!(BtHandshake::decode(&bad_hs).is_err());

    let msgs = vec![
        BtMessage::KeepAlive,
        BtMessage::Choke,
        BtMessage::Unchoke,
        BtMessage::Interested,
        BtMessage::NotInterested,
        BtMessage::Have { piece_index: 3 },
        BtMessage::Bitfield(vec![0xFF, 0x80]),
        BtMessage::Request {
            index: 1,
            begin: 0,
            length: BEP52_BLOCK_BYTES as u32,
        },
        BtMessage::Piece {
            index: 1,
            begin: 0,
            block: vec![1, 2, 3, 4],
        },
        BtMessage::Cancel {
            index: 1,
            begin: 0,
            length: 16,
        },
        BtMessage::HashRequest {
            pieces_root: root,
            base_layer: 0,
            index: 0,
            length: 2,
            proof_layers: 1,
        },
        BtMessage::Hashes {
            pieces_root: root,
            base_layer: 0,
            index: 0,
            length: 2,
            proof_layers: 1,
            hashes: vec![[1u8; 32], [2u8; 32]],
        },
        BtMessage::HashReject {
            pieces_root: root,
            base_layer: 0,
            index: 0,
            length: 2,
            proof_layers: 1,
        },
    ];
    for m in msgs {
        let raw = m
            .encode_payload()
            .unwrap_or_else(|e| panic!("encode {m:?}: {e}"));
        let round = BtMessage::decode_payload(&raw).unwrap_or_else(|e| panic!("decode {m:?}: {e}"));
        assert_eq!(round, m);
    }

    let huge = vec![0u8; MAX_BT_MESSAGE_BYTES + 1];
    assert!(BtMessage::decode_payload(&huge).is_err());
}

#[tokio::test]
async fn byzantine_corrupt_piece_rejected_before_have_and_recovered_from_honest_peer() {
    let dir = unique_temp_dir("byzantine");
    let piece_len = BEP52_BLOCK_BYTES * 2; // 32 KiB per piece
    let (data, piece_hashes, root) = build_test_payload(piece_len, 2);

    let bad_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind bad peer: {e}"));
    let bad_addr = bad_listener
        .local_addr()
        .unwrap_or_else(|e| panic!("bad local_addr: {e}"));
    let good_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind good peer: {e}"));
    let good_addr = good_listener
        .local_addr()
        .unwrap_or_else(|e| panic!("good local_addr: {e}"));

    let bad_peer_saw_have = Arc::new(Mutex::new(Vec::<u32>::new()));
    let bad_haves_clone = Arc::clone(&bad_peer_saw_have);
    let bad_data = data.clone();
    let bad_task = tokio::spawn(async move {
        let Ok((mut sock, _)) = bad_listener.accept().await else {
            return;
        };
        let mut hs_buf = [0u8; BT_HANDSHAKE_LEN];
        if sock.read_exact(&mut hs_buf).await.is_err() {
            return;
        }
        let hs = BtHandshake::new_v2(root, [0xB1u8; 20]);
        let _ = sock.write_all(&hs.encode()).await;
        let _ = write_bt_message(&mut sock, &BtMessage::Unchoke).await;
        loop {
            match tokio::time::timeout(Duration::from_secs(2), read_bt_message(&mut sock)).await {
                Ok(Ok(BtMessage::Request {
                    index,
                    begin,
                    length,
                })) => {
                    let off = index as usize * piece_len + begin as usize;
                    let mut block = bad_data[off..off + length as usize].to_vec();
                    // Corrupt piece 0!
                    if index == 0 && !block.is_empty() {
                        block[0] ^= 0xFF;
                    }
                    let _ = write_bt_message(
                        &mut sock,
                        &BtMessage::Piece {
                            index,
                            begin,
                            block,
                        },
                    )
                    .await;
                }
                Ok(Ok(BtMessage::Have { piece_index })) => {
                    if let Ok(mut g) = bad_haves_clone.lock() {
                        g.push(piece_index);
                    }
                }
                Ok(Ok(_)) => continue,
                Ok(Err(_)) | Err(_) => break,
            }
        }
    });

    let good_data = data.clone();
    let good_task = tokio::spawn(async move {
        let Ok((mut sock, _)) = good_listener.accept().await else {
            return;
        };
        let mut hs_buf = [0u8; BT_HANDSHAKE_LEN];
        if sock.read_exact(&mut hs_buf).await.is_err() {
            return;
        }
        let hs = BtHandshake::new_v2(root, [0xA1u8; 20]);
        let _ = sock.write_all(&hs.encode()).await;
        let _ = write_bt_message(&mut sock, &BtMessage::Unchoke).await;
        loop {
            match tokio::time::timeout(Duration::from_secs(2), read_bt_message(&mut sock)).await {
                Ok(Ok(BtMessage::Request {
                    index,
                    begin,
                    length,
                })) => {
                    let off = index as usize * piece_len + begin as usize;
                    let block = good_data[off..off + length as usize].to_vec();
                    let _ = write_bt_message(
                        &mut sock,
                        &BtMessage::Piece {
                            index,
                            begin,
                            block,
                        },
                    )
                    .await;
                }
                Ok(Ok(_)) => continue,
                Ok(Err(_)) | Err(_) => break,
            }
        }
    });

    let cfg = BtSessionConfig {
        private: true,
        ssrf_policy: SsrfPolicy::LanVpnMesh {
            vpn_cidrs: Vec::new(),
        },
        allow_loopback_for_tests: true,
        ..BtSessionConfig::default()
    };
    let slot = dir.join("0.part");
    let outcome = BtLeechClient::fetch_file_to_staging_slot(
        root,
        &piece_hashes,
        data.len() as u64,
        piece_len as u32,
        &[bad_addr, good_addr],
        &slot,
        &cfg,
    )
    .await
    .unwrap_or_else(|e| panic!("fetch_file_to_staging_slot: {e}"));

    let _ = bad_task.await;
    let _ = good_task.await;

    assert_eq!(outcome.audit.byzantine_pieces_dropped, 1);
    assert_eq!(outcome.audit.dht_packets_sent, 0);
    assert_eq!(outcome.audit.lsd_packets_sent, 0);
    assert_eq!(outcome.audit.pex_peers_exchanged, 0);
    let bad_haves = bad_peer_saw_have
        .lock()
        .unwrap_or_else(|_| panic!("lock bad_haves"))
        .clone();
    assert!(
        bad_haves.is_empty(),
        "Byzantine peer must never receive Have"
    );
    assert_eq!(fs::read(&slot).ok(), Some(data));
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn public_leech_then_stop_enforces_upload_ratio_cap_and_exits_at_completion() {
    let dir = unique_temp_dir("upload-cap");
    let piece_len = BEP52_BLOCK_BYTES * 2; // 32 KiB per piece
    let (data, piece_hashes, root) = build_test_payload(piece_len, 2);

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind peer: {e}"));
    let addr = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("local_addr: {e}"));

    let peer_data = data.clone();
    let peer_task = tokio::spawn(async move {
        let Ok((mut sock, _)) = listener.accept().await else {
            return;
        };
        let mut hs_buf = [0u8; BT_HANDSHAKE_LEN];
        if sock.read_exact(&mut hs_buf).await.is_err() {
            return;
        }
        let hs = BtHandshake::new_v2(root, [0xC1u8; 20]);
        let _ = sock.write_all(&hs.encode()).await;
        let _ = write_bt_message(&mut sock, &BtMessage::Unchoke).await;
        let mut asked_back = false;
        loop {
            match tokio::time::timeout(Duration::from_secs(2), read_bt_message(&mut sock)).await {
                Ok(Ok(BtMessage::Request {
                    index,
                    begin,
                    length,
                })) => {
                    let off = index as usize * piece_len + begin as usize;
                    let block = peer_data[off..off + length as usize].to_vec();
                    let _ = write_bt_message(
                        &mut sock,
                        &BtMessage::Piece {
                            index,
                            begin,
                            block,
                        },
                    )
                    .await;
                }
                Ok(Ok(BtMessage::Have { piece_index: 0 })) if !asked_back => {
                    asked_back = true;
                    // Ask for 3 * 16 KiB (48 KiB) while client has only downloaded 32 KiB (1.0x cap!).
                    for b in [0u32, BEP52_BLOCK_BYTES as u32, 0u32] {
                        let _ = write_bt_message(
                            &mut sock,
                            &BtMessage::Request {
                                index: 0,
                                begin: b,
                                length: BEP52_BLOCK_BYTES as u32,
                            },
                        )
                        .await;
                    }
                }
                Ok(Ok(_)) => continue,
                Ok(Err(_)) | Err(_) => break,
            }
        }
    });

    let cfg = BtSessionConfig {
        private: false,
        ssrf_policy: SsrfPolicy::InternetRelay,
        allow_loopback_for_tests: true,
        seed_after: false,
        public_inflight_upload_ratio_bps: 10_000,
        ..BtSessionConfig::default()
    };
    let slot = dir.join("0.part");
    let outcome = BtLeechClient::fetch_file_to_staging_slot(
        root,
        &piece_hashes,
        data.len() as u64,
        piece_len as u32,
        &[addr],
        &slot,
        &cfg,
    )
    .await
    .unwrap_or_else(|e| panic!("fetch_file_to_staging_slot: {e}"));

    let _ = peer_task.await;

    assert!(outcome.exited_at_completion);
    assert!(outcome.bytes_uploaded <= outcome.bytes_downloaded);
    assert!(outcome.upload_cap_chokes >= 1);
    assert_eq!(outcome.have_indices_broadcast, vec![0, 1]);
    assert_eq!(fs::read(&slot).ok(), Some(data));
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn http_tracker_announce_parses_peers_blocks_injected_ssrf_and_rejects_redirects() {
    let tracker = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind tracker: {e}"));
    let tracker_addr = tracker
        .local_addr()
        .unwrap_or_else(|e| panic!("tracker addr: {e}"));

    // Compact peers: 93.184.216.34:6881 (allowed global unicast), 169.254.169.254:80 (IMDS blocked), 10.0.0.5:6881 (RFC1918 blocked).
    let mut bencoded = Vec::new();
    bencoded.extend_from_slice(b"d5:peers18:");
    bencoded.extend_from_slice(&[93, 184, 216, 34, 0x1A, 0xE1]);
    bencoded.extend_from_slice(&[169, 254, 169, 254, 0x00, 0x50]);
    bencoded.extend_from_slice(&[10, 0, 0, 5, 0x1A, 0xE1]);
    bencoded.push(b'e');

    let body_clone = bencoded.clone();
    let tracker_task = tokio::spawn(async move {
        let Ok((mut sock, _)) = tracker.accept().await else {
            return;
        };
        let mut req_buf = [0u8; 1024];
        let _ = sock.read(&mut req_buf).await;
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body_clone.len()
        );
        let _ = sock.write_all(header.as_bytes()).await;
        let _ = sock.write_all(&body_clone).await;
        let _ = sock.shutdown().await;
    });

    let redir = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind redir: {e}"));
    let redir_addr = redir
        .local_addr()
        .unwrap_or_else(|e| panic!("redir addr: {e}"));
    let redir_task = tokio::spawn(async move {
        let Ok((mut sock, _)) = redir.accept().await else {
            return;
        };
        let mut req_buf = [0u8; 1024];
        let _ = sock.read(&mut req_buf).await;
        let resp = "HTTP/1.1 302 Found\r\nLocation: http://169.254.169.254/latest/meta-data/\r\nConnection: close\r\n\r\n";
        let _ = sock.write_all(resp.as_bytes()).await;
        let _ = sock.shutdown().await;
    });

    let cfg = BtSessionConfig {
        private: false,
        ssrf_policy: SsrfPolicy::InternetRelay,
        allow_loopback_for_tests: true,
        ..BtSessionConfig::default()
    };
    let url = format!("http://{tracker_addr}/announce?passkey=secret");
    let out = announce_http_tracker_checked(
        &url,
        [0x42u8; 32],
        *b"-SRX001-012345678901",
        6881,
        32768,
        &cfg,
    )
    .await
    .unwrap_or_else(|e| panic!("announce_http_tracker_checked: {e}"));
    assert!(!out.sanitized_url.contains("secret"));
    assert_eq!(out.peers.len(), 1);
    assert_eq!(
        out.peers[0],
        SocketAddr::new(IpAddr::V4(Ipv4Addr::new(93, 184, 216, 34)), 6881)
    );
    assert_eq!(out.ssrf_peers_blocked, 2);

    let redir_url = format!("http://{redir_addr}/announce");
    let redir_res = announce_http_tracker_checked(
        &redir_url,
        [0x42u8; 32],
        *b"-SRX001-012345678901",
        6881,
        32768,
        &cfg,
    )
    .await;
    assert!(redir_res.is_err());

    let https_res = announce_http_tracker_checked(
        "https://tracker.example/announce",
        [0x42u8; 32],
        *b"-SRX001-012345678901",
        6881,
        32768,
        &cfg,
    )
    .await;
    assert!(https_res.is_err());

    let _ = tracker_task.await;
    let _ = redir_task.await;
}
