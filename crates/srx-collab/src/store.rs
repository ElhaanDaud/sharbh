//! `srx-collab.db` SQLite WAL foundation and `KernelOfflineSyncReplay` (`W-13`, `user_version = 3`).

use crate::{
    CollabError, ConflictPolicy, ContentDigest, EgressTier, IdempotencyKey, OfflineMutationKind,
    OfflineSyncReplay,
};
use rusqlite::{Connection, params};
use srx_store::{KernelStore, SyncQueueEntry, SyncQueueState, SyncQueueStore};
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const COLLAB_DB_DDL: &str = r#"
CREATE TABLE IF NOT EXISTS crdt_snapshots (
    doc_id TEXT PRIMARY KEY,
    snapshot_bytes BLOB NOT NULL,
    updated_ns INTEGER NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS cob_ops (
    op_id BLOB PRIMARY KEY CHECK (length(op_id) = 32),
    kind TEXT NOT NULL CHECK (kind IN ('Doc','Plan','Review')),
    object_id TEXT NOT NULL,
    author_pubkey BLOB NOT NULL CHECK (length(author_pubkey) = 32),
    payload_cbor BLOB NOT NULL,
    sshsig_armor TEXT NOT NULL,
    created_ns INTEGER NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS peer_identities (
    node_id BLOB PRIMARY KEY CHECK (length(node_id) = 32),
    device_label TEXT NOT NULL,
    surface TEXT NOT NULL,
    revoked INTEGER NOT NULL DEFAULT 0 CHECK (revoked IN (0, 1)),
    updated_ns INTEGER NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS mailbox_entries (
    sender_node_id BLOB NOT NULL CHECK (length(sender_node_id) = 32),
    epoch INTEGER NOT NULL,
    seq INTEGER NOT NULL,
    recipient_node_id BLOB NOT NULL CHECK (length(recipient_node_id) = 32),
    mls_ciphertext BLOB NOT NULL,
    expires_ns INTEGER NOT NULL,
    PRIMARY KEY (sender_node_id, epoch, seq)
) STRICT;
"#;

/// Single-writer `srx-collab.db` WAL database storing CRDT snapshots, COBs, peers, and mailboxes.
pub struct CollabDb {
    conn: Mutex<Connection>,
}

impl CollabDb {
    /// Opens an in-memory `srx-collab.db` store.
    pub fn open_in_memory() -> Result<Self, CollabError> {
        let conn = Connection::open_in_memory()
            .map_err(|e| CollabError::Storage(format!("open in-memory collab db: {e}")))?;
        Self::init(conn, true)
    }

    /// Opens a symlink-safe `srx-collab.db` file (`0600` on Unix).
    pub fn open(path: &Path) -> Result<Self, CollabError> {
        if let Ok(meta) = std::fs::symlink_metadata(path)
            && (meta.file_type().is_symlink() || !meta.file_type().is_file())
        {
            return Err(CollabError::Storage(format!(
                "collab db path '{}' must not be a symlink",
                path.display()
            )));
        }
        let conn = Connection::open(path)
            .map_err(|e| CollabError::Storage(format!("open collab db: {e}")))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
        Self::init(conn, false)
    }

    fn init(conn: Connection, is_memory: bool) -> Result<Self, CollabError> {
        let wal = if is_memory {
            ""
        } else {
            "PRAGMA journal_mode = WAL;\n"
        };
        conn.execute_batch(&format!(
            "{wal}PRAGMA foreign_keys = ON;\n\
             PRAGMA trusted_schema = OFF;\n\
             PRAGMA synchronous = FULL;\n\
             {COLLAB_DB_DDL}"
        ))
        .map_err(|e| CollabError::Storage(format!("init collab db: {e}")))?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, CollabError> {
        self.conn
            .lock()
            .map_err(|_| CollabError::Storage("collab db mutex poisoned".to_owned()))
    }

    /// Saves or updates a CRDT snapshot blob for `doc_id`.
    pub fn save_snapshot(
        &self,
        doc_id: &str,
        bytes: &[u8],
        updated_ns: i64,
    ) -> Result<(), CollabError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO crdt_snapshots (doc_id, snapshot_bytes, updated_ns)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(doc_id) DO UPDATE SET
                snapshot_bytes = excluded.snapshot_bytes,
                updated_ns = excluded.updated_ns",
            params![doc_id, bytes, updated_ns],
        )
        .map_err(|e| CollabError::Storage(format!("save_snapshot: {e}")))?;
        Ok(())
    }

    /// Loads the stored CRDT snapshot blob for `doc_id`.
    pub fn load_snapshot(&self, doc_id: &str) -> Result<Option<Vec<u8>>, CollabError> {
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare("SELECT snapshot_bytes FROM crdt_snapshots WHERE doc_id = ?1")
            .map_err(|e| CollabError::Storage(format!("prepare load_snapshot: {e}")))?;
        let mut rows = stmt
            .query(params![doc_id])
            .map_err(|e| CollabError::Storage(format!("query load_snapshot: {e}")))?;
        if let Some(row) = rows
            .next()
            .map_err(|e| CollabError::Storage(format!("row load_snapshot: {e}")))?
        {
            Ok(Some(row.get::<_, Vec<u8>>(0).map_err(|e| {
                CollabError::Storage(format!("get snapshot_bytes: {e}"))
            })?))
        } else {
            Ok(None)
        }
    }

    /// Persists a peer identity and revocation flag.
    pub fn upsert_peer(
        &self,
        node_id: &[u8; 32],
        device_label: &str,
        surface: &str,
        revoked: bool,
        updated_ns: i64,
    ) -> Result<(), CollabError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO peer_identities (node_id, device_label, surface, revoked, updated_ns)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(node_id) DO UPDATE SET
                device_label = excluded.device_label,
                surface = excluded.surface,
                revoked = excluded.revoked,
                updated_ns = excluded.updated_ns",
            params![
                node_id.as_slice(),
                device_label,
                surface,
                i64::from(revoked),
                updated_ns
            ],
        )
        .map_err(|e| CollabError::Storage(format!("upsert_peer: {e}")))?;
        Ok(())
    }

    /// Counts user tables in `srx-collab.db` (`4` tables expected).
    pub fn table_count(&self) -> Result<usize, CollabError> {
        let conn = self.lock()?;
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
                [],
                |r| r.get(0),
            )
            .map_err(|e| CollabError::Storage(format!("table_count: {e}")))?;
        Ok(usize::try_from(count).unwrap_or(0))
    }
}

fn now_unix_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// Live `OfflineSyncReplay` backed by `sync_queue` in `srx-kernel.db` (`user_version = 3`, `W-13`).
pub struct KernelOfflineSyncReplay<'a> {
    store: &'a KernelStore,
}

impl<'a> KernelOfflineSyncReplay<'a> {
    pub const fn new(store: &'a KernelStore) -> Self {
        Self { store }
    }
}

impl OfflineSyncReplay for KernelOfflineSyncReplay<'_> {
    fn enqueue_mutation(
        &self,
        kind: OfflineMutationKind,
        idempotency_key: &IdempotencyKey,
        payload_digest: &ContentDigest,
        policy: ConflictPolicy,
    ) -> Result<(), CollabError> {
        let entry = SyncQueueEntry {
            queue_id: Uuid::now_v7(),
            idempotency_key: *idempotency_key,
            target_kind: kind.as_str().to_owned(),
            payload_digest: *payload_digest,
            payload_json: "{}".to_owned(),
            conflict_policy: policy,
            state: SyncQueueState::Pending,
            created_ns: now_unix_ns(),
            synced_ns: None,
        };
        self.store
            .enqueue_sync_item(&entry)
            .map_err(|e| CollabError::Storage(e.to_string()))?;
        Ok(())
    }

    fn replay_pending(&self, tier: EgressTier) -> Result<u64, CollabError> {
        // Airplane-mode / AirgapLocal keeps mutations queued with zero egress.
        if tier == EgressTier::AirgapLocal {
            return Ok(0);
        }
        let pending = self
            .store
            .list_sync_items(Some(SyncQueueState::Pending), 1000)
            .map_err(|e| CollabError::Storage(e.to_string()))?;
        let now_ns = now_unix_ns();
        let mut replayed = 0u64;
        for item in pending {
            let next_state = match item.conflict_policy {
                ConflictPolicy::Ours | ConflictPolicy::Theirs | ConflictPolicy::BranchIsolate => {
                    SyncQueueState::Synced
                }
                ConflictPolicy::PromptHuman => SyncQueueState::Conflict,
            };
            if self
                .store
                .transition_sync_item(item.queue_id, next_state, now_ns)
                .map_err(|e| CollabError::Storage(e.to_string()))?
            {
                replayed += 1;
            }
        }
        Ok(replayed)
    }

    fn resolve_conflict(
        &self,
        op_id: &[u8; 32],
        policy: ConflictPolicy,
    ) -> Result<(), CollabError> {
        let id_bytes: [u8; 16] = op_id[..16]
            .try_into()
            .map_err(|_| CollabError::Storage("invalid op_id slice".to_owned()))?;
        let queue_id = Uuid::from_bytes(id_bytes);
        let next_state = match policy {
            ConflictPolicy::PromptHuman => SyncQueueState::Conflict,
            ConflictPolicy::Ours | ConflictPolicy::Theirs | ConflictPolicy::BranchIsolate => {
                SyncQueueState::Synced
            }
        };
        self.store
            .resolve_sync_item(queue_id, policy, next_state, now_unix_ns())
            .map_err(|e| CollabError::Storage(e.to_string()))?;
        Ok(())
    }
}
