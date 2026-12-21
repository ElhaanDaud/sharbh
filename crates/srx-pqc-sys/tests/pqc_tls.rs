#![cfg(feature = "rustls-provider")]

use rcgen::generate_simple_self_signed;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::{
    ClientConfig, ClientConnection, NamedGroup, ProtocolVersion, RootCertStore, ServerConfig,
    ServerConnection,
};
use srx_pqc_sys::rustls_provider::{
    X25519MLKEM768, build_pqc_tls13_client_config, pqc_ring_provider,
};
use std::io::{Read, Write};
use std::sync::Arc;

fn make_cert_and_key(
    host: &str,
) -> Result<(CertificateDer<'static>, PrivateKeyDer<'static>), String> {
    let ck = generate_simple_self_signed(vec![host.to_owned()]).map_err(|e| e.to_string())?;
    let cert_der = ck.cert.der().clone();
    let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(ck.key_pair.serialize_der()));
    Ok((cert_der, key_der))
}

fn drive_handshake(
    client: &mut ClientConnection,
    server: &mut ServerConnection,
) -> Result<usize, String> {
    let mut first_client_flight = 0usize;
    let mut c2s = Vec::new();
    let mut s2c = Vec::new();
    for step in 0..32 {
        c2s.clear();
        let _ = client
            .write_tls(&mut c2s)
            .map_err(|e| format!("client write: {e}"))?;
        if step == 0 {
            first_client_flight = c2s.len();
        }
        if !c2s.is_empty() {
            let mut slice = c2s.as_slice();
            server
                .read_tls(&mut slice)
                .map_err(|e| format!("server read: {e}"))?;
            server
                .process_new_packets()
                .map_err(|e| format!("server process: {e}"))?;
        }

        s2c.clear();
        let _ = server
            .write_tls(&mut s2c)
            .map_err(|e| format!("server write: {e}"))?;
        if !s2c.is_empty() {
            let mut slice = s2c.as_slice();
            client
                .read_tls(&mut slice)
                .map_err(|e| format!("client read: {e}"))?;
            client
                .process_new_packets()
                .map_err(|e| format!("client process: {e}"))?;
        }

        if !client.is_handshaking() && !server.is_handshaking() {
            return Ok(first_client_flight);
        }
    }
    Err("TLS handshake did not complete within 32 steps".to_owned())
}

fn exchange_app_data(
    client: &mut ClientConnection,
    server: &mut ServerConnection,
) -> Result<(), String> {
    let mut buf = Vec::new();
    client
        .writer()
        .write_all(b"sharbh-pqc-tls-client")
        .map_err(|e| e.to_string())?;
    let _ = client.write_tls(&mut buf).map_err(|e| e.to_string())?;
    server
        .read_tls(&mut buf.as_slice())
        .map_err(|e| e.to_string())?;
    server.process_new_packets().map_err(|e| e.to_string())?;
    let mut read_srv = [0u8; 21];
    server
        .reader()
        .read_exact(&mut read_srv)
        .map_err(|e| e.to_string())?;
    assert_eq!(&read_srv, b"sharbh-pqc-tls-client");

    buf.clear();
    server
        .writer()
        .write_all(b"sharbh-pqc-tls-server")
        .map_err(|e| e.to_string())?;
    let _ = server.write_tls(&mut buf).map_err(|e| e.to_string())?;
    client
        .read_tls(&mut buf.as_slice())
        .map_err(|e| e.to_string())?;
    client.process_new_packets().map_err(|e| e.to_string())?;
    let mut read_cli = [0u8; 21];
    client
        .reader()
        .read_exact(&mut read_cli)
        .map_err(|e| e.to_string())?;
    assert_eq!(&read_cli, b"sharbh-pqc-tls-server");
    Ok(())
}

#[test]
fn g17_1_rustls_x25519mlkem768_tls13_handshake_and_app_data() -> Result<(), String> {
    let (cert, key) = make_cert_and_key("pqc.srx.local")?;
    let mut roots = RootCertStore::empty();
    roots.add(cert.clone()).map_err(|e| e.to_string())?;

    let client_cfg: ClientConfig =
        build_pqc_tls13_client_config(roots).map_err(|e| e.to_string())?;
    let server_cfg = ServerConfig::builder_with_provider(Arc::new(pqc_ring_provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| e.to_string())?
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .map_err(|e| e.to_string())?;

    let sni = ServerName::try_from("pqc.srx.local").map_err(|e| e.to_string())?;
    let mut client = ClientConnection::new(Arc::new(client_cfg), sni).map_err(|e| e.to_string())?;
    let mut server = ServerConnection::new(Arc::new(server_cfg)).map_err(|e| e.to_string())?;

    let first_flight = drive_handshake(&mut client, &mut server)?;
    assert!(
        first_flight > 1216,
        "expected X25519MLKEM768 ClientHello > 1216 B, got {first_flight}"
    );
    assert_eq!(client.protocol_version(), Some(ProtocolVersion::TLSv1_3));
    assert_eq!(
        client.negotiated_key_exchange_group().map(|g| g.name()),
        Some(NamedGroup::X25519MLKEM768)
    );
    assert_eq!(
        server.negotiated_key_exchange_group().map(|g| g.name()),
        Some(NamedGroup::X25519MLKEM768)
    );

    exchange_app_data(&mut client, &mut server)
}

#[test]
fn g17_1_rustls_pqc_client_falls_back_to_classical_x25519_server() -> Result<(), String> {
    let (cert, key) = make_cert_and_key("legacy.srx.local")?;
    let mut roots = RootCertStore::empty();
    roots.add(cert.clone()).map_err(|e| e.to_string())?;

    let client_cfg = build_pqc_tls13_client_config(roots).map_err(|e| e.to_string())?;
    #[allow(deprecated)]
    let mut classical_provider = rustls::crypto::ring::default_provider();
    classical_provider.kx_groups = vec![rustls::crypto::ring::kx_group::X25519];
    let server_cfg = ServerConfig::builder_with_provider(Arc::new(classical_provider))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| e.to_string())?
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .map_err(|e| e.to_string())?;

    let sni = ServerName::try_from("legacy.srx.local").map_err(|e| e.to_string())?;
    let mut client = ClientConnection::new(Arc::new(client_cfg), sni).map_err(|e| e.to_string())?;
    let mut server = ServerConnection::new(Arc::new(server_cfg)).map_err(|e| e.to_string())?;

    let _ = drive_handshake(&mut client, &mut server)?;
    assert_eq!(
        client.negotiated_key_exchange_group().map(|g| g.name()),
        Some(NamedGroup::X25519)
    );
    exchange_app_data(&mut client, &mut server)
}

#[test]
fn g17_1_x25519mlkem768_rejects_truncated_and_invalid_shares() -> Result<(), String> {
    let active = X25519MLKEM768.start().map_err(|e| e.to_string())?;
    assert_eq!(active.pub_key().len(), 1216);
    assert!(X25519MLKEM768.start_and_complete(&[0u8; 1215]).is_err());
    assert!(X25519MLKEM768.start_and_complete(&[0xFFu8; 1216]).is_err());
    assert!(active.complete(&[0u8; 1119]).is_err());
    Ok(())
}

fn reframe_tls_handshake_records(
    wire: &[u8],
    max_record_payload: usize,
) -> Result<(Vec<u8>, usize), String> {
    if max_record_payload == 0 {
        return Err("max_record_payload must be non-zero".to_owned());
    }
    let mut out = Vec::with_capacity(wire.len() + 32);
    let mut pos = 0usize;
    let mut hs_records = 0usize;
    while pos < wire.len() {
        let header_end = pos
            .checked_add(5)
            .ok_or_else(|| "TLS header offset overflow".to_owned())?;
        if header_end > wire.len() {
            return Err("truncated TLS record header".to_owned());
        }
        let content_type = wire[pos];
        let maj = wire[pos + 1];
        let min = wire[pos + 2];
        let rec_len = usize::from(u16::from_be_bytes([wire[pos + 3], wire[pos + 4]]));
        let rec_end = header_end
            .checked_add(rec_len)
            .ok_or_else(|| "TLS record length overflow".to_owned())?;
        if rec_end > wire.len() {
            return Err("truncated TLS record payload".to_owned());
        }
        let payload = &wire[header_end..rec_end];
        if content_type == 0x16 {
            for chunk in payload.chunks(max_record_payload) {
                let chunk_len = u16::try_from(chunk.len())
                    .map_err(|_| "chunk length exceeds u16".to_owned())?
                    .to_be_bytes();
                out.extend_from_slice(&[content_type, maj, min, chunk_len[0], chunk_len[1]]);
                out.extend_from_slice(chunk);
                hs_records += 1;
            }
        } else {
            out.extend_from_slice(&wire[pos..rec_end]);
        }
        pos = rec_end;
    }
    Ok((out, hs_records))
}

fn drive_handshake_mtu(
    client: &mut ClientConnection,
    server: &mut ServerConnection,
    max_segment_bytes: usize,
    reframe_max_record_payload: Option<usize>,
) -> Result<(usize, usize, usize), String> {
    let mut first_client_flight = 0usize;
    let mut total_segments = 0usize;
    let mut first_flight_hs_records = 0usize;
    let mut c2s = Vec::new();
    let mut s2c = Vec::new();

    for step in 0..64 {
        c2s.clear();
        let _ = client
            .write_tls(&mut c2s)
            .map_err(|e| format!("client write: {e}"))?;
        if !c2s.is_empty() {
            let wire = if step == 0 {
                first_client_flight = c2s.len();
                if let Some(max_rec) = reframe_max_record_payload {
                    let (reframed, count) = reframe_tls_handshake_records(&c2s, max_rec)?;
                    first_flight_hs_records = count;
                    reframed
                } else {
                    let (_, count) = reframe_tls_handshake_records(&c2s, usize::MAX)?;
                    first_flight_hs_records = count;
                    c2s.clone()
                }
            } else {
                c2s.clone()
            };
            for seg in wire.chunks(max_segment_bytes) {
                let mut slice = seg;
                server
                    .read_tls(&mut slice)
                    .map_err(|e| format!("server read seg: {e}"))?;
                server
                    .process_new_packets()
                    .map_err(|e| format!("server process seg: {e}"))?;
                total_segments += 1;
            }
        }

        s2c.clear();
        let _ = server
            .write_tls(&mut s2c)
            .map_err(|e| format!("server write: {e}"))?;
        if !s2c.is_empty() {
            for seg in s2c.chunks(max_segment_bytes) {
                let mut slice = seg;
                client
                    .read_tls(&mut slice)
                    .map_err(|e| format!("client read seg: {e}"))?;
                client
                    .process_new_packets()
                    .map_err(|e| format!("client process seg: {e}"))?;
                total_segments += 1;
            }
        }

        if !client.is_handshaking() && !server.is_handshaking() {
            return Ok((first_client_flight, total_segments, first_flight_hs_records));
        }
    }
    Err("TLS handshake did not complete within 64 steps".to_owned())
}

fn exchange_large_app_data_mtu(
    client: &mut ClientConnection,
    server: &mut ServerConnection,
    max_segment_bytes: usize,
) -> Result<(), String> {
    let c2s_payload: Vec<u8> = (0..3600usize).map(|i| (i % 251) as u8).collect();
    let s2c_payload: Vec<u8> = (0..3600usize).map(|i| ((i * 7 + 13) % 251) as u8).collect();

    let mut wire = Vec::new();
    client
        .writer()
        .write_all(&c2s_payload)
        .map_err(|e| e.to_string())?;
    let _ = client.write_tls(&mut wire).map_err(|e| e.to_string())?;
    assert!(
        wire.len() > max_segment_bytes * 2,
        "expected >= 3 client->server segments at MSS {max_segment_bytes}, got {} bytes",
        wire.len()
    );
    let mut received_srv = Vec::new();
    for seg in wire.chunks(max_segment_bytes) {
        let mut slice = seg;
        server
            .read_tls(&mut slice)
            .map_err(|e| format!("server read app seg: {e}"))?;
        let _ = server
            .process_new_packets()
            .map_err(|e| format!("server process app seg: {e}"))?;
        let mut chunk = [0u8; 4096];
        match server.reader().read(&mut chunk) {
            Ok(n) if n > 0 => received_srv.extend_from_slice(&chunk[..n]),
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => return Err(format!("server reader error: {e}")),
        }
    }
    assert_eq!(received_srv, c2s_payload);

    wire.clear();
    server
        .writer()
        .write_all(&s2c_payload)
        .map_err(|e| e.to_string())?;
    let _ = server.write_tls(&mut wire).map_err(|e| e.to_string())?;
    assert!(
        wire.len() > max_segment_bytes * 2,
        "expected >= 3 server->client segments at MSS {max_segment_bytes}, got {} bytes",
        wire.len()
    );
    let mut received_cli = Vec::new();
    for seg in wire.chunks(max_segment_bytes) {
        let mut slice = seg;
        client
            .read_tls(&mut slice)
            .map_err(|e| format!("client read app seg: {e}"))?;
        let _ = client
            .process_new_packets()
            .map_err(|e| format!("client process app seg: {e}"))?;
        let mut chunk = [0u8; 4096];
        match client.reader().read(&mut chunk) {
            Ok(n) if n > 0 => received_cli.extend_from_slice(&chunk[..n]),
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => return Err(format!("client reader error: {e}")),
        }
    }
    assert_eq!(received_cli, s2c_payload);
    Ok(())
}

#[test]
fn g17_7_x25519mlkem768_mtu_1280_and_1500_multi_segment_and_multi_record() -> Result<(), String> {
    let cases = [
        (1220usize, None, "ipv6-1280-single-record"),
        (1448usize, None, "eth-1500-single-record"),
        (1220usize, Some(512usize), "ipv6-1280-multi-record-512"),
        (1448usize, Some(512usize), "eth-1500-multi-record-512"),
    ];

    for (mss, reframe, label) in cases {
        let (cert, key) = make_cert_and_key("pqc-mtu.srx.local")?;
        let mut roots = RootCertStore::empty();
        roots.add(cert.clone()).map_err(|e| e.to_string())?;

        let client_cfg = build_pqc_tls13_client_config(roots).map_err(|e| e.to_string())?;
        let server_cfg = ServerConfig::builder_with_provider(Arc::new(pqc_ring_provider()))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|e| e.to_string())?
            .with_no_client_auth()
            .with_single_cert(vec![cert], key)
            .map_err(|e| e.to_string())?;

        let sni = ServerName::try_from("pqc-mtu.srx.local").map_err(|e| e.to_string())?;
        let mut client =
            ClientConnection::new(Arc::new(client_cfg), sni).map_err(|e| e.to_string())?;
        let mut server = ServerConnection::new(Arc::new(server_cfg)).map_err(|e| e.to_string())?;

        let (first_flight, segments, hs_records) =
            drive_handshake_mtu(&mut client, &mut server, mss, reframe)?;
        assert!(
            first_flight > 1280,
            "{label}: expected X25519MLKEM768 ClientHello > 1280 B, got {first_flight}"
        );
        assert!(
            segments >= 4,
            "{label}: expected >= 4 MTU segments across handshake, got {segments}"
        );
        if reframe.is_some() {
            assert!(
                hs_records >= 3,
                "{label}: expected >= 3 TLS 0x16 records in ClientHello, got {hs_records}"
            );
        }
        assert_eq!(client.protocol_version(), Some(ProtocolVersion::TLSv1_3));
        assert_eq!(
            client.negotiated_key_exchange_group().map(|g| g.name()),
            Some(NamedGroup::X25519MLKEM768)
        );
        assert_eq!(
            server.negotiated_key_exchange_group().map(|g| g.name()),
            Some(NamedGroup::X25519MLKEM768)
        );

        exchange_large_app_data_mtu(&mut client, &mut server, mss)?;
    }
    Ok(())
}
