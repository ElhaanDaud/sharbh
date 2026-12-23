#![forbid(unsafe_code)]

use srx_proto::{
    CapFlags, ClientHello, EXT_TAG_MESH_JOB_CTX, EXT_TLV_MUST_UNDERSTAND, ExtTlvEntry,
    HandshakeAuth, SocketPlane, decode_ext_tlv, encode_ext_tlv,
};
use srxd::{DAEMON_PROTO_VERSION, DaemonRuntime};

fn sample_hello(client_caps: u64) -> ClientHello {
    ClientHello {
        plane: SocketPlane::Client,
        min_ver: DAEMON_PROTO_VERSION,
        max_ver: DAEMON_PROTO_VERSION,
        client_caps,
        client_nonce: [0x11; 32],
        auth: HandshakeAuth::OsPeerCredOnly,
    }
}

#[test]
fn handshake_intersects_client_caps_with_daemon_supported_caps() {
    let unknown_bit = 1u64 << 60;
    let requested = CapFlags::EXT_TLV_V1.bits()
        | CapFlags::PROXIMITY_V1.bits()
        | CapFlags::COMPUTE_MESH_V1.bits()
        | unknown_bit;
    let hello = sample_hello(requested);

    let (server_hello, _ready) = DaemonRuntime::handshake(&hello)
        .unwrap_or_else(|e| panic!("handshake failed unexpectedly: {e}"));

    assert_eq!(
        server_hello.session_caps,
        requested & DaemonRuntime::DAEMON_SUPPORTED_CAPS.bits()
    );
    assert_ne!(server_hello.session_caps & CapFlags::EXT_TLV_V1.bits(), 0);
    assert_eq!(
        server_hello.session_caps & CapFlags::COMPUTE_MESH_V1.bits(),
        0
    );
    assert_eq!(server_hello.session_caps & unknown_bit, 0);
}

#[test]
fn handshake_with_caps_negotiates_compute_mesh_when_enabled() {
    let requested = CapFlags::EXT_TLV_V1.bits() | CapFlags::COMPUTE_MESH_V1.bits();
    let hello = sample_hello(requested);
    let enabled = DaemonRuntime::DAEMON_SUPPORTED_CAPS | CapFlags::COMPUTE_MESH_V1;

    let (server_hello, _ready) = DaemonRuntime::handshake_with_caps(&hello, enabled)
        .unwrap_or_else(|e| panic!("handshake_with_caps failed: {e}"));

    assert_eq!(server_hello.session_caps, requested);
}

#[test]
fn decode_ext_tlv_rejects_unknown_must_understand_and_accepts_mesh_job_ctx() {
    let known = encode_ext_tlv(&[ExtTlvEntry {
        tag: EXT_TAG_MESH_JOB_CTX,
        flags: EXT_TLV_MUST_UNDERSTAND,
        value: vec![1, 2, 3, 4],
    }])
    .unwrap_or_else(|e| panic!("encode known tlv: {e}"));

    let decoded = decode_ext_tlv(&known, &[EXT_TAG_MESH_JOB_CTX])
        .unwrap_or_else(|e| panic!("decode known tlv: {e}"));
    assert_eq!(decoded.len(), 1);
    assert_eq!(decoded[0].tag, EXT_TAG_MESH_JOB_CTX);
    assert_eq!(decoded[0].value, vec![1, 2, 3, 4]);

    let unknown = encode_ext_tlv(&[ExtTlvEntry {
        tag: 0x00FF,
        flags: EXT_TLV_MUST_UNDERSTAND,
        value: vec![9],
    }])
    .unwrap_or_else(|e| panic!("encode unknown tlv: {e}"));
    assert!(decode_ext_tlv(&unknown, &[EXT_TAG_MESH_JOB_CTX]).is_err());
}
