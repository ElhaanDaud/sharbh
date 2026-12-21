use std::collections::BTreeSet;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("cannot locate workspace root"))
}

#[test]
fn flutter_ffi_binds_all_eight_frozen_c_abi_symbols() {
    let root = repo_root();
    let header_path = root.join("crates/srx-mobile/include/srx_mobile.h");
    let dart_path = root.join("app/lib/ffi/mobile.dart");
    let header =
        std::fs::read_to_string(&header_path).unwrap_or_else(|e| panic!("read header: {e}"));
    let dart = std::fs::read_to_string(&dart_path).unwrap_or_else(|e| panic!("read dart: {e}"));

    const SYMBOLS: [&str; 8] = [
        "srx_abi_version",
        "srx_mobile_create",
        "srx_mobile_destroy",
        "srx_mobile_send_frame",
        "srx_mobile_poll_event",
        "srx_mobile_lifecycle",
        "srx_mobile_last_error",
        "srx_mobile_free_buf",
    ];
    for sym in SYMBOLS {
        assert!(
            header.contains(sym),
            "symbol {sym} missing from srx_mobile.h"
        );
        assert!(
            dart.contains(&format!("'{sym}'")),
            "symbol {sym} missing from app/lib/ffi/mobile.dart"
        );
    }
}

#[test]
fn flutter_gateway_routes_match_srx_relay_verbatim() {
    let root = repo_root();
    let dart_path = root.join("app/lib/net/gateway.dart");
    let relay_path = root.join("crates/srx-relay/src/gateway.rs");
    let dart = std::fs::read_to_string(&dart_path).unwrap_or_else(|e| panic!("read dart: {e}"));
    let relay = std::fs::read_to_string(&relay_path).unwrap_or_else(|e| panic!("read relay: {e}"));

    let mut routes = BTreeSet::new();
    let mut rest = dart.as_str();
    while let Some(pos) = rest.find("/api/v1/") {
        let slice = &rest[pos..];
        let end = slice
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '/' || c == '-' || c == '_'))
            .unwrap_or(slice.len());
        let route = &slice[..end];
        if route.len() > "/api/v1/".len() {
            routes.insert(route.to_owned());
        }
        rest = &slice[end..];
    }

    assert!(
        routes.len() >= 20,
        "expected >= 20 gateway routes, found {}",
        routes.len()
    );
    for route in routes {
        assert!(
            relay.contains(&format!("\"{route}\"")),
            "route {route} in app/lib/net/gateway.dart missing from crates/srx-relay/src/gateway.rs"
        );
    }
}
