//! Async `srxd` `worker.sock` client for streaming `CMD_LLM_INFER` without linking `srx-llm`.

#![cfg(unix)]

use crate::AgentError;
use srx_proto::rpc_kind::{CMD_LLM_CANCEL, CMD_LLM_INFER};
use srx_proto::{
    ClientHello, EXT_TAG_REQ_ID, EXT_TAG_TRACE_CTX, ErrorPayload, ExtTlvEntry, FRAME_HEADER_LEN,
    FrameFlags, HandshakeAuth, LlmInferChunk, LlmInferRequest, MAX_FRAME_BYTES, MAX_GRAMMAR_BYTES,
    MAX_HANDSHAKE_FRAME_BYTES, MAX_WORKER_PROMPT_BYTES, ProtoVersion, Ready, RpcEnvelope,
    ServerHandshakeReply, SocketPlane, SpanId, StreamSeqTracker, TraceId, decode_ext_tlv,
    decode_handshake_msg, decode_worker_frame, decode_worker_frame_header, encode_ext_tlv,
    encode_handshake_msg, encode_worker_frame,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{mpsc, oneshot};

#[derive(Debug, Clone)]
struct OutboundFrame {
    flags: FrameFlags,
    env: RpcEnvelope,
}

/// Resolves the default `srxd` `worker.sock` path using the same rules as `srxd`.
pub fn default_worker_sock() -> PathBuf {
    let state_dir = if let Some(xdg) = std::env::var_os("XDG_STATE_HOME").filter(|v| !v.is_empty())
    {
        PathBuf::from(xdg).join("srx/daemon")
    } else if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        PathBuf::from(home).join(".local/state/srx/daemon")
    } else {
        std::env::temp_dir().join("srx-daemon")
    };
    state_dir.join("worker.sock")
}

type PendingStreams = Arc<Mutex<HashMap<u64, mpsc::Sender<Result<LlmInferChunk, AgentError>>>>>;
type PendingOneshots = Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Vec<u8>, AgentError>>>>>;

struct OneshotGuard {
    pending: PendingOneshots,
    req_id: u64,
}

impl Drop for OneshotGuard {
    fn drop(&mut self) {
        if let Ok(mut g) = self.pending.lock() {
            g.remove(&self.req_id);
        }
    }
}

/// Multiplexed Unix-socket IPC client dispatching `CMD_LLM_INFER` streams to `srxd`.
#[derive(Clone)]
pub struct AgentIpcClient {
    out_tx: mpsc::Sender<OutboundFrame>,
    next_req_id: Arc<AtomicU64>,
    pending_streams: PendingStreams,
    pending_oneshots: PendingOneshots,
}

impl AgentIpcClient {
    /// Connects to `sock_path`, completes the 3-step `SocketPlane::Worker` handshake, and starts I/O tasks.
    pub async fn connect(sock_path: PathBuf) -> Result<Self, AgentError> {
        let stream =
            UnixStream::connect(&sock_path)
                .await
                .map_err(|e| AgentError::TransportFailed {
                    detail: format!("connect {}: {e}", sock_path.display()),
                })?;
        let (mut reader, mut writer) = stream.into_split();

        let hello = ClientHello {
            min_ver: ProtoVersion::CURRENT,
            max_ver: ProtoVersion::CURRENT,
            plane: SocketPlane::Worker,
            client_nonce: fresh_nonce(),
            client_caps: 0,
            auth: HandshakeAuth::OsPeerCredOnly,
        };
        write_handshake(&mut writer, &hello).await?;
        let reply: ServerHandshakeReply = read_handshake(&mut reader).await?;
        let negotiated = match reply {
            ServerHandshakeReply::Ok(sh) => sh.negotiated,
            ServerHandshakeReply::Reject(rej) => {
                return Err(AgentError::TransportFailed {
                    detail: format!("handshake rejected ({}): {}", rej.code, rej.detail),
                });
            }
        };
        let ready = Ready {
            negotiated,
            reconnect_mac: None,
        };
        write_handshake(&mut writer, &ready).await?;

        let (out_tx, mut out_rx) = mpsc::channel::<OutboundFrame>(64);
        let pending_streams: PendingStreams = Arc::new(Mutex::new(HashMap::new()));
        let pending_reader = Arc::clone(&pending_streams);
        let pending_oneshots: PendingOneshots = Arc::new(Mutex::new(HashMap::new()));
        let pending_oneshots_reader = Arc::clone(&pending_oneshots);

        tokio::spawn(async move {
            let mut send_seq = 0u64;
            while let Some(item) = out_rx.recv().await {
                let Ok(frame) = encode_worker_frame(item.flags, send_seq, &item.env) else {
                    break;
                };
                if writer.write_all(&frame).await.is_err() || writer.flush().await.is_err() {
                    break;
                }
                send_seq = send_seq.saturating_add(1);
            }
        });

        tokio::spawn(async move {
            let mut recv_seq = StreamSeqTracker::new();
            let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
            loop {
                if reader.read_exact(&mut hdr_buf).await.is_err() {
                    break;
                }
                let Ok(hdr) = decode_worker_frame_header(&hdr_buf) else {
                    break;
                };
                let Some(total_len) = FRAME_HEADER_LEN.checked_add(hdr.payload_len as usize) else {
                    break;
                };
                if total_len > MAX_FRAME_BYTES {
                    break;
                }
                let mut frame = vec![0u8; total_len];
                frame[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
                if reader
                    .read_exact(&mut frame[FRAME_HEADER_LEN..])
                    .await
                    .is_err()
                {
                    break;
                }
                let Ok((fhdr, env)) = decode_worker_frame(&frame, &mut recv_seq) else {
                    break;
                };
                if !fhdr.flags.contains(FrameFlags::RESPONSE)
                    && !fhdr.flags.contains(FrameFlags::ERROR)
                {
                    continue;
                }
                let Some(req_id) = extract_req_id(&env.ext_bytes) else {
                    continue;
                };
                let oneshot_tx = pending_oneshots_reader
                    .lock()
                    .ok()
                    .and_then(|mut g| g.remove(&req_id));
                if let Some(tx) = oneshot_tx {
                    if fhdr.flags.contains(FrameFlags::ERROR) {
                        let detail = serde_json::from_slice::<ErrorPayload>(&env.body_bytes)
                            .map(|e| format!("{}: {}", e.code, e.message))
                            .unwrap_or_else(|_| {
                                String::from_utf8_lossy(&env.body_bytes).into_owned()
                            });
                        let _ = tx.send(Err(AgentError::TransportFailed { detail }));
                    } else {
                        let _ = tx.send(Ok(env.body_bytes));
                    }
                    continue;
                }
                if fhdr.flags.contains(FrameFlags::ERROR) {
                    let detail = serde_json::from_slice::<ErrorPayload>(&env.body_bytes)
                        .map(|e| format!("{}: {}", e.code, e.message))
                        .unwrap_or_else(|_| String::from_utf8_lossy(&env.body_bytes).into_owned());
                    let tx_opt = pending_reader
                        .lock()
                        .ok()
                        .and_then(|mut g| g.remove(&req_id));
                    if let Some(tx) = tx_opt {
                        let _ = tx.send(Err(AgentError::TransportFailed { detail })).await;
                    }
                    continue;
                }
                let decoded =
                    serde_json::from_slice::<LlmInferChunk>(&env.body_bytes).map_err(|e| {
                        AgentError::TransportFailed {
                            detail: format!("decode LlmInferChunk: {e}"),
                        }
                    });
                let is_done = decoded.as_ref().is_ok_and(|c| c.chunk.done) || decoded.is_err();
                let tx_opt = pending_reader.lock().ok().and_then(|mut g| {
                    if is_done {
                        g.remove(&req_id)
                    } else {
                        g.get(&req_id).cloned()
                    }
                });
                if let Some(tx) = tx_opt {
                    let _ = tx.send(decoded).await;
                }
            }
            if let Ok(mut g) = pending_reader.lock() {
                for (_, tx) in g.drain() {
                    let _ = tx.try_send(Err(AgentError::TransportFailed {
                        detail: "worker socket closed".to_owned(),
                    }));
                }
            }
            if let Ok(mut g) = pending_oneshots_reader.lock() {
                for (_, tx) in g.drain() {
                    let _ = tx.send(Err(AgentError::TransportFailed {
                        detail: "worker socket closed".to_owned(),
                    }));
                }
            }
        });

        Ok(Self {
            out_tx,
            next_req_id: Arc::new(AtomicU64::new(1)),
            pending_streams,
            pending_oneshots,
        })
    }

    /// Sends `CMD_LLM_INFER` over `worker.sock` and returns a stream receiver for chunks.
    pub async fn infer_stream(
        &self,
        req: LlmInferRequest,
        trace_ctx: Option<(TraceId, SpanId)>,
    ) -> Result<mpsc::Receiver<Result<LlmInferChunk, AgentError>>, AgentError> {
        self.infer_stream_with_id(req, trace_ctx)
            .await
            .map(|(_, rx)| rx)
    }

    /// Sends `CMD_LLM_INFER` over `worker.sock` and returns `(req_id, rx)` so callers can cancel.
    pub async fn infer_stream_with_id(
        &self,
        mut req: LlmInferRequest,
        trace_ctx: Option<(TraceId, SpanId)>,
    ) -> Result<(u64, mpsc::Receiver<Result<LlmInferChunk, AgentError>>), AgentError> {
        if req.prompt.len() > MAX_WORKER_PROMPT_BYTES
            || req
                .grammar_json
                .as_ref()
                .is_some_and(|g| g.len() > MAX_GRAMMAR_BYTES)
        {
            return Err(AgentError::TransportFailed {
                detail: "prompt_too_large".to_owned(),
            });
        }
        let req_id = if req.req_id == 0 {
            self.next_req_id.fetch_add(1, Ordering::Relaxed)
        } else {
            req.req_id
        };
        req.req_id = req_id;

        let body_bytes = serde_json::to_vec(&req).map_err(|e| AgentError::TransportFailed {
            detail: format!("encode LlmInferRequest: {e}"),
        })?;
        let mut tlv_entries = vec![ExtTlvEntry {
            tag: EXT_TAG_REQ_ID,
            flags: 0,
            value: req_id.to_le_bytes().to_vec(),
        }];
        if let Some((trace_id, span_id)) = trace_ctx {
            let mut ctx = Vec::with_capacity(24);
            ctx.extend_from_slice(&trace_id.0);
            ctx.extend_from_slice(&span_id.0);
            tlv_entries.push(ExtTlvEntry {
                tag: EXT_TAG_TRACE_CTX,
                flags: 0,
                value: ctx,
            });
        }
        let ext_bytes = encode_ext_tlv(&tlv_entries).map_err(|e| AgentError::TransportFailed {
            detail: format!("encode ext tlv: {e}"),
        })?;

        let (tx, rx) = mpsc::channel(64);
        if let Ok(mut g) = self.pending_streams.lock() {
            g.insert(req_id, tx);
        }
        if self
            .out_tx
            .send(OutboundFrame {
                flags: FrameFlags::WORKER_LARGE_INLINE,
                env: RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: CMD_LLM_INFER,
                    body_bytes,
                    ext_bytes,
                },
            })
            .await
            .is_err()
        {
            if let Ok(mut g) = self.pending_streams.lock() {
                g.remove(&req_id);
            }
            return Err(AgentError::TransportFailed {
                detail: "worker socket writer closed".to_owned(),
            });
        }
        Ok((req_id, rx))
    }

    /// Sends `CMD_LLM_CANCEL` for an active inference stream started by [`Self::infer_stream_with_id`].
    pub async fn cancel_infer(&self, target_req_id: u64) -> Result<bool, AgentError> {
        let cancel_rpc_id = self.next_req_id.fetch_add(1, Ordering::Relaxed);
        let body_bytes = serde_json::to_vec(&serde_json::json!({ "req_id": target_req_id }))
            .map_err(|e| AgentError::TransportFailed {
                detail: format!("encode CMD_LLM_CANCEL: {e}"),
            })?;
        let ext_bytes = encode_ext_tlv(&[ExtTlvEntry {
            tag: EXT_TAG_REQ_ID,
            flags: 0,
            value: cancel_rpc_id.to_le_bytes().to_vec(),
        }])
        .map_err(|e| AgentError::TransportFailed {
            detail: format!("encode ext tlv: {e}"),
        })?;

        let (tx, rx) = oneshot::channel();
        {
            let mut g = self
                .pending_oneshots
                .lock()
                .map_err(|_| AgentError::TransportFailed {
                    detail: "pending oneshot map poisoned".to_owned(),
                })?;
            g.insert(cancel_rpc_id, tx);
        }
        let _guard = OneshotGuard {
            pending: Arc::clone(&self.pending_oneshots),
            req_id: cancel_rpc_id,
        };

        self.out_tx
            .send(OutboundFrame {
                flags: FrameFlags::empty(),
                env: RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: CMD_LLM_CANCEL,
                    body_bytes,
                    ext_bytes,
                },
            })
            .await
            .map_err(|_| AgentError::TransportFailed {
                detail: "worker socket writer closed".to_owned(),
            })?;

        let reply_bytes = rx.await.map_err(|_| AgentError::TransportFailed {
            detail: "worker socket closed before cancel reply".to_owned(),
        })??;
        let val: serde_json::Value =
            serde_json::from_slice(&reply_bytes).map_err(|e| AgentError::TransportFailed {
                detail: format!("decode CMD_LLM_CANCEL reply: {e}"),
            })?;
        Ok(val
            .get("cancelled")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false))
    }
}

fn extract_req_id(ext_bytes: &[u8]) -> Option<u64> {
    if ext_bytes.is_empty() {
        return None;
    }
    let entries = decode_ext_tlv(ext_bytes, &[EXT_TAG_REQ_ID]).ok()?;
    let entry = entries.into_iter().find(|e| e.tag == EXT_TAG_REQ_ID)?;
    let arr: [u8; 8] = entry.value.as_slice().try_into().ok()?;
    Some(u64::from_le_bytes(arr))
}

async fn write_handshake<T: serde::Serialize>(
    writer: &mut OwnedWriteHalf,
    msg: &T,
) -> Result<(), AgentError> {
    let bytes = encode_handshake_msg(msg).map_err(|e| AgentError::TransportFailed {
        detail: e.to_string(),
    })?;
    writer
        .write_all(&bytes)
        .await
        .map_err(|e| AgentError::TransportFailed {
            detail: e.to_string(),
        })?;
    writer
        .flush()
        .await
        .map_err(|e| AgentError::TransportFailed {
            detail: e.to_string(),
        })?;
    Ok(())
}

async fn read_handshake<T: serde::de::DeserializeOwned>(
    reader: &mut OwnedReadHalf,
) -> Result<T, AgentError> {
    let mut len_buf = [0u8; 4];
    reader
        .read_exact(&mut len_buf)
        .await
        .map_err(|e| AgentError::TransportFailed {
            detail: e.to_string(),
        })?;
    let body_len = u32::from_le_bytes(len_buf) as usize;
    if body_len > MAX_HANDSHAKE_FRAME_BYTES {
        return Err(AgentError::TransportFailed {
            detail: "handshake frame exceeds 4 KiB".to_owned(),
        });
    }
    let total = 4usize
        .checked_add(body_len)
        .ok_or_else(|| AgentError::TransportFailed {
            detail: "handshake length overflow".to_owned(),
        })?;
    let mut buf = vec![0u8; total];
    buf[..4].copy_from_slice(&len_buf);
    reader
        .read_exact(&mut buf[4..])
        .await
        .map_err(|e| AgentError::TransportFailed {
            detail: e.to_string(),
        })?;
    decode_handshake_msg(&buf).map_err(|e| AgentError::TransportFailed {
        detail: e.to_string(),
    })
}

fn fresh_nonce() -> [u8; 32] {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut out = [0u8; 32];
    for i in 0..4usize {
        let mut h = RandomState::new().build_hasher();
        h.write_usize(i);
        h.write_u32(std::process::id());
        h.write_u128(nanos);
        out[i * 8..(i + 1) * 8].copy_from_slice(&h.finish().to_le_bytes());
    }
    if out == [0u8; 32] {
        out[0] = 1;
    }
    out
}
