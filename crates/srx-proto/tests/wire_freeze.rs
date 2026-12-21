//! Wire protocol `1.0` golden frame layout, skew window, and forward-compatibility freeze tests
//! (`t-v10-schema-wire-freeze`).

use srx_proto::{
    EXT_TAG_TRACE_ID, EXT_TLV_MUST_UNDERSTAND, ExtTlvEntry, FRAME_HEADER_LEN, FRAME_HEADER_VERSION,
    FRAME_MAGIC, FrameFlags, INLINE_PAYLOAD_CAP, MAX_FRAME_BYTES, MAX_HANDSHAKE_FRAME_BYTES,
    MAX_PUSH_BOX_BYTES, PROTO_MAJOR, PROTO_MINOR, ProtoError, ProtoVersion, RpcEnvelope,
    SocketPlane, StreamSeqTracker, decode_ext_tlv, decode_frame, decode_worker_frame,
    encode_ext_tlv, encode_frame,
};

#[test]
fn wire_v1_constants_and_header_layout_frozen() {
    assert_eq!(PROTO_MAJOR, 1);
    assert_eq!(PROTO_MINOR, 0);
    assert_eq!(ProtoVersion::CURRENT, ProtoVersion { major: 1, minor: 0 });
    assert_eq!(FRAME_MAGIC, [b'S', b'R', b'X', 0x01]);
    assert_eq!(FRAME_HEADER_LEN, 28);
    assert_eq!(FRAME_HEADER_VERSION, 1);
    assert_eq!(INLINE_PAYLOAD_CAP, 64 * 1024);
    assert_eq!(MAX_HANDSHAKE_FRAME_BYTES, 4 * 1024);
    assert_eq!(MAX_FRAME_BYTES, 16 * 1024 * 1024);
    assert_eq!(MAX_PUSH_BOX_BYTES, 2_600);
}

#[test]
fn wire_v1_golden_frames_byte_exact_across_planes() {
    let ext = match encode_ext_tlv(&[ExtTlvEntry {
        tag: EXT_TAG_TRACE_ID,
        flags: 0,
        value: vec![0x42; 16],
    }]) {
        Ok(v) => v,
        Err(e) => panic!("encode_ext_tlv failed: {e}"),
    };
    let env = RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind: 0x0101,
        body_bytes: b"srx-wire-v1-golden".to_vec(),
        ext_bytes: ext,
    };

    for (plane, expected_byte) in [
        (SocketPlane::Client, 1u8),
        (SocketPlane::Worker, 2u8),
        (SocketPlane::Admin, 3u8),
    ] {
        let frame1 = match encode_frame(plane, FrameFlags::empty(), 0, &env, false) {
            Ok(b) => b,
            Err(e) => panic!("encode_frame failed: {e}"),
        };
        let frame2 = match encode_frame(plane, FrameFlags::empty(), 0, &env, false) {
            Ok(b) => b,
            Err(e) => panic!("re-encode failed: {e}"),
        };
        // Deterministic encoding must remain byte-exact.
        assert_eq!(frame1, frame2);
        assert!(frame1.len() > FRAME_HEADER_LEN);

        // Frozen 28-byte header field offsets.
        assert_eq!(&frame1[0..4], &FRAME_MAGIC);
        assert_eq!(frame1[4], FRAME_HEADER_VERSION);
        assert_eq!(frame1[5], expected_byte);
        let flags_le = u16::from_le_bytes([frame1[6], frame1[7]]);
        assert_eq!(flags_le, 0);
        let payload_len = u32::from_le_bytes([frame1[8], frame1[9], frame1[10], frame1[11]]);
        assert_eq!(payload_len as usize, frame1.len() - FRAME_HEADER_LEN);
        let seq_id = u64::from_le_bytes([
            frame1[12], frame1[13], frame1[14], frame1[15], frame1[16], frame1[17], frame1[18],
            frame1[19],
        ]);
        assert_eq!(seq_id, 0);

        let mut tracker = StreamSeqTracker::new();
        let (hdr, decoded) = match decode_frame(&frame1, false, &mut tracker) {
            Ok(res) => res,
            Err(e) => panic!("decode_frame failed: {e}"),
        };
        assert_eq!(hdr.plane, plane);
        assert_eq!(decoded, env);

        if plane == SocketPlane::Worker {
            let mut wt = StreamSeqTracker::new();
            let (_, w_env) = match decode_worker_frame(&frame1, &mut wt) {
                Ok(res) => res,
                Err(e) => panic!("decode_worker_frame failed: {e}"),
            };
            assert_eq!(w_env, env);
        }
    }
}

#[test]
fn wire_v1_deprecation_skew_windows_n1_and_n4() {
    let local = ProtoVersion { major: 1, minor: 5 };

    // Local worker/CLI N-1 rule accepts 1.4 and 1.5, rejects 1.3 and major mismatch 2.x.
    assert_eq!(
        local.negotiate_local_n1(
            ProtoVersion { major: 1, minor: 4 },
            ProtoVersion { major: 1, minor: 5 },
        ),
        Ok(ProtoVersion { major: 1, minor: 5 })
    );
    assert_eq!(
        local.negotiate_local_n1(
            ProtoVersion { major: 1, minor: 4 },
            ProtoVersion { major: 1, minor: 4 },
        ),
        Ok(ProtoVersion { major: 1, minor: 4 })
    );
    assert!(matches!(
        local.negotiate_local_n1(
            ProtoVersion { major: 1, minor: 3 },
            ProtoVersion { major: 1, minor: 3 },
        ),
        Err(ProtoError::VersionMismatch { .. })
    ));
    assert!(matches!(
        local.negotiate_local_n1(
            ProtoVersion { major: 2, minor: 0 },
            ProtoVersion { major: 2, minor: 0 },
        ),
        Err(ProtoError::VersionMismatch { .. })
    ));

    // Remote App Store / MDM N-4 rule accepts 1.1..=1.5, rejects 1.0 and major mismatch 2.x.
    assert_eq!(
        local.negotiate_compat_n4(
            ProtoVersion { major: 1, minor: 1 },
            ProtoVersion { major: 1, minor: 1 },
        ),
        Ok(ProtoVersion { major: 1, minor: 1 })
    );
    assert!(matches!(
        local.negotiate_compat_n4(
            ProtoVersion { major: 1, minor: 0 },
            ProtoVersion { major: 1, minor: 0 },
        ),
        Err(ProtoError::VersionMismatch { .. })
    ));
    assert!(matches!(
        local.negotiate_compat_n4(
            ProtoVersion { major: 2, minor: 5 },
            ProtoVersion { major: 2, minor: 5 },
        ),
        Err(ProtoError::VersionMismatch { .. })
    ));
}

#[test]
fn wire_v1_forward_compat_ext_tlv_contract() {
    let entries = vec![
        ExtTlvEntry {
            tag: EXT_TAG_TRACE_ID,
            flags: 0,
            value: vec![0x01; 16],
        },
        ExtTlvEntry {
            tag: 0xBEEF,
            flags: 0,
            value: b"ignorable".to_vec(),
        },
    ];
    let encoded = match encode_ext_tlv(&entries) {
        Ok(b) => b,
        Err(e) => panic!("encode_ext_tlv failed: {e}"),
    };
    let decoded = match decode_ext_tlv(&encoded, &[EXT_TAG_TRACE_ID]) {
        Ok(v) => v,
        Err(e) => panic!("decode_ext_tlv failed: {e}"),
    };
    assert_eq!(decoded.len(), 1);
    assert_eq!(decoded[0].tag, EXT_TAG_TRACE_ID);

    let critical = vec![ExtTlvEntry {
        tag: 0xCAFE,
        flags: EXT_TLV_MUST_UNDERSTAND,
        value: b"must".to_vec(),
    }];
    let encoded_crit = match encode_ext_tlv(&critical) {
        Ok(b) => b,
        Err(e) => panic!("encode critical failed: {e}"),
    };
    assert_eq!(
        decode_ext_tlv(&encoded_crit, &[EXT_TAG_TRACE_ID]),
        Err(ProtoError::UnsupportedExtension(0xCAFE))
    );
}
