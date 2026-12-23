#![forbid(unsafe_code)]

use ed25519_dalek::SigningKey;
use srx_collab::bencode::{
    Bep52FileEntry, decode_bencode, encode_bencode, encode_bep52_torrent_v2, parse_bep52_torrent,
    validate_file_list_collisions, validate_torrent_rel_path,
};
use srx_collab::{
    BlobManifestFileRow, CollabDb, HaveBlobRateLimiter, MAX_HAVE_BLOB_PER_MIN,
    blob_manifest_signing_jcs, check_v2_peer_wire_support, encode_blob_pointer_toml,
    parse_blob_pointer_toml, sanitize_url_for_audit, sign_blob_pointer_manifest,
    verify_blob_pointer_manifest,
};
use srx_proto::{
    BLOB_POINTER_SCHEMA_VERSION, BlobArtifactKind, BlobDigestSet, BlobError, BlobHints,
    BlobPointerManifest, MIN_BLOB_PIECE_LENGTH,
};
use std::collections::BTreeMap;

fn sample_manifest() -> BlobPointerManifest {
    BlobPointerManifest {
        schema_version: BLOB_POINTER_SCHEMA_VERSION,
        name: "eval-corpus".to_owned(),
        private: true,
        total_bytes: 32_768,
        piece_length: MIN_BLOB_PIECE_LENGTH,
        file_count: 1,
        artifact_kind: BlobArtifactKind::Dataset,
        digests: BlobDigestSet {
            btmh_sha256: "a".repeat(64),
            iroh_blake3: "b".repeat(64),
            btih_sha1: None,
            file_sha256: None,
        },
        torrent_meta_blake3: Some("c".repeat(64)),
        hints: BlobHints::default(),
        sshsig: None,
    }
}

#[test]
fn bencode_rejects_bad_order_leading_zeros_and_deep_nesting() {
    assert!(decode_bencode(b"i01e").is_err());
    assert!(decode_bencode(b"i-0e").is_err());
    assert!(decode_bencode(b"d1:bi1e1:ai2ee").is_err());
    assert!(decode_bencode(b"d1:ai1e1:ai2ee").is_err());
    let mut deep = vec![b'l'; 40];
    deep.extend(vec![b'e'; 40]);
    assert!(decode_bencode(&deep).is_err());
    let ok = decode_bencode(b"d1:ai1e1:bi2ee").unwrap_or_else(|e| panic!("decode: {e}"));
    assert_eq!(encode_bencode(&ok), b"d1:ai1e1:bi2ee");
}

#[test]
fn bep52_round_trip_path_guards_and_bep47_reject() {
    let files = vec![
        Bep52FileEntry {
            rel_path: "data/train.bin".to_owned(),
            byte_len: 16_384,
            pieces_root: Some([0x11u8; 32]),
        },
        Bep52FileEntry {
            rel_path: "data/val.bin".to_owned(),
            byte_len: 16_384,
            pieces_root: Some([0x22u8; 32]),
        },
    ];
    let bytes1 = encode_bep52_torrent_v2("eval-corpus", true, 16_384, &files, &BTreeMap::new())
        .unwrap_or_else(|e| panic!("encode 1: {e}"));
    let bytes2 = encode_bep52_torrent_v2("eval-corpus", true, 16_384, &files, &BTreeMap::new())
        .unwrap_or_else(|e| panic!("encode 2: {e}"));
    assert_eq!(bytes1, bytes2);

    let parsed = parse_bep52_torrent(&bytes1).unwrap_or_else(|e| panic!("parse: {e}"));
    assert!(parsed.private);
    assert_eq!(parsed.files.len(), 2);
    assert_eq!(parsed.total_bytes, 32_768);
    assert!(parsed.btih_sha1.is_none());

    for bad in ["../escape", "/abs", "a\\b", "a:ads", "CON.txt", "trail."] {
        assert!(
            validate_torrent_rel_path(bad).is_err(),
            "expected {bad} rejected"
        );
    }
    let case_clash = vec![
        Bep52FileEntry {
            rel_path: "Readme.md".to_owned(),
            byte_len: 1,
            pieces_root: None,
        },
        Bep52FileEntry {
            rel_path: "readme.md".to_owned(),
            byte_len: 1,
            pieces_root: None,
        },
    ];
    assert!(validate_file_list_collisions(&case_clash).is_err());

    // BEP 47 symlink attribute must be rejected.
    let symlink_torrent = b"d4:infod9:file treed4:linkd0:d4:attr1:l6:lengthi4eeeee12:meta version i2e4:name4:demo12:piece lengthi16384eee";
    assert!(parse_bep52_torrent(symlink_torrent).is_err());
    let symlink_clean = b"d4:infod9:file treed4:linkd0:d4:attr1:l6:lengthi4eeeee12:meta versioni2e4:name4:demo12:piece lengthi16384eee";
    assert!(parse_bep52_torrent(symlink_clean).is_err());
}

#[test]
fn toml_pointer_jcs_sshsig_hints_and_v2_gate() {
    let mut m = sample_manifest();
    let sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let vk = sk.verifying_key();
    sign_blob_pointer_manifest(&mut m, &sk).unwrap_or_else(|e| panic!("sign: {e}"));
    let toml_s = encode_blob_pointer_toml(&m).unwrap_or_else(|e| panic!("encode toml: {e}"));
    let mut parsed = parse_blob_pointer_toml(&toml_s).unwrap_or_else(|e| panic!("parse toml: {e}"));
    assert!(verify_blob_pointer_manifest(&parsed, &[vk]).is_ok());

    // Advisory hints are excluded from SSHSIG payload.
    let jcs_before = blob_manifest_signing_jcs(&parsed).unwrap_or_else(|e| panic!("jcs: {e}"));
    parsed
        .hints
        .trackers
        .push("https://tracker.example/announce?passkey=secret".to_owned());
    let jcs_after = blob_manifest_signing_jcs(&parsed).unwrap_or_else(|e| panic!("jcs 2: {e}"));
    assert_eq!(jcs_before, jcs_after);
    assert!(verify_blob_pointer_manifest(&parsed, &[vk]).is_ok());

    // Tampering total_bytes breaks SSHSIG.
    parsed.total_bytes = 999_999;
    assert!(verify_blob_pointer_manifest(&parsed, &[vk]).is_err());

    // Reject oversized, float, and datetime TOML.
    assert!(parse_blob_pointer_toml(&"x".repeat(4097)).is_err());
    assert!(parse_blob_pointer_toml("schema_version = 1.0\n").is_err());
    assert!(parse_blob_pointer_toml("schema_version = 2026-12-23T00:00:00Z\n").is_err());

    // Pure-v2 fail-closed gate.
    assert_eq!(
        check_v2_peer_wire_support(&m, false, false, false),
        Err(BlobError::V2WirePeersUnsupported)
    );
    assert!(check_v2_peer_wire_support(&m, true, false, false).is_ok());
    assert!(check_v2_peer_wire_support(&m, false, true, false).is_ok());
}

#[test]
fn sanitize_url_collab_db_and_have_blob_rate_limit() {
    assert_eq!(
        sanitize_url_for_audit("https://user:pass@tracker.example/announce?passkey=abc&foo=1#frag"),
        "https://tracker.example/announce"
    );
    assert_eq!(
        sanitize_url_for_audit("https://tracker.example/ann?a=1&passkey=xyz"),
        "https://tracker.example/ann"
    );

    let db = CollabDb::open_in_memory().unwrap_or_else(|e| panic!("open db: {e}"));
    assert_eq!(db.table_count().unwrap_or(0), 5);
    let root = [0xAAu8; 32];
    let rows = vec![
        BlobManifestFileRow {
            manifest_root: root,
            file_idx: 0,
            rel_path: "a/one.bin".to_owned(),
            byte_len: 128,
            cas_digest: [0x11u8; 32],
            torrent_meta_blake3: Some([0x33u8; 32]),
        },
        BlobManifestFileRow {
            manifest_root: root,
            file_idx: 1,
            rel_path: "b/two.bin".to_owned(),
            byte_len: 256,
            cas_digest: [0x22u8; 32],
            torrent_meta_blake3: Some([0x33u8; 32]),
        },
    ];
    db.put_blob_manifest_files(&rows)
        .unwrap_or_else(|e| panic!("put rows: {e}"));
    let loaded = db
        .list_blob_manifest_files(&root)
        .unwrap_or_else(|e| panic!("list rows: {e}"));
    assert_eq!(loaded, rows);

    let limiter = HaveBlobRateLimiter::new();
    let peer = [0x99u8; 32];
    for i in 0..MAX_HAVE_BLOB_PER_MIN {
        assert!(
            limiter
                .check_and_record(peer, 100_000_000_000 + i as i64)
                .unwrap_or(false)
        );
    }
    assert!(
        !limiter
            .check_and_record(peer, 100_000_000_010)
            .unwrap_or(true)
    );
    assert!(
        limiter
            .check_and_record(peer, 161_000_000_000)
            .unwrap_or(false)
    );
}

#[cfg(feature = "blob-iroh")]
#[tokio::test]
async fn iroh_blob_node_transfers_file_over_loopback_quic() {
    use srx_collab::iroh::IrohBlobNode;
    let base = std::env::temp_dir().join(format!("srx-iroh-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap_or_else(|e| panic!("mkdir base: {e}"));
    let src_file = base.join("artifact.bin");
    let payload: Vec<u8> = (0..65_536u32).map(|i| (i % 251) as u8).collect();
    std::fs::write(&src_file, &payload).unwrap_or_else(|e| panic!("write src: {e}"));
    let expected_b3 = *blake3::hash(&payload).as_bytes();

    let node_a = IrohBlobNode::start(&base.join("node-a"))
        .await
        .unwrap_or_else(|e| panic!("start node_a: {e}"));
    let node_b = IrohBlobNode::start(&base.join("node-b"))
        .await
        .unwrap_or_else(|e| panic!("start node_b: {e}"));

    let hash = node_a
        .import_file(&src_file)
        .await
        .unwrap_or_else(|e| panic!("import: {e}"));
    assert_eq!(hash, expected_b3);

    let staging_slot = base.join("staging").join("0.part");
    let written = node_b
        .fetch_to_staging_slot(hash, node_a.endpoint_addr(), &staging_slot)
        .await
        .unwrap_or_else(|e| panic!("fetch: {e}"));
    assert_eq!(written, payload.len() as u64);
    let got = std::fs::read(&staging_slot).unwrap_or_else(|e| panic!("read staging: {e}"));
    assert_eq!(got, payload);

    let _ = node_b.shutdown().await;
    let _ = node_a.shutdown().await;
    let _ = std::fs::remove_dir_all(&base);
}
