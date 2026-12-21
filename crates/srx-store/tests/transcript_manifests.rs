#![forbid(unsafe_code)]

use srx_kernel::ContentDigest;
use srx_proto::TrustRank;
use srx_store::{ImportedTranscriptManifestRecord, KernelStore};
use uuid::Uuid;

#[test]
fn imported_transcript_manifests_enforce_untrusted_rank_and_secret_scrub() {
    let store = KernelStore::open_in_memory().unwrap_or_else(|e| panic!("open kernel: {e}"));
    let m1 = Uuid::now_v7();
    let m2 = Uuid::now_v7();

    let rec1 = ImportedTranscriptManifestRecord {
        manifest_id: m1,
        source_tool: "claude".to_owned(),
        cas_digest: ContentDigest([0x11; 32]),
        trust_rank: TrustRank::UntrustedExternal,
        imported_ns: 100,
    };
    let rec2 = ImportedTranscriptManifestRecord {
        manifest_id: m2,
        source_tool: "codex".to_owned(),
        cas_digest: ContentDigest([0x22; 32]),
        trust_rank: TrustRank::UntrustedExternal,
        imported_ns: 200,
    };

    assert_eq!(store.insert_imported_transcript_manifest(&rec1), Ok(true));
    // Idempotent duplicate insert returns Ok(false).
    assert_eq!(store.insert_imported_transcript_manifest(&rec1), Ok(false));
    assert_eq!(store.insert_imported_transcript_manifest(&rec2), Ok(true));

    let all = store
        .list_imported_transcript_manifests(None, 10)
        .unwrap_or_else(|e| panic!("list all: {e}"));
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].manifest_id, m2);
    assert_eq!(all[0].trust_rank, TrustRank::UntrustedExternal);

    let claude_only = store
        .list_imported_transcript_manifests(Some("claude"), 10)
        .unwrap_or_else(|e| panic!("list claude: {e}"));
    assert_eq!(claude_only.len(), 1);
    assert_eq!(claude_only[0].manifest_id, m1);

    // Higher TrustRank must be rejected fail-closed.
    let elevated = ImportedTranscriptManifestRecord {
        manifest_id: Uuid::now_v7(),
        source_tool: "claude".to_owned(),
        cas_digest: ContentDigest([0x33; 32]),
        trust_rank: TrustRank::RepoUnverified,
        imported_ns: 300,
    };
    assert!(
        store
            .insert_imported_transcript_manifest(&elevated)
            .is_err()
    );

    // Plaintext secret in source_tool must be rejected.
    let leaky = ImportedTranscriptManifestRecord {
        manifest_id: Uuid::now_v7(),
        source_tool: "sk-1234567890abcdefghijklmnop".to_owned(),
        cas_digest: ContentDigest([0x44; 32]),
        trust_rank: TrustRank::UntrustedExternal,
        imported_ns: 400,
    };
    assert!(store.insert_imported_transcript_manifest(&leaky).is_err());
}
