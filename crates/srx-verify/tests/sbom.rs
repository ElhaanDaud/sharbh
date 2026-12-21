use proptest::prelude::*;
use srx_verify::{
    ALLOWED_BASE_SPDX, NonCargoComponent, SupplyChainError, audit_non_cargo_components,
    audit_spdx_expression, audit_symbol_table, generate_cyclonedx_16_sbom_json,
};

fn valid_component(name: &str, version: &str, license: &str, seed: u8) -> NonCargoComponent {
    NonCargoComponent {
        name: name.to_owned(),
        version: version.to_owned(),
        spdx_license: license.to_owned(),
        artifact_sha256: [seed.max(1); 32],
        origin: format!("https://example.invalid/{name}/{version}"),
        forbidden_symbols_checked: true,
    }
}

proptest! {
    #[test]
    fn spdx_banned_families_always_rejected(
        comp_name in "[a-z][a-z0-9-]{2,16}",
        banned in prop_oneof![
            Just("GPL-2.0-only"),
            Just("GPL-3.0-or-later"),
            Just("LGPL-2.1-only"),
            Just("AGPL-3.0-only"),
            Just("MPL-2.0"),
            Just("EPL-2.0"),
            Just("BSD-4-Clause"),
            Just("SUL-1.0"),
            Just("FSL-1.1-MIT"),
            Just("BSL-1.1"),
            Just("ELv2"),
            Just("BlueOak-1.0.0"),
            Just("OFL-1.1"),
            Just("OpenMDW-1.1"),
        ],
    ) {
        prop_assert!(matches!(
            audit_spdx_expression(&comp_name, banned),
            Err(SupplyChainError::ForbiddenLicense(_))
        ));
        let conj = format!("MIT AND {banned}");
        prop_assert!(matches!(
            audit_spdx_expression(&comp_name, &conj),
            Err(SupplyChainError::ForbiddenLicense(_))
        ));
    }

    #[test]
    fn cyclonedx_sbom_is_byte_deterministic_regardless_of_input_order(
        count in 1usize..=8usize,
        digests in proptest::collection::vec(any::<[u8; 32]>(), 8),
        rotate in 0usize..8usize,
    ) {
        let mut forward = Vec::with_capacity(count);
        for (i, mut digest) in digests.into_iter().take(count).enumerate() {
            if digest == [0u8; 32] {
                digest[0] = 1;
            }
            forward.push(NonCargoComponent {
                name: format!("dep-{i}"),
                version: format!("1.0.{i}"),
                spdx_license: "MIT OR Apache-2.0".to_owned(),
                artifact_sha256: digest,
                origin: format!("https://example.invalid/dep-{i}"),
                forbidden_symbols_checked: true,
            });
        }

        let mut reordered = forward.clone();
        reordered.reverse();
        let rot = rotate % reordered.len();
        reordered.rotate_left(rot);

        let a = generate_cyclonedx_16_sbom_json("0.0.1", &forward)
            .map_err(|e| TestCaseError::fail(format!("sbom forward: {e}")))?;
        let b = generate_cyclonedx_16_sbom_json("0.0.1", &reordered)
            .map_err(|e| TestCaseError::fail(format!("sbom reordered: {e}")))?;
        prop_assert_eq!(a, b);
    }
}

#[test]
fn spdx_allowlist_dual_license_and_scoped_exceptions() {
    for &spdx in ALLOWED_BASE_SPDX {
        assert!(
            audit_spdx_expression("any-lib", spdx).is_ok(),
            "expected base SPDX {spdx} allowed"
        );
    }
    assert!(audit_spdx_expression("any-lib", "MIT OR Apache-2.0").is_ok());
    assert!(audit_spdx_expression("any-lib", "(GPL-2.0-only OR Apache-2.0)").is_ok());
    assert!(audit_spdx_expression("any-lib", "MIT AND Apache-2.0").is_ok());
    assert!(matches!(
        audit_spdx_expression("any-lib", "MIT AND GPL-3.0-only"),
        Err(SupplyChainError::ForbiddenLicense(_))
    ));

    // Scoped exceptions apply strictly to allowlisted crates.
    assert!(audit_spdx_expression("ring", "MIT AND ISC AND OpenSSL").is_ok());
    assert!(matches!(
        audit_spdx_expression("other-crate", "MIT AND ISC AND OpenSSL"),
        Err(SupplyChainError::ForbiddenLicense(_))
    ));
    assert!(audit_spdx_expression("webpki-roots", "CDLA-Permissive-2.0").is_ok());
    assert!(matches!(
        audit_spdx_expression("other-crate", "CDLA-Permissive-2.0"),
        Err(SupplyChainError::ForbiddenLicense(_))
    ));
    assert!(audit_spdx_expression("zlib-rs", "Zlib").is_ok());
    assert!(matches!(
        audit_spdx_expression("other-crate", "Zlib"),
        Err(SupplyChainError::ForbiddenLicense(_))
    ));
    assert!(audit_spdx_expression("unicode-ident", "Unicode-3.0").is_ok());
    assert!(matches!(
        audit_spdx_expression("other-crate", "Unicode-3.0"),
        Err(SupplyChainError::ForbiddenLicense(_))
    ));

    // Malformed expressions fail closed.
    for bad in [
        "",
        "   ",
        "()",
        "(MIT",
        "MIT)",
        "MIT AND",
        "MIT WITH",
        "MIT WITH AND",
        "NOASSERTION",
    ] {
        assert!(
            matches!(
                audit_spdx_expression("any-lib", bad),
                Err(SupplyChainError::ForbiddenLicense(_))
            ),
            "expected malformed SPDX '{bad}' rejected"
        );
    }
}

#[test]
fn non_cargo_audit_rejects_banned_components_unchecked_symbols_zero_hash_and_dups() {
    for banned in [
        "espeak-ng",
        "openssl-sys",
        "aws-lc-rs",
        "libduckdb-sys",
        "uniffi",
        "cbindgen",
    ] {
        let comp = valid_component(banned, "1.0.0", "MIT", 3);
        assert!(
            matches!(
                audit_non_cargo_components(&[comp]),
                Err(SupplyChainError::ForbiddenLicense(_))
            ),
            "expected banned component '{banned}' rejected"
        );
    }

    let mut unchecked = valid_component("sqlite-vec", "0.1.6", "MIT", 2);
    unchecked.forbidden_symbols_checked = false;
    assert!(matches!(
        audit_non_cargo_components(&[unchecked]),
        Err(SupplyChainError::ForbiddenLicense(_))
    ));

    let mut zero_hash = valid_component("sqlite-vec", "0.1.6", "MIT", 2);
    zero_hash.artifact_sha256 = [0u8; 32];
    assert!(matches!(
        audit_non_cargo_components(&[zero_hash]),
        Err(SupplyChainError::ForbiddenLicense(_))
    ));

    let empty_name = valid_component("", "0.1.6", "MIT", 2);
    assert!(matches!(
        audit_non_cargo_components(&[empty_name]),
        Err(SupplyChainError::ForbiddenLicense(_))
    ));

    let dup_a = valid_component("sqlite-vec", "0.1.6", "MIT", 2);
    let dup_b = valid_component("sqlite-vec", "0.1.6", "MIT", 3);
    assert!(matches!(
        audit_non_cargo_components(&[dup_a, dup_b]),
        Err(SupplyChainError::ForbiddenLicense(_))
    ));
}

#[test]
fn symbol_table_audit_blocks_banned_symbols_and_allows_clean_ring_output() {
    let clean = "\
0000000000001000 T _ring_core_0_17_aes_encrypt
0000000000002000 T _sqlite3_open_v2
\t/usr/lib/libSystem.B.dylib (compatibility version 1.0.0)
";
    let report = audit_symbol_table(clean).unwrap_or_else(|e| panic!("clean symbol table: {e}"));
    assert_eq!(report.scanned_lines, 3);
    assert!(report.violations.is_empty());

    for bad_line in [
        "00000000 T _espeak_Initialize",
        "libespeak-ng.so.1 => /usr/lib/libespeak-ng.so.1",
        "00000000 U SSL_CTX_new",
        "00000000 T aws_lc_fips_version",
        "00000000 T onig_init",
        "00000000 T fz_new_context",
        "00000000 T duckdb_open",
        "libgtk-4.so.1 => /usr/lib/libgtk-4.so.1",
        "libavcodec.so.60 => /usr/lib/libavcodec.so.60",
        "00000000 T uniffi_core_checksum",
    ] {
        assert!(
            matches!(
                audit_symbol_table(bad_line),
                Err(SupplyChainError::ForbiddenLicense(_))
            ),
            "expected symbol audit to block '{bad_line}'"
        );
    }
}

#[test]
fn cyclonedx_16_json_schema_and_cli_self_test() {
    let comps = vec![
        valid_component("ring", "0.17.14", "MIT AND ISC AND OpenSSL", 0xaa),
        valid_component("sqlite-vec", "0.1.6", "MIT", 0xbb),
    ];
    let bytes = generate_cyclonedx_16_sbom_json("0.0.1", &comps)
        .unwrap_or_else(|e| panic!("generate sbom: {e}"));
    let parsed: serde_json::Value =
        serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("parse sbom json: {e}"));

    assert_eq!(parsed["bomFormat"], "CycloneDX");
    assert_eq!(parsed["specVersion"], "1.6");
    assert_eq!(parsed["metadata"]["component"]["name"], "sharbh");
    assert_eq!(parsed["metadata"]["component"]["version"], "0.0.1");
    assert_eq!(parsed["components"][0]["name"], "ring");
    assert_eq!(
        parsed["components"][0]["hashes"][0]["content"],
        "aa".repeat(32)
    );
    assert_eq!(
        parsed["components"][0]["licenses"][0]["expression"],
        "MIT AND ISC AND OpenSSL"
    );
    assert_eq!(parsed["components"][0]["properties"][0]["value"], "true");

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_srx-verify"))
        .arg("--self-test")
        .output()
        .unwrap_or_else(|e| panic!("run srx-verify --self-test: {e}"));
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("srx-verify self-test OK"));
    assert!(stdout.contains("sbom_symbols=pass"));
}

#[test]
fn cli_sbom_audits_spdx_and_symbol_tables() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!(
        "srx-verify-sbom-cli-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&tmp).unwrap_or_else(|e| panic!("mkdir tmp: {e}"));
    let clean_syms = tmp.join("clean.nm");
    let bad_syms = tmp.join("bad.nm");
    std::fs::write(&clean_syms, "00000000 T ring_core_init\n")
        .unwrap_or_else(|e| panic!("write clean.nm: {e}"));
    std::fs::write(&bad_syms, "00000000 T _espeak_Initialize\n")
        .unwrap_or_else(|e| panic!("write bad.nm: {e}"));

    let bin = env!("CARGO_BIN_EXE_srx-verify");

    let ok_out = std::process::Command::new(bin)
        .args([
            "sbom",
            "--spdx",
            "sqlite-vec=MIT",
            "--symbols",
            &clean_syms.to_string_lossy(),
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("run clean sbom: {e}"));
    assert!(ok_out.status.success());
    let ok_json: serde_json::Value = serde_json::from_slice(&ok_out.stdout)
        .unwrap_or_else(|e| panic!("parse clean sbom json: {e}"));
    assert_eq!(ok_json["ok"], true);
    assert_eq!(ok_json["spdx_checked"], 1);
    assert_eq!(ok_json["symbols_checked"], 1);

    let spdx_fail = std::process::Command::new(bin)
        .args(["sbom", "--spdx", "evil-lib=GPL-3.0-only", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("run bad spdx: {e}"));
    assert!(!spdx_fail.status.success());
    let spdx_json: serde_json::Value = serde_json::from_slice(&spdx_fail.stdout)
        .unwrap_or_else(|e| panic!("parse bad spdx json: {e}"));
    assert_eq!(spdx_json["ok"], false);

    let sym_fail = std::process::Command::new(bin)
        .args(["sbom", "--symbols", &bad_syms.to_string_lossy(), "--json"])
        .output()
        .unwrap_or_else(|e| panic!("run bad syms: {e}"));
    assert!(!sym_fail.status.success());
    let sym_json: serde_json::Value = serde_json::from_slice(&sym_fail.stdout)
        .unwrap_or_else(|e| panic!("parse bad syms json: {e}"));
    assert_eq!(sym_json["ok"], false);

    let _ = std::fs::remove_dir_all(&tmp);
}
