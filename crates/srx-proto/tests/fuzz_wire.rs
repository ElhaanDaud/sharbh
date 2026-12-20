//! Property-based wire frame, TLV, and OSC sequence fuzzing (`DEF-001`).

use proptest::prelude::*;
use srx_proto::{
    EXT_TLV_MUST_UNDERSTAND, ExtTlvEntry, FRAME_HEADER_LEN, FrameFlags, Osc133Marker, Osc7501State,
    OscEvent, ProtoError, ProtoVersion, RpcEnvelope, SocketPlane, StreamSeqTracker, decode_ext_tlv,
    decode_frame, decode_frame_header, encode_ext_tlv, encode_frame, parse_osc_sequence,
};

fn arb_plane() -> impl Strategy<Value = SocketPlane> {
    prop_oneof![
        Just(SocketPlane::Client),
        Just(SocketPlane::Worker),
        Just(SocketPlane::Admin),
    ]
}

fn arb_flags() -> impl Strategy<Value = FrameFlags> {
    (0u16..16u16).prop_map(FrameFlags::from_bits_truncate)
}

#[test]
fn osc_valid_and_security_rejected_vectors() {
    let p_a = parse_osc_sequence(b"\x1b]133;A\x07");
    assert_eq!(p_a, Ok(OscEvent::Shell133(Osc133Marker::PromptStart)));

    let p_d = parse_osc_sequence(b"\x1b]133;D;42\x1b\\");
    assert_eq!(
        p_d,
        Ok(OscEvent::Shell133(Osc133Marker::CommandEnd {
            exit_code: Some(42)
        }))
    );

    let p_agent = parse_osc_sequence(b"\x1b]7501;needs_approval;gate-1\x07");
    assert_eq!(
        p_agent,
        Ok(OscEvent::Agent7501 {
            state: Osc7501State::NeedsApproval,
            tag: Some("gate-1".into()),
        })
    );

    let p_meta = parse_osc_sequence(b"\x1b]7577;worktree=alpha-1\x07");
    assert_eq!(
        p_meta,
        Ok(OscEvent::Meta7577 {
            key: "worktree".into(),
            value: "alpha-1".into(),
        })
    );

    let p_link = parse_osc_sequence(b"\x1b]8;id=abc;https://example.com/a\x1b\\");
    assert_eq!(
        p_link,
        Ok(OscEvent::Hyperlink8 {
            id: Some("abc".into()),
            uri: "https://example.com/a".into(),
            has_bidi_controls: false,
        })
    );

    let p_srx = parse_osc_sequence(b"\x1b]8;;sharbh://v1/open\x07");
    assert!(p_srx.is_ok());

    let p_close = parse_osc_sequence(b"\x1b]8;;\x07");
    assert!(p_close.is_ok());

    // INV-SURF-24 disallowed schemes, UNC paths, and Bidi override controls.
    assert!(parse_osc_sequence(b"\x1b]8;;javascript:alert(1)\x07").is_err());
    assert!(parse_osc_sequence(b"\x1b]8;;data:text/html,hi\x07").is_err());
    assert!(parse_osc_sequence(b"\x1b]8;;smb://evil/share\x07").is_err());
    assert!(parse_osc_sequence(b"\x1b]8;;file://\\\\evil\\share\x07").is_err());
    let bidi = "\x1b]8;;https://example.com/\u{202e}txt\x07";
    assert!(parse_osc_sequence(bidi.as_bytes()).is_err());
}

#[test]
fn tlv_must_understand_and_ignorable_rules() {
    let entries = vec![
        ExtTlvEntry {
            tag: 1,
            flags: 0,
            value: b"ok".to_vec(),
        },
        ExtTlvEntry {
            tag: 99,
            flags: 0,
            value: b"skip".to_vec(),
        },
    ];
    let encoded = match encode_ext_tlv(&entries) {
        Ok(v) => v,
        Err(e) => panic!("encode_ext_tlv failed: {e}"),
    };
    let decoded = match decode_ext_tlv(&encoded, &[1]) {
        Ok(v) => v,
        Err(e) => panic!("decode_ext_tlv failed: {e}"),
    };
    assert_eq!(decoded.len(), 1);
    assert_eq!(decoded[0].tag, 1);

    let required_unknown = vec![ExtTlvEntry {
        tag: 777,
        flags: EXT_TLV_MUST_UNDERSTAND,
        value: b"req".to_vec(),
    }];
    let encoded_req = match encode_ext_tlv(&required_unknown) {
        Ok(v) => v,
        Err(e) => panic!("encode required failed: {e}"),
    };
    assert_eq!(
        decode_ext_tlv(&encoded_req, &[1]),
        Err(ProtoError::UnsupportedExtension(777))
    );
}

proptest! {
    #[test]
    fn fuzz_decode_header_never_panics(buf in prop::collection::vec(any::<u8>(), 0..512), hs in any::<bool>()) {
        let _ = decode_frame_header(&buf, hs);
    }

    #[test]
    fn fuzz_decode_frame_never_panics(buf in prop::collection::vec(any::<u8>(), 0..512), hs in any::<bool>()) {
        let mut tracker = StreamSeqTracker::new();
        let _ = decode_frame(&buf, hs, &mut tracker);
    }

    #[test]
    fn fuzz_decode_ext_tlv_never_panics(buf in prop::collection::vec(any::<u8>(), 0..256)) {
        let _ = decode_ext_tlv(&buf, &[1, 2, 3]);
    }

    #[test]
    fn fuzz_parse_osc_never_panics(buf in prop::collection::vec(any::<u8>(), 0..4200)) {
        let _ = parse_osc_sequence(&buf);
    }

    #[test]
    fn prop_frame_full_round_trip_and_bit_flip(
        plane in arb_plane(),
        flags in arb_flags(),
        kind in any::<u16>(),
        body in prop::collection::vec(any::<u8>(), 0..256),
        ext in prop::collection::vec(any::<u8>(), 0..64),
        flip_idx in 0usize..1024usize,
        flip_mask in 1u8..=255u8,
    ) {
        let env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind,
            body_bytes: body,
            ext_bytes: ext,
        };
        let encoded = match encode_frame(plane, flags, 0, &env, false) {
            Ok(b) => b,
            Err(e) => return Err(TestCaseError::fail(format!("encode failed: {e}"))),
        };
        let mut tracker = StreamSeqTracker::new();
        let (hdr, decoded) = match decode_frame(&encoded, false, &mut tracker) {
            Ok(res) => res,
            Err(e) => return Err(TestCaseError::fail(format!("decode failed: {e}"))),
        };
        prop_assert_eq!(hdr.plane, plane);
        prop_assert_eq!(hdr.flags, flags);
        prop_assert_eq!(decoded, env);

        // Single-byte corruption must always fail header or payload verification.
        let mut mutated = encoded.clone();
        let idx = flip_idx % mutated.len();
        mutated[idx] ^= flip_mask;
        let mut tracker2 = StreamSeqTracker::new();
        let res = decode_frame(&mutated, false, &mut tracker2);
        prop_assert!(res.is_err());
        if idx >= FRAME_HEADER_LEN {
            // Payload corruption must fail specifically on CRC32C mismatch.
            prop_assert_eq!(res.err(), Some(ProtoError::PayloadChecksumMismatch));
        }
    }

    #[test]
    fn prop_osc_bidi_and_disallowed_schemes_rejected(
        suffix in "[a-zA-Z0-9/_-]{0,40}",
        bidi in prop_oneof![
            Just('\u{202A}'), Just('\u{202B}'), Just('\u{202C}'),
            Just('\u{202D}'), Just('\u{202E}'),
            Just('\u{2066}'), Just('\u{2067}'), Just('\u{2068}'), Just('\u{2069}'),
        ],
    ) {
        let s = format!("\x1b]8;;https://example.com/{bidi}{suffix}\x07");
        prop_assert!(parse_osc_sequence(s.as_bytes()).is_err());
        let bad = format!("\x1b]8;;javascript:{suffix}\x07");
        prop_assert!(parse_osc_sequence(bad.as_bytes()).is_err());
    }
}
