#![cfg(feature = "proxy")]
#![forbid(unsafe_code)]

use sha2::{Digest, Sha256};
use srx_sandbox::{
    BEP52_BLOCK_BYTES, HubDownloadPolicy, WebSeedBep52Target,
    compute_bep52_merkle_root_from_pieces, compute_bep52_piece_hash, download_verified_webseed,
};
use std::path::Path;

fn hex(b: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for byte in b {
        s.push_str(&format!("{byte:02x}"));
    }
    s
}

#[test]
fn bep52_piece_and_root_merkle_computation() {
    let block1 = vec![0x11u8; BEP52_BLOCK_BYTES];
    let block2 = vec![0x22u8; BEP52_BLOCK_BYTES];
    let mut piece = Vec::with_capacity(BEP52_BLOCK_BYTES * 2);
    piece.extend_from_slice(&block1);
    piece.extend_from_slice(&block2);

    let h1: [u8; 32] = Sha256::digest(&block1).into();
    let h2: [u8; 32] = Sha256::digest(&block2).into();
    let mut pair = Sha256::new();
    pair.update(h1);
    pair.update(h2);
    let expected_piece: [u8; 32] = pair.finalize().into();

    assert_eq!(compute_bep52_piece_hash(&piece), expected_piece);
    assert_eq!(
        compute_bep52_merkle_root_from_pieces(&[expected_piece]),
        expected_piece
    );
    assert_eq!(compute_bep52_piece_hash(&[]), [0u8; 32]);
}

#[tokio::test]
async fn webseed_rejects_mismatched_merkle_root_before_dialing() {
    let piece = vec![0x42u8; BEP52_BLOCK_BYTES];
    let ph = compute_bep52_piece_hash(&piece);
    let target = WebSeedBep52Target {
        url: "https://example.com/weights.bin".to_owned(),
        expected_bytes: piece.len() as u64,
        piece_length: BEP52_BLOCK_BYTES as u32,
        piece_hashes: vec![hex(&ph)],
        expected_merkle_root: "0".repeat(64),
    };
    let policy = HubDownloadPolicy::default();
    let res = download_verified_webseed(&target, Path::new("/tmp/never.bin"), &policy).await;
    assert!(res.is_err());
}
