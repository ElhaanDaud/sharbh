#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Security hardening tests for `srx-wit` serde validation, limits, Codemode plans, and manifests.

use ed25519_dalek::SigningKey;
use serde_json::json;
use sha2::{Digest, Sha256};
use srx_wit::{
    CodemodePlan, CodemodeStep, ExtensionLimits, HARD_MAX_PTC_HEAP_BYTES, HARD_MAX_PTC_HOST_CALLS,
    HARD_MAX_PTC_STEPS, HARD_MAX_PTC_WALL_TIMEOUT_MS, MAX_CAPABILITIES_PER_PLUGIN, PluginManifest,
    PtcLimits, PtcOutcome, SigstorePin, WitCapability, WitCapabilitySet, WitError, WitInterfaceId,
    sign_plugin_manifest, verify_plugin_manifest,
};

fn base_manifest(wasm: &[u8]) -> PluginManifest {
    let sha: [u8; 32] = Sha256::digest(wasm).into();
    PluginManifest {
        plugin_id: "hardened-plugin".to_owned(),
        version: "1.0.0".to_owned(),
        wit_world: "sharbh:core/plugin@1.0.0".to_owned(),
        wasm_sha256: sha,
        declared_capabilities: vec![WitCapability::BlobRead],
        limits: ExtensionLimits::default(),
        sigstore_pin: SigstorePin {
            oidc_issuer: "https://token.actions.githubusercontent.com".to_owned(),
            subject: "repo:SharbhDev/plugins".to_owned(),
            repo_uri: "https://github.com/SharbhDev/plugins".to_owned(),
            expected_sha256: sha,
        },
        signer_public_key: [0u8; 32],
        signature: Vec::new(),
    }
}

#[test]
fn serde_validates_interface_ids_and_capability_sets() -> Result<(), Box<dyn std::error::Error>> {
    for bad_id in [
        "Sharbh:core/x@1.0.0",
        "sharbh:core/x@01.0.0",
        "sharbh:core/x@1.00.0",
        "sharbh:core/x@99999999999999.0.0",
        "sharbh:core/../x@1.0.0",
        "sharbh:core/x@1.0",
    ] {
        let j = serde_json::to_string(&bad_id)?;
        assert!(
            serde_json::from_str::<WitInterfaceId>(&j).is_err(),
            "expected invalid WitInterfaceId: {bad_id}"
        );
    }

    // Valid semver including single 0 passes.
    assert!(WitInterfaceId::parse("sharbh:core/x@0.1.0").is_ok());

    // Oversized capability set rejected at deserialize time.
    let too_many: Vec<serde_json::Value> = (0..=MAX_CAPABILITIES_PER_PLUGIN)
        .map(|i| json!({ "kind": "ToolInvoke", "tool_name": format!("tool_{i}") }))
        .collect();
    assert!(serde_json::from_value::<WitCapabilitySet>(json!({ "caps": too_many })).is_err());

    // Unknown field on capability set rejected.
    assert!(
        serde_json::from_value::<WitCapabilitySet>(json!({ "caps": [], "extra": true })).is_err()
    );

    // Invalid ToolInvoke tool names rejected at deserialize time.
    for bad_tool in ["..", ".", "a..b", ":lead", "trail:"] {
        let j = json!({ "caps": [{ "kind": "ToolInvoke", "tool_name": bad_tool }] });
        assert!(
            serde_json::from_value::<WitCapabilitySet>(j).is_err(),
            "expected rejected tool_name: {bad_tool}"
        );
    }
    Ok(())
}

#[test]
fn ptc_limits_validate_clamp_and_outcome_denies_unknown_fields()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(PtcLimits::default().validate().is_ok());

    let bad_zero = PtcLimits {
        max_instruction_steps: 0,
        ..PtcLimits::default()
    };
    assert!(bad_zero.validate().is_err());

    let bad_steps = PtcLimits {
        max_instruction_steps: HARD_MAX_PTC_STEPS + 1,
        ..PtcLimits::default()
    };
    assert!(bad_steps.validate().is_err());

    let bad_heap = PtcLimits {
        max_heap_bytes: HARD_MAX_PTC_HEAP_BYTES + 1,
        ..PtcLimits::default()
    };
    assert!(bad_heap.validate().is_err());

    let bad_timeout = PtcLimits {
        wall_timeout_ms: HARD_MAX_PTC_WALL_TIMEOUT_MS + 1,
        ..PtcLimits::default()
    };
    assert!(bad_timeout.validate().is_err());

    let bad_calls = PtcLimits {
        max_host_calls: HARD_MAX_PTC_HOST_CALLS + 1,
        ..PtcLimits::default()
    };
    assert!(bad_calls.validate().is_err());

    let ceiling = PtcLimits {
        max_instruction_steps: 100,
        max_heap_bytes: 1_024,
        wall_timeout_ms: 500,
        max_host_calls: 4,
    };
    let wider = PtcLimits {
        max_instruction_steps: 999,
        max_heap_bytes: 999_999,
        wall_timeout_ms: 9_999,
        max_host_calls: 99,
    };
    assert_eq!(ceiling.clamp(&wider), ceiling);

    let tighter = PtcLimits {
        max_instruction_steps: 50,
        max_heap_bytes: 512,
        wall_timeout_ms: 250,
        max_host_calls: 2,
    };
    assert_eq!(ceiling.clamp(&tighter), tighter);

    let bad_outcome = json!({
        "Completed": {
            "output_json": [],
            "steps_used": 1,
            "extra": true
        }
    });
    assert!(serde_json::from_value::<PtcOutcome>(bad_outcome).is_err());
    Ok(())
}

#[test]
fn codemode_plan_blocks_separator_spoofing_bad_tools_and_alias_collisions() {
    let cap = WitCapability::ToolInvoke {
        tool_name: "read_file".to_owned(),
    };
    let make_plan = |plan_id: &str, step_id: &str, alias: Option<&str>| CodemodePlan {
        plan_id: plan_id.to_owned(),
        declared_capabilities: vec![cap.clone()],
        steps: vec![CodemodeStep {
            step_id: step_id.to_owned(),
            capability: cap.clone(),
            tool_name: "read_file".to_owned(),
            args_json: json!({}),
            bind_output_as: alias.map(str::to_owned),
            requires_approval: false,
        }],
    };

    assert!(
        make_plan("ok-plan", "step_1", Some("out_1"))
            .validate()
            .is_ok()
    );
    assert!(make_plan("bad:plan", "step_1", None).validate().is_err());
    assert!(make_plan("ok-plan", "bad:step", None).validate().is_err());
    assert!(make_plan("..", "step_1", None).validate().is_err());
    assert!(
        make_plan("ok-plan", "step_1", Some("prev"))
            .validate()
            .is_err()
    );
    assert!(
        make_plan("ok-plan", "step_1", Some("step_1"))
            .validate()
            .is_err()
    );
    assert!(
        make_plan("ok-plan", "step_1", Some("bad.alias"))
            .validate()
            .is_err()
    );
    assert!(
        make_plan("ok-plan", "step_1", Some("bad\u{202E}"))
            .validate()
            .is_err()
    );

    // Duplicate bind_output_as across two steps rejected.
    let dup_alias = CodemodePlan {
        plan_id: "p1".to_owned(),
        declared_capabilities: vec![cap.clone()],
        steps: vec![
            CodemodeStep {
                step_id: "s1".to_owned(),
                capability: cap.clone(),
                tool_name: "read_file".to_owned(),
                args_json: json!({}),
                bind_output_as: Some("same".to_owned()),
                requires_approval: false,
            },
            CodemodeStep {
                step_id: "s2".to_owned(),
                capability: cap,
                tool_name: "read_file".to_owned(),
                args_json: json!({}),
                bind_output_as: Some("same".to_owned()),
                requires_approval: false,
            },
        ],
    };
    assert!(dup_alias.validate().is_err());
}

#[test]
fn sigstore_pin_and_manifest_enforce_https_traversal_world_and_nonzero_key()
-> Result<(), Box<dyn std::error::Error>> {
    let wasm = b"\0asm\x01\x00\x00\x00";
    let sk = SigningKey::from_bytes(&[0x51u8; 32]);
    let pk = sk.verifying_key().to_bytes();

    for bad_url in [
        "http://github.com/SharbhDev/plugins",
        "javascript:alert(1)",
        "https://user:pass@github.com/SharbhDev/plugins",
        "https://github.com/SharbhDev/../evil",
        "https://",
        "https://.bad/path",
    ] {
        let mut m = base_manifest(wasm);
        m.sigstore_pin.repo_uri = bad_url.to_owned();
        sign_plugin_manifest(&mut m, &sk)?;
        assert!(
            matches!(
                verify_plugin_manifest(&m, wasm, &[pk]),
                Err(WitError::InvalidManifest(_))
            ),
            "expected InvalidManifest for repo_uri {bad_url}"
        );
    }

    // Bidi control in subject rejected.
    let mut bidi_pin = base_manifest(wasm);
    bidi_pin.sigstore_pin.subject = "repo:SharbhDev\u{202E}/plugins".to_owned();
    sign_plugin_manifest(&mut bidi_pin, &sk)?;
    assert!(matches!(
        verify_plugin_manifest(&bidi_pin, wasm, &[pk]),
        Err(WitError::InvalidManifest(_))
    ));

    // Path traversal in plugin_id rejected.
    for bad_id in ["../evil", "a/b", "a\\b", "id\u{2066}"] {
        let mut m = base_manifest(wasm);
        m.plugin_id = bad_id.to_owned();
        sign_plugin_manifest(&mut m, &sk)?;
        assert!(matches!(
            verify_plugin_manifest(&m, wasm, &[pk]),
            Err(WitError::InvalidManifest(_))
        ));
    }

    // Malformed wit_world rejected.
    let mut bad_world = base_manifest(wasm);
    bad_world.wit_world = "not-a-wit-world".to_owned();
    sign_plugin_manifest(&mut bad_world, &sk)?;
    assert!(matches!(
        verify_plugin_manifest(&bad_world, wasm, &[pk]),
        Err(WitError::InvalidManifest(_))
    ));

    // All-zero signer_public_key rejected even if explicitly listed in trusted_signers.
    let mut zero_key = base_manifest(wasm);
    zero_key.signer_public_key = [0u8; 32];
    zero_key.signature = vec![1u8; 64];
    assert!(matches!(
        verify_plugin_manifest(&zero_key, wasm, &[[0u8; 32]]),
        Err(WitError::InvalidSignature(_))
    ));
    Ok(())
}

#[test]
fn manifest_rejects_weak_key_zero_sig_invisible_urls_and_codemode_depth()
-> Result<(), Box<dyn std::error::Error>> {
    let wasm = b"\0asm\x01\x00\x00\x00";
    let sk = SigningKey::from_bytes(&[0x61u8; 32]);
    let pk = sk.verifying_key().to_bytes();

    // Weak small-order Ed25519 identity point rejected even if listed in trusted_signers.
    let mut weak_pk = [0u8; 32];
    weak_pk[0] = 1;
    let mut weak_manifest = base_manifest(wasm);
    weak_manifest.signer_public_key = weak_pk;
    weak_manifest.signature = vec![1u8; 64];
    assert!(matches!(
        verify_plugin_manifest(&weak_manifest, wasm, &[weak_pk]),
        Err(WitError::InvalidSignature(_))
    ));

    // All-zero 64-byte signature rejected.
    let mut zero_sig = base_manifest(wasm);
    sign_plugin_manifest(&mut zero_sig, &sk)?;
    zero_sig.signature = vec![0u8; 64];
    assert!(matches!(
        verify_plugin_manifest(&zero_sig, wasm, &[pk]),
        Err(WitError::InvalidSignature(_))
    ));

    for ch in ['\u{200B}', '\u{FEFF}', '\u{2028}'] {
        let mut m = base_manifest(wasm);
        m.sigstore_pin.subject = format!("repo:Sharbh{ch}Dev/plugins");
        sign_plugin_manifest(&mut m, &sk)?;
        assert!(matches!(
            verify_plugin_manifest(&m, wasm, &[pk]),
            Err(WitError::InvalidManifest(_))
        ));

        let mut m_id = base_manifest(wasm);
        m_id.plugin_id = format!("demo{ch}id");
        sign_plugin_manifest(&mut m_id, &sk)?;
        assert!(matches!(
            verify_plugin_manifest(&m_id, wasm, &[pk]),
            Err(WitError::InvalidManifest(_))
        ));

        let mut m_ver = base_manifest(wasm);
        m_ver.version = format!("1.0{ch}0");
        sign_plugin_manifest(&mut m_ver, &sk)?;
        assert!(matches!(
            verify_plugin_manifest(&m_ver, wasm, &[pk]),
            Err(WitError::InvalidManifest(_))
        ));
    }

    for bad_id in ["demo:stream", "demo.", "."] {
        let mut m = base_manifest(wasm);
        m.plugin_id = bad_id.to_owned();
        sign_plugin_manifest(&mut m, &sk)?;
        assert!(matches!(
            verify_plugin_manifest(&m, wasm, &[pk]),
            Err(WitError::InvalidManifest(_))
        ));
    }

    for bad_url in [
        "https://github.com/SharbhDev/caf\u{00E9}",
        "https://github.com/SharbhDev/plugins?q=1",
        "https://github.com/SharbhDev/plugins#frag",
        "https://github.com/./plugins",
        "https://github.com:0/SharbhDev/plugins",
        "https://github.com/SharbhDev/%252e",
        "https://github.com/SharbhDev/%GG",
    ] {
        let mut m = base_manifest(wasm);
        m.sigstore_pin.repo_uri = bad_url.to_owned();
        sign_plugin_manifest(&mut m, &sk)?;
        assert!(
            matches!(
                verify_plugin_manifest(&m, wasm, &[pk]),
                Err(WitError::InvalidManifest(_))
            ),
            "expected InvalidManifest for {bad_url}"
        );
    }

    let cap = WitCapability::ToolInvoke {
        tool_name: "read_file".to_owned(),
    };
    let mut deep = json!(0);
    for _ in 0..33 {
        deep = json!({ "n": deep });
    }
    let deep_plan = CodemodePlan {
        plan_id: "p1".to_owned(),
        declared_capabilities: vec![cap.clone()],
        steps: vec![CodemodeStep {
            step_id: "s1".to_owned(),
            capability: cap.clone(),
            tool_name: "read_file".to_owned(),
            args_json: deep,
            bind_output_as: None,
            requires_approval: false,
        }],
    };
    assert!(matches!(
        deep_plan.validate(),
        Err(WitError::InvalidCodemodePlan(_))
    ));

    for (pid, sid) in [("plan.", "s1"), ("p1", "step.")] {
        let p = CodemodePlan {
            plan_id: pid.to_owned(),
            declared_capabilities: vec![cap.clone()],
            steps: vec![CodemodeStep {
                step_id: sid.to_owned(),
                capability: cap.clone(),
                tool_name: "read_file".to_owned(),
                args_json: json!({}),
                bind_output_as: None,
                requires_approval: false,
            }],
        };
        assert!(matches!(
            p.validate(),
            Err(WitError::InvalidCodemodePlan(_))
        ));
    }
    Ok(())
}
