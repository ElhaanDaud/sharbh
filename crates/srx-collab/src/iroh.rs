//! Authenticated `iroh 1.7.0` + `iroh-blobs 0.105.0` private team swarm transport (`ADR-0016`).

use crate::CollabError;
use iroh::address_lookup::memory::MemoryLookup;
use iroh::endpoint::presets;
use iroh::protocol::Router;
use iroh::{Endpoint, EndpointAddr, EndpointId};
use iroh_blobs::store::fs::FsStore;
use iroh_blobs::{ALPN, BlobsProtocol, Hash};
use srx_sandbox_sys::{apply_nocache_hint, flush_and_drop_page_cache};
use std::fs::OpenOptions;
use std::path::Path;

/// Single host `iroh` endpoint and `FsStore` wrapper for `blob-iroh` private swarms.
pub struct IrohBlobNode {
    endpoint: Endpoint,
    mem_lookup: MemoryLookup,
    router: Router,
    store: FsStore,
}

impl IrohBlobNode {
    /// Starts an isolated `iroh` endpoint (`presets::Minimal`, zero public relay/DNS leak)
    /// backed by a persistent `FsStore` at `store_dir`.
    pub async fn start(store_dir: &Path) -> Result<Self, CollabError> {
        std::fs::create_dir_all(store_dir)
            .map_err(|e| CollabError::Io(format!("create iroh store dir: {e}")))?;
        let store = FsStore::load(store_dir)
            .await
            .map_err(|e| CollabError::Storage(format!("load iroh FsStore: {e}")))?;
        let mem_lookup = MemoryLookup::new();
        let endpoint = Endpoint::builder(presets::Minimal)
            .address_lookup(mem_lookup.clone())
            .bind()
            .await
            .map_err(|e| CollabError::Transport(format!("bind iroh endpoint: {e}")))?;
        let blobs = BlobsProtocol::new(&store, None);
        let router = Router::builder(endpoint.clone())
            .accept(ALPN, blobs)
            .spawn();
        Ok(Self {
            endpoint,
            mem_lookup,
            router,
            store,
        })
    }

    /// Returns this node's authenticated Ed25519 `EndpointId`.
    pub fn endpoint_id(&self) -> EndpointId {
        self.endpoint.id()
    }

    /// Returns this node's reachable `EndpointAddr` for direct room `HaveBlob` exchange.
    pub fn endpoint_addr(&self) -> EndpointAddr {
        self.endpoint.addr()
    }

    /// Imports a local regular file into `FsStore` and returns its 32-byte `BLAKE3` hash.
    pub async fn import_file(&self, path: &Path) -> Result<[u8; 32], CollabError> {
        let tag = self
            .store
            .blobs()
            .add_path(path)
            .await
            .map_err(|e| CollabError::Io(format!("iroh import_file: {e}")))?;
        Ok(*tag.hash.as_bytes())
    }

    /// Registers a room-authenticated peer address, downloads `hash` over QUIC, exports it
    /// to flat `staging_slot`, and applies OS page-cache bypass hints.
    pub async fn fetch_to_staging_slot(
        &self,
        hash: [u8; 32],
        remote: EndpointAddr,
        staging_slot: &Path,
    ) -> Result<u64, CollabError> {
        let remote_id = remote.id;
        self.mem_lookup.add_endpoint_info(remote);
        self.store
            .downloader(&self.endpoint)
            .download(Hash::from_bytes(hash), vec![remote_id])
            .await
            .map_err(|e| CollabError::Transport(format!("iroh download: {e}")))?;

        if let Some(parent) = staging_slot.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| CollabError::Io(format!("create staging parent: {e}")))?;
        }
        let bytes_written = self
            .store
            .blobs()
            .export(Hash::from_bytes(hash), staging_slot)
            .await
            .map_err(|e| CollabError::Io(format!("iroh export staging slot: {e}")))?;

        if let Ok(file) = OpenOptions::new().read(true).open(staging_slot) {
            let _ = apply_nocache_hint(&file);
            let _ = flush_and_drop_page_cache(&file, 0, bytes_written);
        }
        Ok(bytes_written)
    }

    /// Shuts down router, store, and endpoint cleanly.
    pub async fn shutdown(self) -> Result<(), CollabError> {
        let _ = self.router.shutdown().await;
        let _ = self.store.shutdown().await;
        self.endpoint.close().await;
        Ok(())
    }
}
