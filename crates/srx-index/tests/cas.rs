use proptest::prelude::*;
use srx_index::{
    CasSpanStore, CodeGraphQueryKind, CodeGraphRequest, CodemapNode, GraphCompleteness, IndexError,
    MAX_CAS_BLOB_BYTES, SearchIndex, SqliteSearchIndex,
};
use srx_onnx::OfflineEmbedder;
use srx_proto::{ContentDigest, Oid, RepoHashAlgo};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

fn open_memory_index() -> Result<SqliteSearchIndex, IndexError> {
    SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))
}

proptest! {
    #[test]
    fn cas_arbitrary_bytes_full_and_subspan_round_trip(
        (bytes, offset, len) in proptest::collection::vec(any::<u8>(), 0..=16_384)
            .prop_flat_map(|bytes| {
                let n = bytes.len();
                (Just(bytes), 0..=n, 0..=n.saturating_add(64))
            })
    ) {
        let idx = open_memory_index().map_err(|e| TestCaseError::fail(format!("open: {e}")))?;
        let digest = idx
            .put_cas_blob_sync(&bytes)
            .map_err(|e| TestCaseError::fail(format!("put: {e}")))?;
        prop_assert_eq!(digest, ContentDigest::compute(&bytes));

        // Idempotent re-put preserves digest and row count.
        let digest2 = idx
            .put_cas_blob_sync(&bytes)
            .map_err(|e| TestCaseError::fail(format!("re-put: {e}")))?;
        prop_assert_eq!(digest2, digest);
        let count = idx
            .cas_blob_count()
            .map_err(|e| TestCaseError::fail(format!("count: {e}")))?;
        prop_assert_eq!(count, 1);

        let blob_len = idx
            .cas_blob_len_sync(digest)
            .map_err(|e| TestCaseError::fail(format!("len: {e}")))?;
        prop_assert_eq!(blob_len, bytes.len() as u64);

        let full = idx
            .read_cas_span_sync(digest, 0, u32::MAX)
            .map_err(|e| TestCaseError::fail(format!("full read: {e}")))?;
        prop_assert_eq!(full.as_slice(), bytes.as_slice());

        let len_u32 = u32::try_from(len).unwrap_or(u32::MAX);
        let span = idx
            .read_cas_span_sync(digest, offset as u64, len_u32)
            .map_err(|e| TestCaseError::fail(format!("span read: {e}")))?;
        let end = offset.saturating_add(len_u32 as usize).min(bytes.len());
        prop_assert_eq!(span.as_slice(), &bytes[offset..end]);
    }

    #[test]
    fn cas_chunked_streaming_reassembly_round_trip(
        bytes in proptest::collection::vec(any::<u8>(), 1..=8_192),
        chunk_len in 1u32..=1_024u32,
    ) {
        let idx = open_memory_index().map_err(|e| TestCaseError::fail(format!("open: {e}")))?;
        let digest = idx
            .put_cas_blob_sync(&bytes)
            .map_err(|e| TestCaseError::fail(format!("put: {e}")))?;
        let total_len = idx
            .cas_blob_len_sync(digest)
            .map_err(|e| TestCaseError::fail(format!("len: {e}")))?;
        prop_assert_eq!(total_len, bytes.len() as u64);

        let mut reassembled = Vec::with_capacity(bytes.len());
        let mut offset = 0u64;
        while offset < total_len {
            let chunk = idx
                .read_cas_span_sync(digest, offset, chunk_len)
                .map_err(|e| TestCaseError::fail(format!("chunk read @{offset}: {e}")))?;
            prop_assert!(!chunk.is_empty());
            offset = offset.saturating_add(chunk.len() as u64);
            reassembled.extend_from_slice(&chunk);
        }
        prop_assert_eq!(offset, total_len);
        prop_assert_eq!(reassembled, bytes);
    }

    #[test]
    fn cas_utf8_multibyte_raw_byte_exactness(
        (text, offset, len) in ".{0,4096}".prop_flat_map(|s| {
            let n = s.len();
            (Just(s), 0..=n, 0..=n.saturating_add(16))
        })
    ) {
        let raw = text.as_bytes();
        let idx = open_memory_index().map_err(|e| TestCaseError::fail(format!("open: {e}")))?;
        let digest = idx
            .put_cas_blob_sync(raw)
            .map_err(|e| TestCaseError::fail(format!("put: {e}")))?;
        let len_u32 = u32::try_from(len).unwrap_or(u32::MAX);
        // Arbitrary byte offsets (including mid-codepoint) must return exact raw bytes.
        let span = idx
            .read_cas_span_sync(digest, offset as u64, len_u32)
            .map_err(|e| TestCaseError::fail(format!("span read: {e}")))?;
        let end = offset.saturating_add(len_u32 as usize).min(raw.len());
        prop_assert_eq!(span.as_slice(), &raw[offset..end]);
    }
}

#[tokio::test]
async fn cas_async_trait_4mib_boundary_and_oversize_rejection() {
    let idx = open_memory_index().unwrap_or_else(|e| panic!("open: {e}"));

    // Empty blob boundary checks.
    let empty_digest = idx
        .put_cas_blob(b"")
        .await
        .unwrap_or_else(|e| panic!("put empty: {e}"));
    assert_eq!(
        idx.cas_blob_len(empty_digest)
            .await
            .unwrap_or_else(|e| panic!("len empty: {e}")),
        0
    );
    assert_eq!(
        idx.read_cas_span(empty_digest, 0, 0)
            .await
            .unwrap_or_else(|e| panic!("read empty 0: {e}")),
        Vec::<u8>::new()
    );
    assert_eq!(
        idx.read_cas_span(empty_digest, 0, 10)
            .await
            .unwrap_or_else(|e| panic!("read empty 10: {e}")),
        Vec::<u8>::new()
    );
    assert!(matches!(
        idx.read_cas_span(empty_digest, 1, 0).await,
        Err(IndexError::CasSpanOutOfBounds {
            offset: 1,
            blob_len: 0
        })
    ));

    // Exact MAX_CAS_BLOB_BYTES (4 MiB) payload.
    let payload: Vec<u8> = (0..MAX_CAS_BLOB_BYTES)
        .map(|i| ((i * 31 + 7) & 0xff) as u8)
        .collect();
    let max_digest = idx
        .put_cas_blob(&payload)
        .await
        .unwrap_or_else(|e| panic!("put 4mib: {e}"));
    assert_eq!(
        idx.cas_blob_len(max_digest)
            .await
            .unwrap_or_else(|e| panic!("len 4mib: {e}")),
        MAX_CAS_BLOB_BYTES as u64
    );
    let full = idx
        .read_cas_span(max_digest, 0, u32::MAX)
        .await
        .unwrap_or_else(|e| panic!("read 4mib full: {e}"));
    assert_eq!(full, payload);

    let mid_offset = MAX_CAS_BLOB_BYTES / 2;
    let mid_len = 4_096usize;
    let mid = idx
        .read_cas_span(max_digest, mid_offset as u64, mid_len as u32)
        .await
        .unwrap_or_else(|e| panic!("read 4mib mid: {e}"));
    assert_eq!(mid.as_slice(), &payload[mid_offset..mid_offset + mid_len]);

    let tail_offset = MAX_CAS_BLOB_BYTES - 128;
    let tail = idx
        .read_cas_span(max_digest, tail_offset as u64, 512)
        .await
        .unwrap_or_else(|e| panic!("read 4mib tail: {e}"));
    assert_eq!(tail.as_slice(), &payload[tail_offset..]);

    // MAX_CAS_BLOB_BYTES + 1 must fail closed.
    let oversize = vec![0xabu8; MAX_CAS_BLOB_BYTES + 1];
    assert!(matches!(
        idx.put_cas_blob(&oversize).await,
        Err(IndexError::InvalidInput(_))
    ));
}

#[tokio::test]
async fn cas_fail_closed_absent_oob_overflow_corruption_and_rebuild() {
    let idx = open_memory_index().unwrap_or_else(|e| panic!("open: {e}"));
    let unknown = ContentDigest([0x42u8; 32]);
    assert!(matches!(
        idx.read_cas_span(unknown, 0, 16).await,
        Err(IndexError::CasNotFound)
    ));
    assert!(matches!(
        idx.cas_blob_len(unknown).await,
        Err(IndexError::CasNotFound)
    ));

    let sample = b"sharbh-lossless-cas-payload";
    let digest = idx
        .put_cas_blob(sample)
        .await
        .unwrap_or_else(|e| panic!("put sample: {e}"));
    let blob_len = sample.len() as u64;

    assert!(matches!(
        idx.read_cas_span(digest, blob_len + 1, 0).await,
        Err(IndexError::CasSpanOutOfBounds {
            offset,
            blob_len: actual
        }) if offset == blob_len + 1 && actual == blob_len
    ));
    assert!(matches!(
        idx.read_cas_span(digest, u64::MAX, 1).await,
        Err(IndexError::CasSpanOutOfBounds {
            offset: u64::MAX,
            blob_len: actual
        }) if actual == blob_len
    ));
    assert_eq!(
        idx.read_cas_span(digest, blob_len, 0)
            .await
            .unwrap_or_else(|e| panic!("read at end len 0: {e}")),
        Vec::<u8>::new()
    );
    assert_eq!(
        idx.read_cas_span(digest, blob_len, u32::MAX)
            .await
            .unwrap_or_else(|e| panic!("read at end len max: {e}")),
        Vec::<u8>::new()
    );

    // Tampered payload fails integrity verification.
    let mut tampered = sample.to_vec();
    tampered[0] ^= 0x01;
    idx.corrupt_cas_blob_for_test(digest, &tampered)
        .unwrap_or_else(|e| panic!("corrupt blob: {e}"));
    assert!(matches!(
        idx.read_cas_span(digest, 0, sample.len() as u32).await,
        Err(IndexError::CasIntegrityMismatch)
    ));

    // rebuild_all() clears cas_blobs cleanly.
    idx.rebuild_all()
        .await
        .unwrap_or_else(|e| panic!("rebuild_all: {e}"));
    assert_eq!(
        idx.cas_blob_count()
            .unwrap_or_else(|e| panic!("count after rebuild: {e}")),
        0
    );
    assert!(matches!(
        idx.read_cas_span(digest, 0, 4).await,
        Err(IndexError::CasNotFound)
    ));
}

#[tokio::test]
async fn cas_on_disk_persistence_across_reopen() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-index-cas-{nanos}"));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let db_path = dir.join("srx-index.db");
    let payload: Vec<u8> = b"\x00\x01srx-cas-utf8-\xf0\x9f\xa6\x80-persist\xff".to_vec();

    let digest = {
        let idx = SqliteSearchIndex::open(&db_path, Arc::new(OfflineEmbedder::unavailable()))
            .unwrap_or_else(|e| panic!("open write db: {e}"));
        idx.put_cas_blob(&payload)
            .await
            .unwrap_or_else(|e| panic!("put persist: {e}"))
    };

    {
        let reopened = SqliteSearchIndex::open(&db_path, Arc::new(OfflineEmbedder::unavailable()))
            .unwrap_or_else(|e| panic!("reopen db: {e}"));
        let recovered = reopened
            .read_cas_span(digest, 0, u32::MAX)
            .await
            .unwrap_or_else(|e| panic!("read after reopen: {e}"));
        assert_eq!(recovered, payload);
        let mid = reopened
            .read_cas_span(digest, 2, 12)
            .await
            .unwrap_or_else(|e| panic!("read mid after reopen: {e}"));
        assert_eq!(mid.as_slice(), &payload[2..14]);
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn code_graph_cas_overflow_recovers_full_edges_via_read_cas_span() {
    let idx = open_memory_index().unwrap_or_else(|e| panic!("open: {e}"));
    let tree_oid = Oid {
        algo: RepoHashAlgo::Sha256,
        bytes: [3u8; 32],
    };
    idx.set_graph_stamp(tree_oid, GraphCompleteness::Complete)
        .unwrap_or_else(|e| panic!("set_graph_stamp: {e}"));

    for i in 0..250usize {
        idx.add_scip_edge(
            "hub::entry",
            &format!("hub::callee_{i:03}_symbol_long_name"),
            "calls",
            1.0,
        )
        .unwrap_or_else(|e| panic!("add edge {i}: {e}"));
    }

    let resp = idx
        .query_code_graph(&CodeGraphRequest {
            kind: CodeGraphQueryKind::GraphNeighbors,
            symbol: Some("hub::entry".to_owned()),
            target: None,
            max_depth: 1,
            expected_tree_oid: Some(tree_oid),
        })
        .await
        .unwrap_or_else(|e| panic!("query_code_graph: {e}"));

    assert!(resp.cas_overflow);
    assert!(resp.edges.len() < 250);
    let digest = resp
        .cas_overflow_digest
        .unwrap_or_else(|| panic!("expected cas_overflow_digest when cas_overflow is true"));
    let raw = idx
        .read_cas_span(digest, 0, u32::MAX)
        .await
        .unwrap_or_else(|e| panic!("read overflow blob: {e}"));
    let (_nodes, edges): (Vec<CodemapNode>, Vec<(String, String, String)>) =
        serde_json::from_slice(&raw)
            .unwrap_or_else(|e| panic!("deserialize overflow payload: {e}"));
    assert_eq!(edges.len(), 250);
}
