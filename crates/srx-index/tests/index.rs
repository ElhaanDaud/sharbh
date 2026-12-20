use srx_index::{
    CODE_GRAPH_MAX_INLINE_TOKENS, CodeGraphQueryKind, CodeGraphRequest, DEFAULT_LSP_BUDGET_BYTES,
    DefaultLspPool, GraphCompleteness, IndexError, LspPool, SearchIndex, SqliteSearchIndex,
    TranscriptImportRecord,
};
use srx_onnx::OfflineEmbedder;
use srx_proto::{Oid, RepoHashAlgo, TrustRank};
use std::sync::Arc;

#[tokio::test]
async fn fts5_fallback_when_weights_missing() {
    let idx = SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))
        .unwrap_or_else(|e| panic!("open: {e}"));
    idx.index_blob(
        "src/lib.rs",
        "zero-config fail-closed policy engine",
        TrustRank::RepoUnverified,
        10,
    )
    .await
    .unwrap_or_else(|e| panic!("index: {e}"));
    let (chunks, vecs) = idx.counts().unwrap_or_else(|e| panic!("counts: {e}"));
    assert_eq!(chunks, 1);
    assert_eq!(vecs, 0);

    let hits = idx
        .search_rrf("fail-closed policy", 5, 0.0)
        .await
        .unwrap_or_else(|e| panic!("search: {e}"));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].file_id, "src/lib.rs");
}

#[tokio::test]
async fn hybrid_rrf_codemap_codegraph_transcript_and_schema_rebuild() {
    let idx = SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::deterministic_hash384()))
        .unwrap_or_else(|e| panic!("open: {e}"));
    idx.index_blob(
        "src/alpha.rs",
        "hybrid search reciprocal rank fusion engine",
        TrustRank::RepoUnverified,
        100,
    )
    .await
    .unwrap_or_else(|e| panic!("index alpha: {e}"));
    idx.index_blob(
        "src/beta.rs",
        "terminal pty multiplexer session handle",
        TrustRank::RepoUnverified,
        101,
    )
    .await
    .unwrap_or_else(|e| panic!("index beta: {e}"));

    let (chunks, vecs) = idx.counts().unwrap_or_else(|e| panic!("counts: {e}"));
    assert_eq!(chunks, 2);
    assert_eq!(vecs, 2);

    let hits = idx
        .search_rrf("reciprocal rank fusion", 5, 0.0)
        .await
        .unwrap_or_else(|e| panic!("search: {e}"));
    assert!(!hits.is_empty());
    assert_eq!(hits[0].file_id, "src/alpha.rs");
    // Combined FTS5 rank 1 + vector rank 1 scores 2 / 61.
    assert!(hits[0].rrf_score > 0.03);

    // Codemap PageRank + V-IDX-06 CodeGraph.
    let tree_oid = Oid {
        algo: RepoHashAlgo::Sha256,
        bytes: [1u8; 32],
    };
    idx.set_graph_stamp(tree_oid, GraphCompleteness::Partial)
        .unwrap_or_else(|e| panic!("stamp: {e}"));
    idx.add_scip_edge("a::root", "b::mid", "calls", 1.0)
        .unwrap_or_else(|e| panic!("edge1: {e}"));
    idx.add_scip_edge("b::mid", "c::leaf", "calls", 1.0)
        .unwrap_or_else(|e| panic!("edge2: {e}"));

    let map = idx
        .build_codemap("a::root", 3)
        .await
        .unwrap_or_else(|e| panic!("codemap: {e}"));
    assert_eq!(map.len(), 3);

    // Unindexed symbol MUST report reachability_unknown = true (V-IDX-06).
    let unknown = idx
        .query_code_graph(&CodeGraphRequest {
            kind: CodeGraphQueryKind::GraphReachability,
            symbol: Some("a::root".to_owned()),
            target: Some("z::missing".to_owned()),
            max_depth: 4,
            expected_tree_oid: Some(tree_oid),
        })
        .await
        .unwrap_or_else(|e| panic!("cg unknown: {e}"));
    assert!(unknown.reachability_unknown);
    assert_eq!(unknown.completeness, GraphCompleteness::Partial);

    // Mismatched tree OID stamps Stale.
    let stale = idx
        .query_code_graph(&CodeGraphRequest {
            kind: CodeGraphQueryKind::GraphStatus,
            symbol: None,
            target: None,
            max_depth: 1,
            expected_tree_oid: Some(Oid {
                algo: RepoHashAlgo::Sha256,
                bytes: [9u8; 32],
            }),
        })
        .await
        .unwrap_or_else(|e| panic!("cg stale: {e}"));
    assert_eq!(stale.completeness, GraphCompleteness::Stale);

    // Large edge set enforces <= 1,500-token cap and sets cas_overflow.
    for i in 0..250 {
        idx.add_scip_edge(
            "hub::entry",
            &format!("hub::callee_{i:03}_symbol_long_name"),
            "calls",
            1.0,
        )
        .unwrap_or_else(|e| panic!("edge {i}: {e}"));
    }
    let overflow = idx
        .query_code_graph(&CodeGraphRequest {
            kind: CodeGraphQueryKind::GraphNeighbors,
            symbol: Some("hub::entry".to_owned()),
            target: None,
            max_depth: 1,
            expected_tree_oid: Some(tree_oid),
        })
        .await
        .unwrap_or_else(|e| panic!("cg overflow: {e}"));
    assert!(overflow.cas_overflow);
    assert!(overflow.inline_token_estimate <= CODE_GRAPH_MAX_INLINE_TOKENS);

    // Transcript import scrubs secrets (K-INV-12 / W-14).
    let secret_rec = TranscriptImportRecord {
        source_tool: "claude".to_owned(),
        session_key: "s1".to_owned(),
        turn_index: 0,
        body: "token=ghp_1234567890abcdef".to_owned(),
        imported_ns: 1,
    };
    assert!(matches!(
        idx.import_transcript(&secret_rec),
        Err(IndexError::SecretBlocked)
    ));
    let clean_rec = TranscriptImportRecord {
        source_tool: "claude".to_owned(),
        session_key: "s1".to_owned(),
        turn_index: 1,
        body: "resolved borrow checker lifetime issue".to_owned(),
        imported_ns: 2,
    };
    idx.import_transcript(&clean_rec)
        .unwrap_or_else(|e| panic!("import clean: {e}"));
    let found = idx
        .search_transcripts("lifetime", 5)
        .unwrap_or_else(|e| panic!("search tx: {e}"));
    assert_eq!(found.len(), 1);

    // Schema mismatch triggers rebuild detection.
    assert!(idx.verify_schema_stamp().await.unwrap_or(false));
    idx.set_schema_version_for_test(99)
        .unwrap_or_else(|e| panic!("bump ver: {e}"));
    assert!(!idx.verify_schema_stamp().await.unwrap_or(true));
    idx.rebuild_all()
        .await
        .unwrap_or_else(|e| panic!("rebuild: {e}"));
    assert!(idx.verify_schema_stamp().await.unwrap_or(false));
    let (after_chunks, after_vecs) = idx.counts().unwrap_or_else(|e| panic!("counts: {e}"));
    assert_eq!(after_chunks, 0);
    assert_eq!(after_vecs, 0);
}

#[tokio::test]
async fn lsp_pool_lru_evicts_to_budget() {
    let pool = DefaultLspPool::new(1024);
    assert_eq!(pool.budget_bytes(), DEFAULT_LSP_BUDGET_BYTES);
    pool.record_rss("rust-analyzer", "wt1", 300)
        .unwrap_or_else(|e| panic!("rss1: {e}"));
    pool.record_rss("tsserver", "wt2", 250)
        .unwrap_or_else(|e| panic!("rss2: {e}"));
    pool.touch("rust-analyzer", "wt1")
        .await
        .unwrap_or_else(|e| panic!("touch: {e}"));
    let evicted = pool
        .evict_lru_to_budget(350)
        .await
        .unwrap_or_else(|e| panic!("evict: {e}"));
    assert_eq!(evicted, 1);
    assert_eq!(pool.total_rss_bytes(), 300);
}
