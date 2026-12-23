use proptest::prelude::*;
use srx_verify::{
    ALLOWED_BASE_SPDX, NonCargoComponent, NonceReplayStore, ReleaseArtifactDigest,
    ReleaseAttestationPredicate, SupplyChainError, TrustRoot, TrustRootSigner,
    audit_non_cargo_components, audit_spdx_expression, audit_symbol_table,
    export_release_attestation_bundle_json, generate_cyclonedx_16_sbom_json,
    generate_workspace_cyclonedx_16_sbom_json, parse_cargo_metadata_components,
    verify_release_attestation_bundle_json,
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
    assert!(audit_spdx_expression("webpki-root-certs", "CDLA-Permissive-2.0").is_ok());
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
    assert!(audit_spdx_expression("parakeet-tdt-0.6b-int8", "CC-BY-4.0").is_ok());
    assert!(audit_spdx_expression("model.gguf", "CC-BY-4.0").is_ok());
    assert!(audit_spdx_expression("spec-rfc.md", "CC-BY-4.0").is_ok());
    assert!(matches!(
        audit_spdx_expression("any-lib", "CC-BY-4.0"),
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

    // Strict SPDX mode removes crate-name exceptions and scopes CC-BY-4.0 explicitly.
    assert!(srx_verify::audit_strict_spdx_expression("MIT OR Apache-2.0", false).is_ok());
    assert!(srx_verify::audit_strict_spdx_expression("(GPL-3.0-only OR MIT)", false).is_ok());
    assert!(srx_verify::audit_strict_spdx_expression("MIT AND GPL-3.0-only", false).is_err());
    assert!(
        srx_verify::audit_strict_spdx_expression("(GPL-3.0-only OR Apache-2.0) AND BSL-1.1", false)
            .is_err()
    );
    assert!(srx_verify::audit_strict_spdx_expression("CC-BY-4.0", false).is_err());
    assert!(srx_verify::audit_strict_spdx_expression("CC-BY-4.0", true).is_ok());
    for spoofed in [
        "MIT AND ISC AND OpenSSL",
        "CDLA-Permissive-2.0",
        "Zlib",
        "Unicode-3.0",
    ] {
        assert!(
            srx_verify::audit_strict_spdx_expression(spoofed, false).is_err(),
            "expected strict SPDX rejection for '{spoofed}'"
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

#[test]
fn workspace_cyclonedx_sbom_and_release_dsse_attestation_roundtrip() {
    use ed25519_dalek::SigningKey;
    use std::collections::BTreeSet;

    let clean_meta = serde_json::json!({
        "packages": [
            { "name": "demo-mit", "version": "0.1.0", "license": "MIT/Apache-2.0" },
            { "name": "ring", "version": "0.17.14", "license": null },
            { "name": "unicode-normalization", "version": "0.1.26", "license": "Unicode-3.0" }
        ]
    });
    let comps = parse_cargo_metadata_components(
        &serde_json::to_vec(&clean_meta).unwrap_or_else(|e| panic!("encode meta: {e}")),
    )
    .unwrap_or_else(|e| panic!("parse meta: {e}"));
    let sbom = generate_workspace_cyclonedx_16_sbom_json("sharbh", "0.0.1", &comps)
        .unwrap_or_else(|e| panic!("workspace sbom: {e}"));
    assert!(sbom.contains("\"specVersion\": \"1.6\""));
    assert!(sbom.contains("MIT OR Apache-2.0"));
    assert!(sbom.contains("MIT AND ISC AND OpenSSL"));

    let bad_meta = serde_json::json!({
        "packages": [{ "name": "copyleft", "version": "1.0.0", "license": "GPL-3.0-only" }]
    });
    let bad_comps = parse_cargo_metadata_components(
        &serde_json::to_vec(&bad_meta).unwrap_or_else(|e| panic!("encode bad meta: {e}")),
    )
    .unwrap_or_else(|e| panic!("parse bad meta: {e}"));
    assert!(generate_workspace_cyclonedx_16_sbom_json("sharbh", "0.0.1", &bad_comps).is_err());

    let banned_meta = serde_json::json!({
        "packages": [{ "name": "espeak-ng", "version": "1.0.0", "license": "MIT" }]
    });
    let banned_comps = parse_cargo_metadata_components(
        &serde_json::to_vec(&banned_meta).unwrap_or_else(|e| panic!("encode banned meta: {e}")),
    )
    .unwrap_or_else(|e| panic!("parse banned meta: {e}"));
    assert!(generate_workspace_cyclonedx_16_sbom_json("sharbh", "0.0.1", &banned_comps).is_err());

    // DSSE release attestation roundtrip + tamper + replay checks.
    let sk = SigningKey::from_bytes(&[0x55u8; 32]);
    let trust_root = TrustRoot {
        version: 1,
        not_before_ns: 0,
        expires_ns: 10_000,
        quorum_m: 1,
        signers: vec![TrustRootSigner {
            key_id: "rel-1".to_owned(),
            principal_nfc: "release@sharbh.dev".to_owned(),
            public_key_bytes: sk.verifying_key().to_bytes().to_vec(),
        }],
        revoked_key_ids: BTreeSet::new(),
    };
    let sbom_hex = "ab".repeat(32);
    let art = ReleaseArtifactDigest {
        name: "sharbh-v0.0.1-linux-x86_64.tar.gz".to_owned(),
        sha256_hex: "cd".repeat(32),
    };
    let pred = ReleaseAttestationPredicate {
        version: "0.0.1".to_owned(),
        sbom_sha256_hex: sbom_hex.clone(),
        about_spdx_verified: true,
        sigstore_bundle_digest: None,
        artifacts: vec![art.clone()],
        eval_utc: "2026-12-21T00:00:00Z".to_owned(),
        replay_nonce: "nonce-rel-1".to_owned(),
    };
    let bundle_json = export_release_attestation_bundle_json(&pred, &trust_root, &[("rel-1", &sk)])
        .unwrap_or_else(|e| panic!("emit bundle: {e}"));
    let mut nonces = NonceReplayStore::new(16);
    let verified = verify_release_attestation_bundle_json(
        bundle_json.as_bytes(),
        &sbom_hex,
        std::slice::from_ref(&art),
        &mut nonces,
        1_000,
    )
    .unwrap_or_else(|e| panic!("verify bundle: {e}"));
    assert_eq!(verified.version, "0.0.1");

    // Replay nonce fails closed.
    assert!(
        verify_release_attestation_bundle_json(
            bundle_json.as_bytes(),
            &sbom_hex,
            std::slice::from_ref(&art),
            &mut nonces,
            1_000,
        )
        .is_err()
    );
    // Tampered SBOM digest fails closed.
    let mut fresh = NonceReplayStore::new(16);
    assert!(
        verify_release_attestation_bundle_json(
            bundle_json.as_bytes(),
            &"00".repeat(32),
            &[art],
            &mut fresh,
            1_000,
        )
        .is_err()
    );
    // Missing artifact digest fails closed.
    assert!(
        verify_release_attestation_bundle_json(
            bundle_json.as_bytes(),
            &sbom_hex,
            &[ReleaseArtifactDigest {
                name: "other.tar.gz".to_owned(),
                sha256_hex: "ef".repeat(32),
            }],
            &mut fresh,
            1_000,
        )
        .is_err()
    );
}

#[test]
fn cli_sbom_metadata_and_release_attest_roundtrip() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!(
        "srx-verify-attest-cli-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&tmp).unwrap_or_else(|e| panic!("mkdir tmp: {e}"));
    let meta_path = tmp.join("meta.json");
    let sbom_path = tmp.join("sharbh-v0.0.1.cdx.json");
    let sums_path = tmp.join("SHA256SUMS");
    let bundle_path = tmp.join("sharbh-v0.0.1.attestation.dsse.json");
    let meta = serde_json::json!({
        "packages": [
            { "name": "srx-proto", "version": "0.0.1", "license": "MIT" }
        ]
    });
    std::fs::write(&meta_path, serde_json::to_vec(&meta).unwrap_or_default())
        .unwrap_or_else(|e| panic!("write meta: {e}"));
    std::fs::write(
        &sums_path,
        format!("{}  sharbh-v0.0.1.tar.gz\n", "aa".repeat(32)),
    )
    .unwrap_or_else(|e| panic!("write sums: {e}"));

    let bin = env!("CARGO_BIN_EXE_srx-verify");
    let sbom_out = std::process::Command::new(bin)
        .args(["sbom", "--metadata"])
        .arg(&meta_path)
        .args(["--version", "0.0.1", "--out"])
        .arg(&sbom_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("run sbom metadata: {e}"));
    assert!(
        sbom_out.status.success(),
        "{}",
        String::from_utf8_lossy(&sbom_out.stderr)
    );

    let emit_out = std::process::Command::new(bin)
        .args([
            "attest",
            "--emit-release",
            "--version",
            "0.0.1",
            "--ephemeral-test-key",
            "--sbom",
        ])
        .arg(&sbom_path)
        .arg("--sha256sums")
        .arg(&sums_path)
        .arg("--out")
        .arg(&bundle_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("run attest emit: {e}"));
    assert!(
        emit_out.status.success(),
        "{}",
        String::from_utf8_lossy(&emit_out.stderr)
    );

    let verify_ok = std::process::Command::new(bin)
        .args(["attest", "--verify-release"])
        .arg(&bundle_path)
        .arg("--sbom")
        .arg(&sbom_path)
        .arg("--sha256sums")
        .arg(&sums_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("run attest verify: {e}"));
    assert!(
        verify_ok.status.success(),
        "{}",
        String::from_utf8_lossy(&verify_ok.stderr)
    );

    // Tamper SBOM and verify failure.
    std::fs::write(&sbom_path, b"{\"tampered\":true}")
        .unwrap_or_else(|e| panic!("tamper sbom: {e}"));
    let verify_fail = std::process::Command::new(bin)
        .args(["attest", "--verify-release"])
        .arg(&bundle_path)
        .arg("--sbom")
        .arg(&sbom_path)
        .arg("--sha256sums")
        .arg(&sums_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("run tampered verify: {e}"));
    assert!(!verify_fail.status.success());

    let _ = std::fs::remove_dir_all(&tmp);
}
