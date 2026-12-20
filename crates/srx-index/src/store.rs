//! Single-writer SQLite FTS5 + vector RRF store (`srx-index.db`, `specs/agent.md` §3.1).

use crate::types::{
    CODE_GRAPH_MAX_INLINE_TOKENS, CodeGraphQueryKind, CodeGraphRequest, CodeGraphResponse,
    CodemapNode, GraphCompleteness, INDEX_SCHEMA_VERSION, IndexError, RRF_K, SearchHit,
    SearchIndex, TranscriptImportRecord,
};
use async_trait::async_trait;
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use srx_index_sys::{
    SQLITE_VEC_VERSION, cosine_similarity, decode_f32_le, encode_f32_le, ensure_vec_registered,
};
use srx_onnx::{BGE_SMALL_DIM, EmbeddingProvider, OnnxError};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{Oid, RepoHashAlgo, TrustRank};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex};

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS index_meta (
    id                      INTEGER PRIMARY KEY CHECK (id = 1),
    index_schema_version    INTEGER NOT NULL,
    sqlite_vec_version      TEXT NOT NULL,
    embedding_model         TEXT NOT NULL DEFAULT 'BAAI/bge-small-en-v1.5',
    embedding_model_license TEXT NOT NULL DEFAULT 'MIT',
    embedding_dim           INTEGER NOT NULL DEFAULT 384 CHECK (embedding_dim > 0),
    merkle_root_sha256      BLOB NOT NULL CHECK (length(merkle_root_sha256) = 32),
    rebuilt_ns              INTEGER NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS doc_chunks (
    chunk_id      INTEGER PRIMARY KEY,
    file_id       TEXT NOT NULL,
    symbol_id     TEXT,
    line_start    INTEGER NOT NULL,
    line_end      INTEGER NOT NULL,
    content_hash  BLOB NOT NULL CHECK (length(content_hash) = 32),
    trust_rank    INTEGER NOT NULL CHECK (trust_rank BETWEEN 0 AND 4),
    event_ns      INTEGER NOT NULL,
    retired       INTEGER NOT NULL DEFAULT 0 CHECK (retired IN (0, 1)),
    body          TEXT NOT NULL
) STRICT;

CREATE VIRTUAL TABLE IF NOT EXISTS doc_fts USING fts5(
    file_id,
    symbol_id,
    body,
    content='doc_chunks',
    content_rowid='chunk_id',
    tokenize='porter unicode61'
);

CREATE TRIGGER IF NOT EXISTS doc_chunks_ai AFTER INSERT ON doc_chunks BEGIN
    INSERT INTO doc_fts(rowid, file_id, symbol_id, body)
    VALUES (new.chunk_id, new.file_id, new.symbol_id, new.body);
END;

CREATE TRIGGER IF NOT EXISTS doc_chunks_ad AFTER DELETE ON doc_chunks BEGIN
    INSERT INTO doc_fts(doc_fts, rowid, file_id, symbol_id, body)
    VALUES ('delete', old.chunk_id, old.file_id, old.symbol_id, old.body);
END;

CREATE TRIGGER IF NOT EXISTS doc_chunks_au AFTER UPDATE ON doc_chunks BEGIN
    INSERT INTO doc_fts(doc_fts, rowid, file_id, symbol_id, body)
    VALUES ('delete', old.chunk_id, old.file_id, old.symbol_id, old.body);
    INSERT INTO doc_fts(rowid, file_id, symbol_id, body)
    VALUES (new.chunk_id, new.file_id, new.symbol_id, new.body);
END;

CREATE TABLE IF NOT EXISTS doc_vec_store (
    chunk_id  INTEGER PRIMARY KEY REFERENCES doc_chunks(chunk_id) ON DELETE CASCADE,
    embedding BLOB NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS scip_edges (
    from_symbol TEXT NOT NULL,
    to_symbol   TEXT NOT NULL,
    edge_kind   TEXT NOT NULL,
    weight      REAL NOT NULL,
    PRIMARY KEY (from_symbol, to_symbol, edge_kind)
) STRICT;

CREATE TABLE IF NOT EXISTS transcript_imports (
    import_id     INTEGER PRIMARY KEY,
    source_tool   TEXT NOT NULL CHECK (length(source_tool) > 0),
    session_key   TEXT NOT NULL,
    turn_index    INTEGER NOT NULL CHECK (turn_index >= 0),
    source_digest BLOB NOT NULL CHECK (length(source_digest) = 32),
    trust_rank    INTEGER NOT NULL DEFAULT 0 CHECK (trust_rank = 0),
    scrubbed      INTEGER NOT NULL DEFAULT 1 CHECK (scrubbed = 1),
    body          TEXT NOT NULL,
    imported_ns   INTEGER NOT NULL,
    UNIQUE (source_tool, session_key, turn_index)
) STRICT;

CREATE VIRTUAL TABLE IF NOT EXISTS transcript_fts USING fts5(
    source_tool,
    session_key,
    body,
    content='transcript_imports',
    content_rowid='import_id',
    tokenize='porter unicode61'
);

CREATE TRIGGER IF NOT EXISTS transcript_imports_ai AFTER INSERT ON transcript_imports BEGIN
    INSERT INTO transcript_fts(rowid, source_tool, session_key, body)
    VALUES (new.import_id, new.source_tool, new.session_key, new.body);
END;
"#;

/// Thread-safe SQLite FTS5 + vector RRF search index (`srx-index.db`).
pub struct SqliteSearchIndex {
    conn: Mutex<Connection>,
    embedder: Arc<dyn EmbeddingProvider>,
    indexed_tree_oid: Mutex<Oid>,
    completeness: Mutex<GraphCompleteness>,
}

impl SqliteSearchIndex {
    /// Opens or creates an on-disk `srx-index.db` with WAL and foreign keys enabled.
    pub fn open(path: &Path, embedder: Arc<dyn EmbeddingProvider>) -> Result<Self, IndexError> {
        let _ = ensure_vec_registered();
        let conn = Connection::open(path).map_err(storage_err)?;
        Self::init(conn, embedder)
    }

    /// Opens an in-memory `srx-index.db` instance for tests and smoke checks.
    pub fn open_in_memory(embedder: Arc<dyn EmbeddingProvider>) -> Result<Self, IndexError> {
        let _ = ensure_vec_registered();
        let conn = Connection::open_in_memory().map_err(storage_err)?;
        Self::init(conn, embedder)
    }

    fn init(conn: Connection, embedder: Arc<dyn EmbeddingProvider>) -> Result<Self, IndexError> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;",
        )
        .map_err(storage_err)?;
        conn.execute_batch(SCHEMA_SQL).map_err(storage_err)?;
        let zero_root = [0u8; 32];
        let existing: Option<u32> = conn
            .query_row(
                "SELECT index_schema_version FROM index_meta WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_err)?;
        if existing.is_none() {
            conn.execute(
                "INSERT INTO index_meta (id, index_schema_version, sqlite_vec_version, embedding_model, embedding_model_license, embedding_dim, merkle_root_sha256, rebuilt_ns)
                 VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, 0)",
                params![
                    INDEX_SCHEMA_VERSION,
                    SQLITE_VEC_VERSION,
                    embedder.model_kind().model_id(),
                    embedder.model_kind().license(),
                    BGE_SMALL_DIM as i64,
                    &zero_root[..],
                ],
            )
            .map_err(storage_err)?;
        }
        Ok(Self {
            conn: Mutex::new(conn),
            embedder,
            indexed_tree_oid: Mutex::new(Oid {
                algo: RepoHashAlgo::Sha256,
                bytes: [0u8; 32],
            }),
            completeness: Mutex::new(GraphCompleteness::Complete),
        })
    }

    /// Updates the indexed tree OID and graph completeness stamp (`V-IDX-06`).
    pub fn set_graph_stamp(
        &self,
        tree_oid: Oid,
        completeness: GraphCompleteness,
    ) -> Result<(), IndexError> {
        *self.indexed_tree_oid.lock().map_err(|_| lock_err())? = tree_oid;
        *self.completeness.lock().map_err(|_| lock_err())? = completeness;
        Ok(())
    }

    /// Overwrites the stored schema version (used by fault tests to trigger rebuild detection).
    pub fn set_schema_version_for_test(&self, version: u32) -> Result<(), IndexError> {
        let conn = self.conn.lock().map_err(|_| lock_err())?;
        conn.execute(
            "UPDATE index_meta SET index_schema_version = ?1 WHERE id = 1",
            params![version],
        )
        .map_err(storage_err)?;
        Ok(())
    }

    /// Inserts or replaces a directed `SCIP` symbol edge used by `Codemap` and `CodeGraph`.
    pub fn add_scip_edge(
        &self,
        from_symbol: &str,
        to_symbol: &str,
        edge_kind: &str,
        weight: f32,
    ) -> Result<(), IndexError> {
        let conn = self.conn.lock().map_err(|_| lock_err())?;
        conn.execute(
            "INSERT OR REPLACE INTO scip_edges (from_symbol, to_symbol, edge_kind, weight)
             VALUES (?1, ?2, ?3, ?4)",
            params![from_symbol, to_symbol, edge_kind, weight as f64],
        )
        .map_err(storage_err)?;
        Ok(())
    }

    /// Imports an opt-in local transcript after `K-INV-12` secret checking (`W-14`).
    pub fn import_transcript(&self, rec: &TranscriptImportRecord) -> Result<(), IndexError> {
        if rec.source_tool.is_empty() {
            return Err(IndexError::InvalidInput(
                "source_tool must be non-empty".to_owned(),
            ));
        }
        let matcher = LinearSecretMatcher::default();
        if let ScrubStatus::SecretFound { .. } = matcher.scan(rec.body.as_bytes()) {
            return Err(IndexError::SecretBlocked);
        }
        let digest = sha256_bytes(rec.body.as_bytes());
        let conn = self.conn.lock().map_err(|_| lock_err())?;
        conn.execute(
            "INSERT OR REPLACE INTO transcript_imports
             (source_tool, session_key, turn_index, source_digest, trust_rank, scrubbed, body, imported_ns)
             VALUES (?1, ?2, ?3, ?4, 0, 1, ?5, ?6)",
            params![
                rec.source_tool,
                rec.session_key,
                rec.turn_index as i64,
                &digest[..],
                rec.body,
                rec.imported_ns,
            ],
        )
        .map_err(storage_err)?;
        Ok(())
    }

    /// Searches imported local transcripts via `transcript_fts`.
    pub fn search_transcripts(&self, query: &str, limit: usize) -> Result<Vec<String>, IndexError> {
        let fts_query = sanitize_fts_query(query);
        if fts_query.is_empty() {
            return Ok(Vec::new());
        }
        let conn = self.conn.lock().map_err(|_| lock_err())?;
        let mut stmt = conn
            .prepare(
                "SELECT t.body FROM transcript_fts f
                 JOIN transcript_imports t ON t.import_id = f.rowid
                 WHERE transcript_fts MATCH ?1
                 LIMIT ?2",
            )
            .map_err(storage_err)?;
        let rows = stmt
            .query_map(params![fts_query, limit as i64], |r| r.get::<_, String>(0))
            .map_err(storage_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(storage_err)?);
        }
        Ok(out)
    }

    /// Returns stored chunk and vector counts for diagnostics.
    pub fn counts(&self) -> Result<(u64, u64), IndexError> {
        let conn = self.conn.lock().map_err(|_| lock_err())?;
        let chunks: i64 = conn
            .query_row("SELECT COUNT(*) FROM doc_chunks", [], |r| r.get(0))
            .map_err(storage_err)?;
        let vecs: i64 = conn
            .query_row("SELECT COUNT(*) FROM doc_vec_store", [], |r| r.get(0))
            .map_err(storage_err)?;
        Ok((chunks.max(0) as u64, vecs.max(0) as u64))
    }
}

#[async_trait]
impl SearchIndex for SqliteSearchIndex {
    async fn index_blob(
        &self,
        key: &str,
        text: &str,
        trust_rank: TrustRank,
        event_ns: i64,
    ) -> Result<(), IndexError> {
        if key.is_empty() {
            return Err(IndexError::InvalidInput("key must be non-empty".to_owned()));
        }
        let hash = sha256_bytes(text.as_bytes());
        let line_count = text.lines().count().max(1) as u32;
        let maybe_vec = match self.embedder.embed_text(text) {
            Ok(v) => Some(encode_f32_le(&v)),
            // Gracefully degrade to FTS5-only when model weights are absent.
            Err(OnnxError::WeightsMissing { .. }) => None,
            Err(other) => {
                return Err(IndexError::Storage {
                    detail: other.to_string(),
                });
            }
        };

        let conn = self.conn.lock().map_err(|_| lock_err())?;
        conn.execute(
            "INSERT INTO doc_chunks (file_id, symbol_id, line_start, line_end, content_hash, trust_rank, event_ns, retired, body)
             VALUES (?1, NULL, 1, ?2, ?3, ?4, ?5, 0, ?6)",
            params![
                key,
                line_count as i64,
                &hash[..],
                trust_rank as u8 as i64,
                event_ns,
                text,
            ],
        )
        .map_err(storage_err)?;
        let chunk_id = conn.last_insert_rowid();
        if let Some(blob) = maybe_vec {
            conn.execute(
                "INSERT OR REPLACE INTO doc_vec_store (chunk_id, embedding) VALUES (?1, ?2)",
                params![chunk_id, blob],
            )
            .map_err(storage_err)?;
        }
        Ok(())
    }

    async fn search_rrf(
        &self,
        query: &str,
        limit: usize,
        min_score: f32,
    ) -> Result<Vec<SearchHit>, IndexError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let fts_query = sanitize_fts_query(query);
        let query_vec = match self.embedder.embed_text(query) {
            Ok(v) => Some(v),
            Err(OnnxError::WeightsMissing { .. }) => None,
            Err(_) => None,
        };

        let conn = self.conn.lock().map_err(|_| lock_err())?;
        let mut rrf_scores: BTreeMap<i64, f32> = BTreeMap::new();

        // 1. FTS5 lexical ranking.
        if !fts_query.is_empty() {
            let mut stmt = conn
                .prepare(
                    "SELECT c.chunk_id
                     FROM doc_fts f
                     JOIN doc_chunks c ON c.chunk_id = f.rowid
                     WHERE doc_fts MATCH ?1 AND c.retired = 0
                     ORDER BY bm25(doc_fts)
                     LIMIT ?2",
                )
                .map_err(storage_err)?;
            let rows = stmt
                .query_map(params![fts_query, (limit * 4) as i64], |r| {
                    r.get::<_, i64>(0)
                })
                .map_err(storage_err)?;
            for (rank, row) in rows.enumerate() {
                let id = row.map_err(storage_err)?;
                *rrf_scores.entry(id).or_insert(0.0) += 1.0_f32 / (RRF_K + rank as f32 + 1.0_f32);
            }
        }

        // 2. Vector cosine ranking when embeddings are present.
        if let Some(qvec) = query_vec {
            let mut stmt = conn
                .prepare(
                    "SELECT v.chunk_id, v.embedding
                     FROM doc_vec_store v
                     JOIN doc_chunks c ON c.chunk_id = v.chunk_id
                     WHERE c.retired = 0",
                )
                .map_err(storage_err)?;
            let rows = stmt
                .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?)))
                .map_err(storage_err)?;
            let mut scored: Vec<(i64, f32)> = Vec::new();
            for row in rows {
                let (id, blob) = row.map_err(storage_err)?;
                if let Ok(vec) = decode_f32_le(&blob)
                    && let Ok(sim) = cosine_similarity(&qvec, &vec)
                {
                    scored.push((id, sim));
                }
            }
            scored.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (rank, (id, _)) in scored.into_iter().take(limit * 4).enumerate() {
                *rrf_scores.entry(id).or_insert(0.0) += 1.0_f32 / (RRF_K + rank as f32 + 1.0_f32);
            }
        }

        let mut ranked: Vec<(i64, f32)> = rrf_scores
            .into_iter()
            .filter(|(_, s)| *s >= min_score)
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
        ranked.truncate(limit);

        let mut hits = Vec::with_capacity(ranked.len());
        for (chunk_id, rrf_score) in ranked {
            let row = conn
                .query_row(
                    "SELECT file_id, symbol_id, line_start, line_end, trust_rank, body
                     FROM doc_chunks WHERE chunk_id = ?1",
                    params![chunk_id],
                    |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, Option<String>>(1)?,
                            r.get::<_, i64>(2)?,
                            r.get::<_, i64>(3)?,
                            r.get::<_, i64>(4)?,
                            r.get::<_, String>(5)?,
                        ))
                    },
                )
                .map_err(storage_err)?;
            let snippet = truncate_snippet(&row.5, 160);
            hits.push(SearchHit {
                file_id: row.0,
                symbol_id: row.1,
                line_start: row.2.max(1) as u32,
                line_end: row.3.max(1) as u32,
                snippet,
                rrf_score,
                trust_rank: trust_rank_from_i64(row.4),
            });
        }
        Ok(hits)
    }

    async fn build_codemap(
        &self,
        root_symbol: &str,
        depth: u8,
    ) -> Result<Vec<CodemapNode>, IndexError> {
        let edges = self.load_edges()?;
        let mut adj: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut all_nodes: BTreeSet<String> = BTreeSet::new();
        for (from, to, _) in &edges {
            adj.entry(from.clone()).or_default().push(to.clone());
            all_nodes.insert(from.clone());
            all_nodes.insert(to.clone());
        }
        if !all_nodes.contains(root_symbol) {
            return Ok(Vec::new());
        }

        // BFS neighborhood bounded by depth.
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::new();
        visited.insert(root_symbol.to_owned());
        queue.push_back((root_symbol.to_owned(), 0u8));
        while let Some((node, d)) = queue.pop_front() {
            if d >= depth {
                continue;
            }
            if let Some(nexts) = adj.get(&node) {
                for nxt in nexts {
                    if visited.insert(nxt.clone()) {
                        queue.push_back((nxt.clone(), d + 1));
                    }
                }
            }
        }

        // Deterministic PageRank over the visited subgraph.
        let n = visited.len().max(1) as f32;
        let mut ranks: BTreeMap<String, f32> =
            visited.iter().map(|s| (s.clone(), 1.0_f32 / n)).collect();
        let damping = 0.85_f32;
        for _ in 0..8 {
            let mut next_ranks: BTreeMap<String, f32> = visited
                .iter()
                .map(|s| (s.clone(), (1.0_f32 - damping) / n))
                .collect();
            for src in &visited {
                let outs: Vec<&String> = adj
                    .get(src)
                    .into_iter()
                    .flatten()
                    .filter(|dst| visited.contains(*dst))
                    .collect();
                if outs.is_empty() {
                    continue;
                }
                let share = damping * ranks.get(src).copied().unwrap_or(0.0) / outs.len() as f32;
                for dst in outs {
                    if let Some(entry) = next_ranks.get_mut(dst) {
                        *entry += share;
                    }
                }
            }
            ranks = next_ranks;
        }

        let mut nodes: Vec<CodemapNode> = ranks
            .into_iter()
            .map(|(symbol_id, pagerank)| CodemapNode {
                kind: "symbol".to_owned(),
                file_id: symbol_id.clone(),
                symbol_id,
                line: 1,
                pagerank,
            })
            .collect();
        nodes.sort_by(|a, b| b.pagerank.total_cmp(&a.pagerank));
        Ok(nodes)
    }

    async fn query_code_graph(
        &self,
        req: &CodeGraphRequest,
    ) -> Result<CodeGraphResponse, IndexError> {
        let indexed_tree_oid = *self.indexed_tree_oid.lock().map_err(|_| lock_err())?;
        let base_completeness = *self.completeness.lock().map_err(|_| lock_err())?;
        let completeness = if req
            .expected_tree_oid
            .is_some_and(|exp| exp != indexed_tree_oid)
        {
            GraphCompleteness::Stale
        } else {
            base_completeness
        };

        let all_edges = self.load_edges()?;
        let mut known_symbols = BTreeSet::new();
        for (from, to, _) in &all_edges {
            known_symbols.insert(from.as_str());
            known_symbols.insert(to.as_str());
        }

        let mut reachability_unknown = false;
        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        match req.kind {
            CodeGraphQueryKind::GraphStatus => {
                // Status returns metadata only.
            }
            CodeGraphQueryKind::GraphSymbol => {
                if let Some(sym) = req.symbol.as_deref() {
                    if known_symbols.contains(sym) {
                        nodes.push(CodemapNode {
                            symbol_id: sym.to_owned(),
                            kind: "symbol".to_owned(),
                            file_id: sym.to_owned(),
                            line: 1,
                            pagerank: 1.0,
                        });
                    } else {
                        reachability_unknown = true;
                    }
                }
            }
            CodeGraphQueryKind::GraphNeighbors => {
                if let Some(sym) = req.symbol.as_deref() {
                    if !known_symbols.contains(sym) {
                        reachability_unknown = true;
                    } else {
                        for edge in &all_edges {
                            if edge.0 == sym || edge.1 == sym {
                                edges.push(edge.clone());
                            }
                        }
                    }
                }
            }
            CodeGraphQueryKind::GraphPath | CodeGraphQueryKind::GraphReachability => {
                let src = req.symbol.as_deref().unwrap_or("");
                let dst = req.target.as_deref().unwrap_or("");
                // Never claim an unindexed symbol is unreachable (V-IDX-06).
                if !known_symbols.contains(src) || !known_symbols.contains(dst) {
                    reachability_unknown = true;
                } else {
                    edges = bfs_path(&all_edges, src, dst, req.max_depth);
                }
            }
        }

        let mut est_tokens = edges
            .iter()
            .map(|(a, b, c)| (a.len() + b.len() + c.len()) / 4 + 4)
            .sum::<usize>()
            + nodes
                .iter()
                .map(|n| n.symbol_id.len() / 4 + 8)
                .sum::<usize>();
        let mut cas_overflow = false;
        if est_tokens > CODE_GRAPH_MAX_INLINE_TOKENS {
            cas_overflow = true;
            let keep = (CODE_GRAPH_MAX_INLINE_TOKENS / 12).max(1);
            edges.truncate(keep);
            nodes.truncate(keep);
            est_tokens = CODE_GRAPH_MAX_INLINE_TOKENS;
        }

        Ok(CodeGraphResponse {
            indexed_tree_oid,
            completeness,
            inline_token_estimate: est_tokens,
            cas_overflow,
            reachability_unknown,
            nodes,
            edges,
        })
    }

    async fn verify_schema_stamp(&self) -> Result<bool, IndexError> {
        let conn = self.conn.lock().map_err(|_| lock_err())?;
        let ver: Option<u32> = conn
            .query_row(
                "SELECT index_schema_version FROM index_meta WHERE id = 1",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(storage_err)?;
        Ok(ver == Some(INDEX_SCHEMA_VERSION))
    }

    async fn rebuild_all(&self) -> Result<(), IndexError> {
        let conn = self.conn.lock().map_err(|_| lock_err())?;
        conn.execute_batch(
            "DELETE FROM doc_vec_store;
             DELETE FROM doc_chunks;
             DELETE FROM scip_edges;
             DELETE FROM transcript_imports;
             UPDATE index_meta SET index_schema_version = 1, sqlite_vec_version = '0.1.7';",
        )
        .map_err(storage_err)?;
        Ok(())
    }
}

impl SqliteSearchIndex {
    fn load_edges(&self) -> Result<Vec<(String, String, String)>, IndexError> {
        let conn = self.conn.lock().map_err(|_| lock_err())?;
        let mut stmt = conn
            .prepare("SELECT from_symbol, to_symbol, edge_kind FROM scip_edges")
            .map_err(storage_err)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(storage_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(storage_err)?);
        }
        Ok(out)
    }
}

type GraphEdge = (String, String, String);

fn bfs_path(all_edges: &[GraphEdge], src: &str, dst: &str, max_depth: u8) -> Vec<GraphEdge> {
    let mut visited = BTreeSet::new();
    let mut queue: VecDeque<(String, u8, Vec<GraphEdge>)> = VecDeque::new();
    visited.insert(src.to_owned());
    queue.push_back((src.to_owned(), 0, Vec::new()));
    while let Some((cur, depth, path)) = queue.pop_front() {
        if cur == dst {
            return path;
        }
        if depth >= max_depth {
            continue;
        }
        for edge in all_edges {
            if edge.0 == cur && visited.insert(edge.1.clone()) {
                let mut next = path.clone();
                next.push(edge.clone());
                queue.push_back((edge.1.clone(), depth + 1, next));
            }
        }
    }
    Vec::new()
}

fn sanitize_fts_query(raw: &str) -> String {
    raw.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|tok| !tok.is_empty())
        .map(|tok| format!("\"{tok}\""))
        .collect::<Vec<_>>()
        .join(" OR ")
}

fn truncate_snippet(body: &str, max_chars: usize) -> String {
    let mut out: String = body.chars().take(max_chars).collect();
    if body.chars().count() > max_chars {
        out.push_str("...");
    }
    out
}

fn trust_rank_from_i64(raw: i64) -> TrustRank {
    match raw {
        1 => TrustRank::RepoUnverified,
        2 => TrustRank::ToolOutput,
        3 => TrustRank::VerifiedArtifact,
        4 => TrustRank::OperatorSigned,
        _ => TrustRank::UntrustedExternal,
    }
}

fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn storage_err(err: rusqlite::Error) -> IndexError {
    IndexError::Storage {
        detail: err.to_string(),
    }
}

fn lock_err() -> IndexError {
    IndexError::Storage {
        detail: "index mutex poisoned".to_owned(),
    }
}
