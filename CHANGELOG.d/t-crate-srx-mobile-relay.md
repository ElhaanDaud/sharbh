# Changelog Fragment: `t-crate-srx-mobile-relay`

Author: Sarvex ☠ Jatasra
Version: 0.0.1
Status: Draft
Standard: ASD-STE100 Issue 9

## Summary

* Added canonical `v1` and `v2` push-box AAD, signing-byte, and TTL constants (`MAX_PAIRING_TTL_NS`, `MAX_PUSH_BOX_TTL_NS`, `MAX_APPROVAL_TTL_NS`, `clear_event_signing_bytes_v2`) in `crates/srx-proto/src/surfaces.rs`.
* Hardened `crates/srx-proto/src/codec.rs` (`MAX_EXT_TLV_ENTRIES = 64`, unknown flag rejection, duplicate tag rejection) and re-exported helpers across `srx-relay` and `srx-mobile`.
* Added pure-Rust constant-time RFC 7748 X25519 key agreement (`DeviceX25519Key`, `StaticX25519Key`) with `#![forbid(unsafe_code)]`, stack zeroization, and low-order point rejection in `crates/srx-mobile/src/x25519.rs`.
* Added `seal_push_box_x25519` (`v2` ephemeral X25519 + HKDF-SHA256 + ChaCha20-Poly1305), strict Ed25519 signature checks (`verify_strict`), stateful single-use challenges (`issue_challenge`, `verify_and_consume_challenge`), and `broadcast_clear_v2` with monotonic tombstone TTL and caps in `crates/srx-relay/src/push.rs`.
* Hardened `BlindMailbox` with expiry-pruned `seen_ids` and global caps (`MAX_MAILBOX_ENVELOPES`, `MAX_MAILBOX_SEEN_IDS`).
* Hardened `BridgeSession` with optional host pinning, zero-nonce rejection, TV kiosk role ceiling, and pairing hint validation (size cap, percent-encoded delimiters, secret prefixes, full `host_sig` hex check).
* Hardened `crates/srx-relay/src/sni.rs` with case-sensitive `AKIA`/`ASIA` checks (allowing `*.asia`), TLS minor version bounds, and semaphore-gated task spawning.
* Hardened `crates/srx-relay/src/gateway.rs` with write/RPC timeouts, query-token auth limited to SSE/WS, fragmented WS frame rejection, duplicate header rejection, `AuthPrincipal::ReadOnlyKiosk` enforcement, and `ticket_code` redaction in `GET /api/v1/pairs`.
* Hardened `crates/srx-mobile/src/companion.rs` with `decrypt_x25519`, `apply_signed_clear`, monotonic tombstone expiry, partial-prefix predictive echo with `echo_suppressed`, obfuscation-stripped secret scans (CSI/OSC/DCS/SOS/PM/APC and invisible codepoints), and atomic `SRXD` encrypted draft persistence.
* Hardened `crates/srx-mobile/src/security.rs` with expiry-indexed nonce/receipt maps, card field caps, and context-bound `ApprovalVerifier::authorize_receipt_verified`.
* Hardened `crates/srx-mobile/src/ffi.rs` with `postcard::take_from_bytes` trailing-byte rejection, zeroized `last_error` updates, and `Box::from_raw` zeroization in `srx_mobile_free_buf` while keeping the frozen 8-symbol C-ABI intact.
* Updated doc comments across `srx-mobile` and `srx-relay` for ASD-STE100 Issue 9 compliance.
