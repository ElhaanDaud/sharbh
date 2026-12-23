//! Frozen 8-symbol pure `extern "C"` C-ABI for `libsrx_mobile.{a,so}` (`VER-SURF-45, 46`).

use crate::{
    ApprovalVerifier, LifecyclePhase, MobileError, MobileEvent, MobileRequest, MobileResponse,
    OfflineDraftQueue, ProtoVersion, SRX_MOBILE_ABI_VERSION,
};
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use std::collections::{BTreeMap, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use zeroize::Zeroize;

pub const SRX_MOBILE_OK: i32 = 0;
pub const SRX_MOBILE_ERR_INVALID_HANDLE: i32 = -1;
pub const SRX_MOBILE_ERR_INVALID_ARG: i32 = -2;
pub const SRX_MOBILE_ERR_DECODE: i32 = -3;
pub const SRX_MOBILE_ERR_INTERNAL: i32 = -4;
pub const SRX_MOBILE_ERR_PANIC: i32 = -5;
/// Maximum byte size of an inbound `postcard` C-ABI frame (`1 MiB`).
pub const MAX_FFI_FRAME_BYTES: usize = 1_048_576;
/// Maximum concurrent live C-ABI sessions.
pub const MAX_MOBILE_SESSIONS: usize = 256;
const MAX_PENDING_EVENTS: usize = 1_024;
const MAX_LAST_ERROR_BYTES: usize = 512;

fn sanitize_last_error(raw: String) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() && !crate::security::is_bidi_or_invisible_control(*c))
        .collect();
    let redacted = LinearSecretMatcher::new().redact(&cleaned).0;
    if redacted.len() <= MAX_LAST_ERROR_BYTES {
        redacted
    } else {
        let mut end = MAX_LAST_ERROR_BYTES;
        while end > 0 && !redacted.is_char_boundary(end) {
            end -= 1;
        }
        redacted[..end].to_owned()
    }
}

fn push_event_bounded(events: &mut VecDeque<MobileEvent>, ev: MobileEvent) {
    if events.len() >= MAX_PENDING_EVENTS {
        let _ = events.pop_front();
    }
    events.push_back(ev);
}

struct MobileSession {
    drafts: OfflineDraftQueue,
    terminal: crate::PredictiveTerminalState,
    push_decryptor: crate::PushBoxDecryptor,
    events: VecDeque<MobileEvent>,
    last_error: Option<String>,
    lifecycle: LifecyclePhase,
}

impl Drop for MobileSession {
    fn drop(&mut self) {
        if let Some(ref mut err) = self.last_error {
            err.zeroize();
        }
    }
}

impl MobileSession {
    fn new() -> Self {
        Self {
            drafts: OfflineDraftQueue::new(),
            terminal: crate::PredictiveTerminalState::default(),
            push_decryptor: crate::PushBoxDecryptor::new(),
            events: VecDeque::new(),
            last_error: None,
            lifecycle: LifecyclePhase::Foreground,
        }
    }

    fn set_last_error(&mut self, next: Option<String>) {
        if let Some(ref mut err) = self.last_error {
            err.zeroize();
        }
        self.last_error = next.map(sanitize_last_error);
    }
}

fn registry() -> &'static Mutex<BTreeMap<u64, MobileSession>> {
    static REGISTRY: OnceLock<Mutex<BTreeMap<u64, MobileSession>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn next_handle() -> u64 {
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    loop {
        let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
        if id != 0 {
            return id;
        }
    }
}

/// Transfers ownership of `data` into caller-provided output pointers.
///
/// # Safety
/// Non-null `out_ptr` and `out_len` must be valid, writable, and aligned; callers
/// must release non-empty buffers with `srx_mobile_free_buf`.
#[allow(unsafe_code)]
unsafe fn write_out_buf(data: Vec<u8>, out_ptr: *mut *mut u8, out_len: *mut usize) {
    if out_ptr.is_null() || out_len.is_null() {
        return;
    }
    if data.is_empty() {
        // SAFETY: Caller passed valid non-null output pointers.
        unsafe {
            *out_ptr = ptr::null_mut();
            *out_len = 0;
        }
        return;
    }
    let boxed = data.into_boxed_slice();
    let len = boxed.len();
    let raw = Box::into_raw(boxed) as *mut u8;
    // SAFETY: Caller passed valid non-null output pointers and frees them with srx_mobile_free_buf.
    unsafe {
        *out_ptr = raw;
        *out_len = len;
    }
}

/// Returns the frozen C-ABI version number (`1`).
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn srx_abi_version() -> u32 {
    SRX_MOBILE_ABI_VERSION
}

/// Creates a new mobile session and returns its opaque non-zero handle (`0` on error).
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn srx_mobile_create() -> u64 {
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut map) = registry().lock() else {
            return 0;
        };
        if map.len() >= MAX_MOBILE_SESSIONS {
            return 0;
        }
        let handle = loop {
            let candidate = next_handle();
            if !map.contains_key(&candidate) {
                break candidate;
            }
        };
        map.insert(handle, MobileSession::new());
        handle
    }))
    .unwrap_or(0)
}

/// Destroys the mobile session for `handle`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn srx_mobile_destroy(handle: u64) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        if handle == 0 {
            return SRX_MOBILE_ERR_INVALID_HANDLE;
        }
        let Ok(mut map) = registry().lock() else {
            return SRX_MOBILE_ERR_INTERNAL;
        };
        if map.remove(&handle).is_some() {
            SRX_MOBILE_OK
        } else {
            SRX_MOBILE_ERR_INVALID_HANDLE
        }
    }))
    .unwrap_or(SRX_MOBILE_ERR_PANIC)
}

/// Decodes a `postcard` [`MobileRequest`] frame and writes a `postcard` [`MobileResponse`].
///
/// # Safety
/// Keep `ptr` valid for `len` bytes when `len > 0`. Pass valid writable pointers or null for
/// `out_ptr` and `out_len` (`out_ptr` and `out_len` must be non-null to succeed).
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn srx_mobile_send_frame(
    handle: u64,
    ptr: *const u8,
    len: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        if out_ptr.is_null()
            || out_len.is_null()
            || ptr::eq(out_ptr.cast::<()>(), out_len.cast::<()>())
        {
            return SRX_MOBILE_ERR_INVALID_ARG;
        }
        // SAFETY: Checked non-null and non-aliasing output pointers above.
        unsafe {
            *out_ptr = ptr::null_mut();
            *out_len = 0;
        }
        if handle == 0 {
            return SRX_MOBILE_ERR_INVALID_HANDLE;
        }
        if (len > 0 && ptr.is_null()) || len > MAX_FFI_FRAME_BYTES {
            return SRX_MOBILE_ERR_INVALID_ARG;
        }
        let bytes = if len == 0 {
            &[]
        } else {
            // SAFETY: Caller contract guarantees valid readable slice for `len` bytes.
            unsafe { std::slice::from_raw_parts(ptr, len) }
        };

        let Ok(mut map) = registry().lock() else {
            return SRX_MOBILE_ERR_INTERNAL;
        };
        let Some(session) = map.get_mut(&handle) else {
            return SRX_MOBILE_ERR_INVALID_HANDLE;
        };

        let req: MobileRequest = match postcard::take_from_bytes(bytes) {
            Ok((r, [])) => r,
            Ok(_) => {
                session.set_last_error(Some("trailing bytes in frame".to_owned()));
                return SRX_MOBILE_ERR_DECODE;
            }
            Err(e) => {
                session.set_last_error(Some(format!("decode failed: {e}")));
                return SRX_MOBILE_ERR_DECODE;
            }
        };

        let resp_res = match req {
            MobileRequest::Ping => Ok(MobileResponse::Pong {
                abi_version: SRX_MOBILE_ABI_VERSION,
            }),
            MobileRequest::NegotiateVersion { peer_min, peer_max } => {
                ApprovalVerifier::negotiate_n4(ProtoVersion::CURRENT, peer_min, peer_max)
                    .map(|version| MobileResponse::VersionNegotiated { version })
            }
            MobileRequest::PresentApprovalCard { card } => {
                if session.lifecycle == LifecyclePhase::SuspendNow {
                    Err(MobileError::Codec(
                        "cannot present approval card while suspended".to_owned(),
                    ))
                } else {
                    ApprovalVerifier::validate_card(&card).map(|()| {
                        push_event_bounded(
                            &mut session.events,
                            MobileEvent::ApprovalReady {
                                request_id: card.request_id,
                            },
                        );
                        MobileResponse::ApprovalCardAccepted {
                            request_id: card.request_id,
                        }
                    })
                }
            }
            MobileRequest::QueueOfflineDraft {
                idempotency_key,
                body,
                requires_approval,
            } => {
                if session.lifecycle == LifecyclePhase::SuspendNow {
                    Err(MobileError::Codec(
                        "cannot queue draft while suspended".to_owned(),
                    ))
                } else {
                    session
                        .drafts
                        .enqueue(idempotency_key, body, requires_approval)
                        .map(|count| MobileResponse::DraftQueued { count })
                }
            }
            MobileRequest::SurfaceInfo { surface } => Ok(MobileResponse::SurfaceAck { surface }),
            MobileRequest::DecryptPushBox {
                sealed_box,
                recipient_secret_key,
                expected_sender_node_id,
                expected_device_id,
                now_ns,
            } => {
                let mut sk = recipient_secret_key;
                let res = (|| -> Result<MobileResponse, MobileError> {
                    if sealed_box.is_empty() || sealed_box.len() > crate::MAX_PUSH_BOX_BYTES {
                        return Err(MobileError::PushBoxTooLarge {
                            bytes: sealed_box.len(),
                        });
                    }
                    let push_box: crate::EncryptedPushBox = postcard::from_bytes(&sealed_box)
                        .map_err(|e| MobileError::Codec(e.to_string()))?;
                    let device_key = crate::StaticX25519Key::from_secret_bytes(sk);
                    let (kind, payload) = session.push_decryptor.decrypt_x25519(
                        &push_box,
                        &device_key,
                        &expected_sender_node_id,
                        expected_device_id,
                        now_ns,
                    )?;
                    let raw_text = String::from_utf8_lossy(&payload);
                    let safe_preview = sanitize_last_error(raw_text.into_owned());
                    Ok(MobileResponse::DecryptedPushSummary {
                        kind: kind as u8,
                        bytes: payload.len(),
                        safe_preview,
                    })
                })();
                sk.zeroize();
                res
            }
            MobileRequest::TerminalKeyInput {
                utf8,
                ctrl,
                alt,
                meta,
            } => {
                session.terminal.ctrl_latched = ctrl;
                session.terminal.alt_latched = alt;
                session.terminal.meta_latched = meta;
                session.terminal.push_speculative(&utf8);
                Ok(MobileResponse::TerminalOverlayState {
                    speculative_utf8: session.terminal.speculative.clone(),
                    ctrl_latched: session.terminal.ctrl_latched,
                    alt_latched: session.terminal.alt_latched,
                    meta_latched: session.terminal.meta_latched,
                })
            }
            MobileRequest::TerminalDaemonSync { confirmed_utf8 } => {
                let _ = session.terminal.reconcile_daemon_echo(&confirmed_utf8);
                Ok(MobileResponse::TerminalOverlayState {
                    speculative_utf8: session.terminal.speculative.clone(),
                    ctrl_latched: session.terminal.ctrl_latched,
                    alt_latched: session.terminal.alt_latched,
                    meta_latched: session.terminal.meta_latched,
                })
            }
            MobileRequest::ToggleModifier { modifier } => {
                match modifier {
                    0 => session.terminal.ctrl_latched = !session.terminal.ctrl_latched,
                    1 => session.terminal.alt_latched = !session.terminal.alt_latched,
                    2 => session.terminal.meta_latched = !session.terminal.meta_latched,
                    _ => {}
                }
                Ok(MobileResponse::TerminalOverlayState {
                    speculative_utf8: session.terminal.speculative.clone(),
                    ctrl_latched: session.terminal.ctrl_latched,
                    alt_latched: session.terminal.alt_latched,
                    meta_latched: session.terminal.meta_latched,
                })
            }
            MobileRequest::ReplayOfflineDrafts => Ok(MobileResponse::OfflineDraftCount {
                count: session.drafts.len(),
            }),
            MobileRequest::BuildApprovalPayload {
                approval_id,
                allow,
                device_id,
                nonce,
            } => Ok(MobileResponse::CanonicalApprovalPayload {
                bytes_to_sign: format!(
                    "srx-approve-v1|{approval_id}|{allow}|{device_id}|{nonce}"
                )
                .into_bytes(),
            }),
        };

        match resp_res {
            Ok(resp) => match postcard::to_allocvec(&resp) {
                Ok(encoded) => {
                    session.set_last_error(None);
                    // SAFETY: Checked non-null output pointers above.
                    unsafe { write_out_buf(encoded, out_ptr, out_len) };
                    SRX_MOBILE_OK
                }
                Err(e) => {
                    session.set_last_error(Some(e.to_string()));
                    SRX_MOBILE_ERR_INTERNAL
                }
            },
            Err(e) => {
                session.set_last_error(Some(e.to_string()));
                SRX_MOBILE_ERR_INTERNAL
            }
        }
    }))
    .unwrap_or(SRX_MOBILE_ERR_PANIC)
}

/// Pops one queued `postcard` [`MobileEvent`] for `handle` (writes null/0 when empty).
///
/// # Safety
/// `out_ptr` and `out_len` must be valid non-null writable pointers.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn srx_mobile_poll_event(
    handle: u64,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        if out_ptr.is_null()
            || out_len.is_null()
            || ptr::eq(out_ptr.cast::<()>(), out_len.cast::<()>())
        {
            return SRX_MOBILE_ERR_INVALID_ARG;
        }
        // SAFETY: Checked non-null and non-aliasing output pointers above.
        unsafe {
            *out_ptr = ptr::null_mut();
            *out_len = 0;
        }
        if handle == 0 {
            return SRX_MOBILE_ERR_INVALID_HANDLE;
        }
        let Ok(mut map) = registry().lock() else {
            return SRX_MOBILE_ERR_INTERNAL;
        };
        let Some(session) = map.get_mut(&handle) else {
            return SRX_MOBILE_ERR_INVALID_HANDLE;
        };
        let Some(ev) = session.events.pop_front() else {
            return SRX_MOBILE_OK;
        };
        match postcard::to_allocvec(&ev) {
            Ok(encoded) => {
                // SAFETY: Checked non-null output pointers above.
                unsafe { write_out_buf(encoded, out_ptr, out_len) };
                SRX_MOBILE_OK
            }
            Err(e) => {
                session.set_last_error(Some(e.to_string()));
                SRX_MOBILE_ERR_INTERNAL
            }
        }
    }))
    .unwrap_or(SRX_MOBILE_ERR_PANIC)
}

/// Delivers a host lifecycle transition (`SuspendNow` clears transient buffers for `0xdead10cc` safety).
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn srx_mobile_lifecycle(handle: u64, phase: u8) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        if handle == 0 {
            return SRX_MOBILE_ERR_INVALID_HANDLE;
        }
        let Some(parsed) = LifecyclePhase::from_u8(phase) else {
            return SRX_MOBILE_ERR_INVALID_ARG;
        };
        let Ok(mut map) = registry().lock() else {
            return SRX_MOBILE_ERR_INTERNAL;
        };
        let Some(session) = map.get_mut(&handle) else {
            return SRX_MOBILE_ERR_INVALID_HANDLE;
        };
        session.lifecycle = parsed;
        match parsed {
            LifecyclePhase::SuspendNow => {
                // Preserve queued offline drafts across suspension; clear transient UI events only.
                session.events.clear();
                session.set_last_error(None);
                push_event_bounded(&mut session.events, MobileEvent::SuspendedCleanly);
            }
            LifecyclePhase::NetworkChange => {
                push_event_bounded(&mut session.events, MobileEvent::NetworkResetRequired);
            }
            LifecyclePhase::Foreground | LifecyclePhase::BackgroundGrace => {
                push_event_bounded(
                    &mut session.events,
                    MobileEvent::LifecycleChanged { phase: parsed },
                );
            }
        }
        SRX_MOBILE_OK
    }))
    .unwrap_or(SRX_MOBILE_ERR_PANIC)
}

/// Returns the last UTF-8 error message for `handle` (writes null/0 when none).
///
/// # Safety
/// `out_ptr` and `out_len` must be valid non-null writable pointers.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn srx_mobile_last_error(
    handle: u64,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        if out_ptr.is_null()
            || out_len.is_null()
            || ptr::eq(out_ptr.cast::<()>(), out_len.cast::<()>())
        {
            return SRX_MOBILE_ERR_INVALID_ARG;
        }
        // SAFETY: Checked non-null and non-aliasing output pointers above.
        unsafe {
            *out_ptr = ptr::null_mut();
            *out_len = 0;
        }
        if handle == 0 {
            return SRX_MOBILE_ERR_INVALID_HANDLE;
        }
        let Ok(map) = registry().lock() else {
            return SRX_MOBILE_ERR_INTERNAL;
        };
        let Some(session) = map.get(&handle) else {
            return SRX_MOBILE_ERR_INVALID_HANDLE;
        };
        let bytes = session
            .last_error
            .as_deref()
            .map(|s| s.as_bytes().to_vec())
            .unwrap_or_default();
        // SAFETY: Checked non-null output pointers above.
        unsafe { write_out_buf(bytes, out_ptr, out_len) };
        SRX_MOBILE_OK
    }))
    .unwrap_or(SRX_MOBILE_ERR_PANIC)
}

/// Frees a buffer that `srx_mobile_send_frame`, `poll_event`, or `last_error` allocated.
///
/// # Safety
/// Pass `(ptr, len)` from an output buffer function of this crate. Do not free the same buffer twice.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn srx_mobile_free_buf(ptr: *mut u8, len: usize) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if ptr.is_null() || len == 0 || len > isize::MAX as usize {
            return;
        }
        // SAFETY: Caller contract guarantees `(ptr, len)` came from `Box::into_raw(boxed)`.
        unsafe {
            let slice = ptr::slice_from_raw_parts_mut(ptr, len);
            let mut boxed = Box::from_raw(slice);
            boxed.zeroize();
            drop(boxed);
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DeviceX25519Key, EncryptedPushBox, MobileApprovalCard, PushEventKind, StaticX25519Key};
    use ed25519_dalek::{Signer, SigningKey};
    use ring::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
    use ring::hkdf::{HKDF_SHA256, KeyType, Salt};
    use srx_proto::{PUSH_V2_AEAD_INFO, PUSH_V2_SALT_DOMAIN, push_box_aad, push_box_signing_bytes};

    #[test]
    fn ffi_rejects_present_approval_card_while_suspended() {
        let handle = srx_mobile_create();
        assert_ne!(handle, 0);
        assert_eq!(
            srx_mobile_lifecycle(handle, LifecyclePhase::SuspendNow as u8),
            SRX_MOBILE_OK
        );

        let card = MobileApprovalCard {
            request_id: [1u8; 16],
            scope_summary: "Approve test".to_owned(),
            impacted_files: 1,
            impacted_symbols: 1,
            prompt_options: vec!["Approve".to_owned(), "Deny".to_owned()],
            risk_badge: "Low".to_owned(),
            reversible: true,
        };
        let frame = postcard::to_allocvec(&MobileRequest::PresentApprovalCard { card })
            .unwrap_or_else(|e| panic!("encode frame: {e}"));
        let mut out_ptr: *mut u8 = ptr::null_mut();
        let mut out_len: usize = 0;
        // SAFETY: `frame` is valid for `frame.len()` bytes and output pointers are valid and distinct.
        #[allow(unsafe_code)]
        let rc = unsafe {
            srx_mobile_send_frame(
                handle,
                frame.as_ptr(),
                frame.len(),
                &mut out_ptr,
                &mut out_len,
            )
        };
        assert_ne!(rc, SRX_MOBILE_OK);
        assert!(out_ptr.is_null());
        assert_eq!(out_len, 0);

        let mut ev_ptr: *mut u8 = ptr::null_mut();
        let mut ev_len: usize = 0;
        // SAFETY: Output pointers are valid, aligned, writable, and distinct.
        #[allow(unsafe_code)]
        let poll_rc = unsafe { srx_mobile_poll_event(handle, &mut ev_ptr, &mut ev_len) };
        assert_eq!(poll_rc, SRX_MOBILE_OK);
        if !ev_ptr.is_null() {
            // SAFETY: `srx_mobile_poll_event` returned an initialized heap buffer of `ev_len` bytes.
            #[allow(unsafe_code)]
            let slice = unsafe { std::slice::from_raw_parts(ev_ptr, ev_len) };
            let ev: MobileEvent =
                postcard::from_bytes(slice).unwrap_or_else(|e| panic!("decode event: {e}"));
            // SAFETY: `(ev_ptr, ev_len)` was returned by `srx_mobile_poll_event` and is freed once.
            #[allow(unsafe_code)]
            unsafe {
                srx_mobile_free_buf(ev_ptr, ev_len);
            }
            assert_eq!(ev, MobileEvent::SuspendedCleanly);
        }
        assert_eq!(srx_mobile_destroy(handle), SRX_MOBILE_OK);
    }

    struct TestKeyLen(usize);
    impl KeyType for TestKeyLen {
        fn len(&self) -> usize {
            self.0
        }
    }

    #[allow(unsafe_code)]
    fn call_frame(handle: u64, req: &MobileRequest) -> Result<MobileResponse, i32> {
        let encoded = postcard::to_allocvec(req).map_err(|_| SRX_MOBILE_ERR_INTERNAL)?;
        let mut out_ptr: *mut u8 = ptr::null_mut();
        let mut out_len: usize = 0;
        // SAFETY: `encoded` is a valid slice and `out_ptr`/`out_len` are valid non-null stack pointers.
        let status = unsafe {
            srx_mobile_send_frame(
                handle,
                encoded.as_ptr(),
                encoded.len(),
                &mut out_ptr,
                &mut out_len,
            )
        };
        if status != SRX_MOBILE_OK {
            return Err(status);
        }
        // SAFETY: `srx_mobile_send_frame` returned OK with an allocated `(out_ptr, out_len)` buffer.
        let slice = unsafe { std::slice::from_raw_parts(out_ptr, out_len) };
        let resp: MobileResponse = postcard::from_bytes(slice).map_err(|_| SRX_MOBILE_ERR_DECODE)?;
        // SAFETY: `(out_ptr, out_len)` was returned by `srx_mobile_send_frame` and is freed once here.
        unsafe { srx_mobile_free_buf(out_ptr, out_len) };
        Ok(resp)
    }

    #[test]
    fn ffi_terminal_drafts_approval_and_push_decrypt() -> Result<(), Box<dyn std::error::Error>> {
        let handle = srx_mobile_create();
        assert_ne!(handle, 0);

        // Terminal speculative input + modifier latch + daemon sync
        let r1 = call_frame(
            handle,
            &MobileRequest::TerminalKeyInput {
                utf8: "ls".to_owned(),
                ctrl: true,
                alt: false,
                meta: false,
            },
        )
        .map_err(|c| format!("terminal input err {c}"))?;
        assert!(matches!(
            r1,
            MobileResponse::TerminalOverlayState {
                ref speculative_utf8,
                ctrl_latched: true,
                ..
            } if speculative_utf8 == "ls"
        ));

        let r2 = call_frame(handle, &MobileRequest::ToggleModifier { modifier: 1 })
            .map_err(|c| format!("toggle err {c}"))?;
        assert!(matches!(
            r2,
            MobileResponse::TerminalOverlayState {
                alt_latched: true,
                ..
            }
        ));

        let r3 = call_frame(
            handle,
            &MobileRequest::TerminalDaemonSync {
                confirmed_utf8: "ls".to_owned(),
            },
        )
        .map_err(|c| format!("sync err {c}"))?;
        assert!(matches!(
            r3,
            MobileResponse::TerminalOverlayState {
                ref speculative_utf8,
                ..
            } if speculative_utf8.is_empty()
        ));

        // Offline drafts survive SuspendNow
        let _ = call_frame(
            handle,
            &MobileRequest::QueueOfflineDraft {
                idempotency_key: srx_proto::IdempotencyKey([0x11; 16]),
                body: "queued prompt".to_owned(),
                requires_approval: false,
            },
        )
        .map_err(|c| format!("draft err {c}"))?;
        assert_eq!(
            srx_mobile_lifecycle(handle, LifecyclePhase::SuspendNow as u8),
            SRX_MOBILE_OK
        );
        let count_resp = call_frame(handle, &MobileRequest::ReplayOfflineDrafts)
            .map_err(|c| format!("replay err {c}"))?;
        assert!(matches!(
            count_resp,
            MobileResponse::OfflineDraftCount { count: 1 }
        ));

        // Canonical approval payload matches srxd format
        let payload_resp = call_frame(
            handle,
            &MobileRequest::BuildApprovalPayload {
                approval_id: "a-1".to_owned(),
                allow: true,
                device_id: "d-1".to_owned(),
                nonce: "n-1".to_owned(),
            },
        )
        .map_err(|c| format!("approval payload err {c}"))?;
        assert!(matches!(
            payload_resp,
            MobileResponse::CanonicalApprovalPayload { ref bytes_to_sign }
            if bytes_to_sign == b"srx-approve-v1|a-1|true|d-1|n-1"
        ));

        // Real v2 X25519 + HKDF-SHA256 + ChaCha20-Poly1305 push box decryption over FFI
        let sender_sign = SigningKey::from_bytes(&[0x33; 32]);
        let sender_node_id = sender_sign.verifying_key().to_bytes();
        let recipient_sk = [0x55; 32];
        let recipient = StaticX25519Key::from_secret_bytes(recipient_sk);
        let ephem_sk = [0x77; 32];
        let ephem = StaticX25519Key::from_secret_bytes(ephem_sk);
        let box_id = [0x01; 16];
        let device_id = [0x02; 16];
        let nonce = [0x03; 12];
        let now_ns = 1_000_000_000_i64;
        let expires_ns = now_ns + 60_000_000_000_i64;

        let shared = ephem.agree_x25519(&recipient.public_key())?;
        let mut salt_in = Vec::new();
        salt_in.extend_from_slice(PUSH_V2_SALT_DOMAIN);
        salt_in.extend_from_slice(&sender_node_id);
        salt_in.extend_from_slice(&device_id);
        salt_in.extend_from_slice(&ephem.public_key());
        salt_in.extend_from_slice(&box_id);
        salt_in.extend_from_slice(&nonce);
        let salt = Salt::new(HKDF_SHA256, &salt_in);
        let prk = salt.extract(shared.as_ref());
        let mut aead_key = [0u8; 32];
        prk.expand(&[PUSH_V2_AEAD_INFO], TestKeyLen(32))
            .map_err(|_| "hkdf expand failed")?
            .fill(&mut aead_key)
            .map_err(|_| "hkdf fill failed")?;

        let mut push_box = EncryptedPushBox {
            version: 2,
            box_id,
            device_id,
            sender_node_id,
            sender_ephemeral_x25519: ephem.public_key(),
            nonce,
            expires_ns,
            ciphertext: Vec::new(),
            ed25519_sig: [0u8; 64],
        };
        let mut buf = Vec::new();
        buf.push(PushEventKind::Permission as u8);
        buf.extend_from_slice(b"Approve build?");
        let unbound =
            UnboundKey::new(&CHACHA20_POLY1305, &aead_key).map_err(|_| "unbound key failed")?;
        let key = LessSafeKey::new(unbound);
        let aad = push_box_aad(&push_box);
        key.seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(&aad),
            &mut buf,
        )
        .map_err(|_| "seal failed")?;
        push_box.ciphertext = buf;
        let signed = push_box_signing_bytes(&push_box);
        push_box.ed25519_sig = sender_sign.sign(&signed).to_bytes();
        let sealed_bytes = postcard::to_allocvec(&push_box)?;

        let dec = call_frame(
            handle,
            &MobileRequest::DecryptPushBox {
                sealed_box: sealed_bytes.clone(),
                recipient_secret_key: recipient_sk,
                expected_sender_node_id: sender_node_id,
                expected_device_id: device_id,
                now_ns,
            },
        )
        .map_err(|c| format!("decrypt err {c}"))?;
        assert!(matches!(
            dec,
            MobileResponse::DecryptedPushSummary {
                kind: 1,
                ref safe_preview,
                ..
            } if safe_preview == "Approve build?"
        ));

        // Replay must fail closed.
        assert!(
            call_frame(
                handle,
                &MobileRequest::DecryptPushBox {
                    sealed_box: sealed_bytes,
                    recipient_secret_key: recipient_sk,
                    expected_sender_node_id: sender_node_id,
                    expected_device_id: device_id,
                    now_ns,
                },
            )
            .is_err()
        );

        assert_eq!(srx_mobile_destroy(handle), SRX_MOBILE_OK);
        Ok(())
    }
}
