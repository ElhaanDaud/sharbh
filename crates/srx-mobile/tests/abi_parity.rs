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

#[test]
fn flutter_themes_match_all_22_schema_v2_slugs() {
    let root = repo_root();
    let tokens_rs = std::fs::read_to_string(root.join("brand/generated/tokens.rs"))
        .unwrap_or_else(|e| panic!("read brand/generated/tokens.rs: {e}"));
    let dart_tokens = std::fs::read_to_string(root.join("app/lib/theme/tokens.dart"))
        .unwrap_or_else(|e| panic!("read app/lib/theme/tokens.dart: {e}"));

    let theme_id_pos = tokens_rs
        .find("pub enum ThemeId")
        .unwrap_or_else(|| panic!("missing ThemeId enum in tokens.rs"));
    let slug_start = tokens_rs[theme_id_pos..]
        .find("pub const fn slug(self)")
        .map(|offset| theme_id_pos + offset)
        .unwrap_or_else(|| panic!("missing ThemeId::slug in tokens.rs"));
    let slug_end = tokens_rs[slug_start..]
        .find("pub fn from_slug")
        .map(|offset| slug_start + offset)
        .unwrap_or_else(|| panic!("missing ThemeId::from_slug in tokens.rs"));

    let mut slugs = Vec::new();
    for line in tokens_rs[slug_start..slug_end].lines() {
        if let Some(after) = line.split("=> \"").nth(1)
            && let Some(slug) = after.split('"').next()
        {
            slugs.push(slug);
        }
    }
    assert_eq!(
        slugs.len(),
        22,
        "expected 22 schema v2 theme slugs, found {:?}",
        slugs
    );
    for slug in slugs {
        assert!(
            dart_tokens.contains(&format!("'{slug}'")),
            "theme slug '{slug}' missing from app/lib/theme/tokens.dart"
        );
    }
}

#[test]
fn flutter_platform_channels_and_manifests_are_present_and_hardened() {
    let root = repo_root();
    let channels = std::fs::read_to_string(root.join("app/lib/platform/channels.dart"))
        .unwrap_or_else(|e| panic!("read channels.dart: {e}"));
    for required in [
        "srx.sharbh.dev/keystore",
        "srx.sharbh.dev/push",
        "storeToken",
        "readToken",
        "deleteToken",
        "signChallenge",
        "attestDevice",
        "registerPushToken",
        "decryptPushPayload",
    ] {
        assert!(
            channels.contains(required),
            "missing '{required}' in app/lib/platform/channels.dart"
        );
    }

    let gradle = std::fs::read_to_string(root.join("app/android/app/build.gradle.kts"))
        .unwrap_or_else(|e| panic!("read build.gradle.kts: {e}"));
    for required in [
        "minSdk = 26",
        "\"arm64-v8a\"",
        "\"x86_64\"",
        "useLegacyPackaging = false",
    ] {
        assert!(
            gradle.contains(required),
            "missing '{required}' in app/android/app/build.gradle.kts"
        );
    }

    let android_manifest =
        std::fs::read_to_string(root.join("app/android/app/src/main/AndroidManifest.xml"))
            .unwrap_or_else(|e| panic!("read AndroidManifest.xml: {e}"));
    assert!(android_manifest.contains("android.software.leanback"));
    assert!(android_manifest.contains("android:usesCleartextTraffic=\"false\""));

    let ios_bridge = std::fs::read_to_string(root.join("app/ios/Runner/SrxMobileBridge.h"))
        .unwrap_or_else(|e| panic!("read SrxMobileBridge.h: {e}"));
    assert!(ios_bridge.contains("#include \"srx_mobile.h\""));

    let web_index = std::fs::read_to_string(root.join("app/web/index.html"))
        .unwrap_or_else(|e| panic!("read web/index.html: {e}"));
    assert!(web_index.contains("Content-Security-Policy"));

    let web_manifest = std::fs::read_to_string(root.join("app/web/manifest.json"))
        .unwrap_or_else(|e| panic!("read web/manifest.json: {e}"));
    let parsed: serde_json::Value = serde_json::from_str(&web_manifest)
        .unwrap_or_else(|e| panic!("invalid app/web/manifest.json: {e}"));
    assert_eq!(parsed["name"].as_str(), Some("Sharbh"));
}

#[test]
fn srx_mobile_cdylib_exports_only_the_eight_frozen_symbols() {
    let root = repo_root();
    let ffi_rs = std::fs::read_to_string(root.join("crates/srx-mobile/src/ffi.rs"))
        .unwrap_or_else(|e| panic!("read ffi.rs: {e}"));

    let expected: BTreeSet<&str> = [
        "srx_abi_version",
        "srx_mobile_create",
        "srx_mobile_destroy",
        "srx_mobile_send_frame",
        "srx_mobile_poll_event",
        "srx_mobile_lifecycle",
        "srx_mobile_last_error",
        "srx_mobile_free_buf",
    ]
    .into_iter()
    .collect();

    let mut found = BTreeSet::new();
    for line in ffi_rs.lines() {
        let trimmed = line.trim();
        if let Some(after_fn) = trimmed
            .strip_prefix("pub extern \"C\" fn ")
            .or_else(|| trimmed.strip_prefix("pub unsafe extern \"C\" fn "))
            && let Some(sym) = after_fn.split('(').next()
        {
            found.insert(sym.trim());
        }
    }
    assert_eq!(
        found, expected,
        "srx-mobile C-ABI exports drifted from the frozen 8-symbol contract"
    );
}
