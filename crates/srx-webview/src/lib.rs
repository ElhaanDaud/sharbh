#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Isolated out-of-process browser, visual PDF preview, trusted-chrome vault, and `@eN` worker.

pub mod ipc;
pub mod pdf;
pub mod preview;
pub mod profile;
pub mod types;
pub mod vault;

pub use ipc::{
    IpcElementSeed, MAX_IPC_FRAME_BYTES, WebviewIpcRequest, WebviewIpcResponse, dispatch_ipc_json,
    dispatch_ipc_request,
};
#[cfg(unix)]
pub use ipc::{WebviewIpcClient, WebviewIpcServer};
pub use pdf::{
    MAX_PDF_BYTES, MAX_PDF_EXCERPT_BYTES, MAX_PDF_PAGES, MAX_PDF_RENDER_DIM, PdfPageVisual,
    PdfPreviewOutput, render_pdf_visual_preview,
};
pub use preview::{
    LinkPreviewCard, LinkPreviewRequest, MAX_PREVIEW_DESC_BYTES, MAX_PREVIEW_TITLE_BYTES,
    MAX_URL_BYTES, PinnedPreviewTarget, PreviewRedirectHop, extract_url_host, extract_url_origin,
    is_loopback_host_or_ip, sanitize_link_preview_card, validate_link_preview_request,
};
pub use profile::{
    FrameElementSpec, IsolatedWebviewEngine, MAX_PROFILE_KV_BYTES, MAX_PROFILE_KV_ENTRIES,
    MAX_SNAPSHOT_REFS, MAX_WEBVIEW_PROFILES, ProfileStorageLayout,
};
pub use types::{
    BrowserProfileId, ElementRef, MAX_ACCESSIBLE_NAME_BYTES, MAX_PROFILE_ID_BYTES,
    MAX_USER_AGENT_BYTES, WebviewAction, WebviewError, WebviewHost, WebviewPolicy,
    parse_element_handle_index,
};
pub use vault::{
    AutofillLease, FrameContext, HumanGestureToken, MAX_CONSUMED_GESTURES, MAX_GESTURE_TTL_MS,
    MAX_VAULT_ENTRIES, MAX_VAULT_ORIGIN_BYTES, TrustedChromeVault, VaultOrigin,
};
