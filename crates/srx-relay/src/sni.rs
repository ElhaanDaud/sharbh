//! Blind-TLS TCP/443 SNI parser and static-route ciphertext forwarder (`CLB-05`).

use crate::{MAX_ALLOWED_CLIENT_HELLO_BYTES, RelayConfig, RelayError};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::RwLock;

/// Checks that an SNI hostname is valid DNS ASCII and leaks zero secret prefixes.
pub fn validate_sni_hostname(host: &str) -> Result<(), RelayError> {
    let lower = host.to_ascii_lowercase();
    if lower.is_empty() || lower.len() > 253 {
        return Err(RelayError::ConfigInvalid {
            detail: "SNI hostname length out of range".to_owned(),
        });
    }
    for prefix in ["sk-", "ghp_", "akia", "asia", "xoxb-", "bearer"] {
        if lower.contains(prefix) {
            return Err(RelayError::ConfigInvalid {
                detail: "SNI hostname contains forbidden secret pattern".to_owned(),
            });
        }
    }
    for label in lower.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err(RelayError::ConfigInvalid {
                detail: "SNI label length out of range".to_owned(),
            });
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err(RelayError::ConfigInvalid {
                detail: "SNI label cannot start or end with hyphen".to_owned(),
            });
        }
        if !label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(RelayError::ConfigInvalid {
                detail: "SNI label contains invalid character".to_owned(),
            });
        }
    }
    Ok(())
}

/// Parses the SNI `server_name` extension from a TLS `ClientHello` record without decrypting anything.
pub fn parse_client_hello_sni(buf: &[u8]) -> Result<String, RelayError> {
    if buf.len() > MAX_ALLOWED_CLIENT_HELLO_BYTES {
        return Err(RelayError::ConfigInvalid {
            detail: "ClientHello exceeds 4096-byte cap".to_owned(),
        });
    }
    if buf.len() < 5 {
        return Err(RelayError::ConfigInvalid {
            detail: "incomplete TLS record header".to_owned(),
        });
    }
    if buf[0] != 0x16 || buf[1] != 0x03 {
        return Err(RelayError::ConfigInvalid {
            detail: "expected TLS handshake record".to_owned(),
        });
    }
    let record_len = u16::from_be_bytes([buf[3], buf[4]]) as usize;
    if record_len + 5 > MAX_ALLOWED_CLIENT_HELLO_BYTES {
        return Err(RelayError::ConfigInvalid {
            detail: "TLS record length exceeds 4096-byte cap".to_owned(),
        });
    }
    if buf.len() < 5 + record_len {
        return Err(RelayError::ConfigInvalid {
            detail: "truncated TLS ClientHello record".to_owned(),
        });
    }

    let hs = &buf[5..5 + record_len];
    if hs.len() < 4 || hs[0] != 0x01 {
        return Err(RelayError::ConfigInvalid {
            detail: "expected TLS ClientHello handshake".to_owned(),
        });
    }
    let hs_len = ((hs[1] as usize) << 16) | ((hs[2] as usize) << 8) | (hs[3] as usize);
    if hs.len() < 4 + hs_len {
        return Err(RelayError::ConfigInvalid {
            detail: "truncated ClientHello body".to_owned(),
        });
    }
    let body = &hs[4..4 + hs_len];
    let mut pos = 0usize;
    // client_version (2) + random (32)
    pos = advance(body, pos, 34)?;
    // session_id
    let sid_len = read_u8(body, &mut pos)? as usize;
    pos = advance(body, pos, sid_len)?;
    // cipher_suites
    let cs_len = read_u16(body, &mut pos)? as usize;
    pos = advance(body, pos, cs_len)?;
    // compression_methods
    let comp_len = read_u8(body, &mut pos)? as usize;
    pos = advance(body, pos, comp_len)?;
    // extensions
    let ext_total = read_u16(body, &mut pos)? as usize;
    let ext_end = pos
        .checked_add(ext_total)
        .filter(|end| *end <= body.len())
        .ok_or_else(|| RelayError::ConfigInvalid {
            detail: "ClientHello extensions out of bounds".to_owned(),
        })?;

    while pos < ext_end {
        let ext_type = read_u16(body, &mut pos)?;
        let ext_len = read_u16(body, &mut pos)? as usize;
        let data_end = pos
            .checked_add(ext_len)
            .filter(|end| *end <= ext_end)
            .ok_or_else(|| RelayError::ConfigInvalid {
                detail: "TLS extension out of bounds".to_owned(),
            })?;
        if ext_type == 0x0000 {
            let mut ep = pos;
            let list_len = read_u16(body, &mut ep)? as usize;
            let list_end = ep
                .checked_add(list_len)
                .filter(|end| *end <= data_end)
                .ok_or_else(|| RelayError::ConfigInvalid {
                    detail: "SNI list out of bounds".to_owned(),
                })?;
            while ep < list_end {
                let name_type = read_u8(body, &mut ep)?;
                let name_len = read_u16(body, &mut ep)? as usize;
                let name_end = ep
                    .checked_add(name_len)
                    .filter(|end| *end <= list_end)
                    .ok_or_else(|| RelayError::ConfigInvalid {
                        detail: "SNI name out of bounds".to_owned(),
                    })?;
                if name_type == 0x00 {
                    if name_len == 0 {
                        return Err(RelayError::ConfigInvalid {
                            detail: "SNI name is empty".to_owned(),
                        });
                    }
                    let sni = std::str::from_utf8(&body[ep..name_end]).map_err(|_| {
                        RelayError::ConfigInvalid {
                            detail: "SNI name is not valid UTF-8".to_owned(),
                        }
                    })?;
                    validate_sni_hostname(sni)?;
                    return Ok(sni.to_ascii_lowercase());
                }
                ep = name_end;
            }
        }
        pos = data_end;
    }

    Err(RelayError::ConfigInvalid {
        detail: "ClientHello missing SNI extension".to_owned(),
    })
}

/// Builds a minimal synthetic TLS `ClientHello` carrying `sni` (for tests and probes).
pub fn build_test_client_hello(sni: &str) -> Vec<u8> {
    let sni_bytes = sni.as_bytes();
    let mut ext = Vec::with_capacity(9 + sni_bytes.len());
    ext.extend_from_slice(&0x0000u16.to_be_bytes());
    let ext_len = (5 + sni_bytes.len()) as u16;
    ext.extend_from_slice(&ext_len.to_be_bytes());
    let list_len = (3 + sni_bytes.len()) as u16;
    ext.extend_from_slice(&list_len.to_be_bytes());
    ext.push(0x00);
    ext.extend_from_slice(&(sni_bytes.len() as u16).to_be_bytes());
    ext.extend_from_slice(sni_bytes);

    let mut body = Vec::with_capacity(64 + ext.len());
    body.extend_from_slice(&[0x03, 0x03]); // TLS 1.2 legacy version
    body.extend_from_slice(&[0xAA; 32]); // random
    body.push(0x00); // session_id length
    body.extend_from_slice(&2u16.to_be_bytes()); // cipher_suites len
    body.extend_from_slice(&[0x13, 0x01]); // TLS_AES_128_GCM_SHA256
    body.push(0x01); // compression len
    body.push(0x00); // null compression
    body.extend_from_slice(&(ext.len() as u16).to_be_bytes());
    body.extend_from_slice(&ext);

    let hs_len = body.len();
    let mut hs = Vec::with_capacity(4 + hs_len);
    hs.push(0x01);
    hs.push(((hs_len >> 16) & 0xff) as u8);
    hs.push(((hs_len >> 8) & 0xff) as u8);
    hs.push((hs_len & 0xff) as u8);
    hs.extend_from_slice(&body);

    let mut record = Vec::with_capacity(5 + hs.len());
    record.push(0x16);
    record.extend_from_slice(&[0x03, 0x01]);
    record.extend_from_slice(&(hs.len() as u16).to_be_bytes());
    record.extend_from_slice(&hs);
    record
}

struct StreamSlotGuard {
    active: Arc<AtomicU32>,
}

impl Drop for StreamSlotGuard {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Blind-TLS SNI forwarder using a static route map (zero DNS dials, zero TLS termination).
#[derive(Clone)]
pub struct BlindTlsRelayServer {
    config: RelayConfig,
    routes: Arc<RwLock<BTreeMap<String, SocketAddr>>>,
    active_streams: Arc<AtomicU32>,
}

impl BlindTlsRelayServer {
    /// Creates a blind-TLS relay server with validated config and empty static route table.
    pub fn new(config: RelayConfig) -> Result<Self, RelayError> {
        config.validate()?;
        Ok(Self {
            config,
            routes: Arc::new(RwLock::new(BTreeMap::new())),
            active_streams: Arc::new(AtomicU32::new(0)),
        })
    }

    /// Registers one static SNI-to-socket route (zero DNS resolution on accept).
    pub async fn register_route(&self, sni: &str, target: SocketAddr) -> Result<(), RelayError> {
        validate_sni_hostname(sni)?;
        let mut guard = self.routes.write().await;
        guard.insert(sni.to_ascii_lowercase(), target);
        Ok(())
    }

    /// Accepts and forwards one inbound blind-TLS connection.
    pub async fn handle_stream(&self, mut inbound: TcpStream) -> Result<(), RelayError> {
        loop {
            let cur = self.active_streams.load(Ordering::SeqCst);
            if cur >= self.config.max_streams_per_tenant {
                return Err(RelayError::BackpressureExceeded);
            }
            if self
                .active_streams
                .compare_exchange(cur, cur + 1, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
            {
                break;
            }
        }
        let _slot = StreamSlotGuard {
            active: Arc::clone(&self.active_streams),
        };
        self.handle_stream_inner(&mut inbound).await
    }

    async fn handle_stream_inner(&self, inbound: &mut TcpStream) -> Result<(), RelayError> {
        let timeout = Duration::from_millis(self.config.handshake_timeout_ms);
        let mut buf = vec![0u8; self.config.max_client_hello_bytes];
        let mut filled = 0usize;

        let target_sni = tokio::time::timeout(timeout, async {
            while filled < 5 {
                let n = inbound
                    .read(&mut buf[filled..])
                    .await
                    .map_err(|e| RelayError::Io(e.to_string()))?;
                if n == 0 {
                    return Err(RelayError::ConfigInvalid {
                        detail: "EOF before TLS record header".to_owned(),
                    });
                }
                filled += n;
            }
            let record_len = u16::from_be_bytes([buf[3], buf[4]]) as usize;
            let needed = 5usize.saturating_add(record_len);
            if needed > self.config.max_client_hello_bytes {
                return Err(RelayError::ConfigInvalid {
                    detail: "ClientHello exceeds configured cap".to_owned(),
                });
            }
            while filled < needed {
                let n = inbound
                    .read(&mut buf[filled..needed])
                    .await
                    .map_err(|e| RelayError::Io(e.to_string()))?;
                if n == 0 {
                    return Err(RelayError::ConfigInvalid {
                        detail: "EOF inside TLS ClientHello".to_owned(),
                    });
                }
                filled += n;
            }
            parse_client_hello_sni(&buf[..needed])
        })
        .await
        .map_err(|_| RelayError::ConfigInvalid {
            detail: "ClientHello handshake timed out".to_owned(),
        })??;

        let target_addr = {
            let guard = self.routes.read().await;
            guard
                .get(&target_sni)
                .copied()
                .ok_or_else(|| RelayError::ConfigInvalid {
                    detail: format!("unknown SNI route {target_sni}"),
                })?
        };

        // Dial strictly by pre-registered SocketAddr (zero DNS dial).
        let mut outbound = tokio::time::timeout(timeout, TcpStream::connect(target_addr))
            .await
            .map_err(|_| RelayError::Io("backend connect timed out".to_owned()))?
            .map_err(|e| RelayError::Io(e.to_string()))?;
        tokio::time::timeout(timeout, outbound.write_all(&buf[..filled]))
            .await
            .map_err(|_| RelayError::Io("backend write timed out".to_owned()))?
            .map_err(|e| RelayError::Io(e.to_string()))?;
        let _ = tokio::io::copy_bidirectional(inbound, &mut outbound)
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;
        Ok(())
    }

    /// Runs the accept loop on `listener` until cancelled.
    pub async fn serve(&self, listener: TcpListener) -> Result<(), RelayError> {
        loop {
            let (stream, _) = listener
                .accept()
                .await
                .map_err(|e| RelayError::Io(e.to_string()))?;
            let server = self.clone();
            tokio::spawn(async move {
                let _ = server.handle_stream(stream).await;
            });
        }
    }
}

fn advance(buf: &[u8], pos: usize, delta: usize) -> Result<usize, RelayError> {
    pos.checked_add(delta)
        .filter(|end| *end <= buf.len())
        .ok_or_else(|| RelayError::ConfigInvalid {
            detail: "ClientHello field out of bounds".to_owned(),
        })
}

fn read_u8(buf: &[u8], pos: &mut usize) -> Result<u8, RelayError> {
    let val = *buf.get(*pos).ok_or_else(|| RelayError::ConfigInvalid {
        detail: "ClientHello truncated at u8".to_owned(),
    })?;
    *pos += 1;
    Ok(val)
}

fn read_u16(buf: &[u8], pos: &mut usize) -> Result<u16, RelayError> {
    let end = advance(buf, *pos, 2)?;
    let val = u16::from_be_bytes([buf[*pos], buf[*pos + 1]]);
    *pos = end;
    Ok(val)
}
