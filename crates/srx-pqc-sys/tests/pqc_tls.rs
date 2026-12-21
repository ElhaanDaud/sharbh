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
