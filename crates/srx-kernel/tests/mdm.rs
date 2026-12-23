use ed25519_dalek::SigningKey;
use srx_kernel::{
    AutonomyMode, ConfigResolver, DefaultConfigResolver, EgressTier, FsMdmPolicyLoader,
    KernelError, MdmPolicyLoader, SandboxTier, sign_mdm_policy_payload,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn make_temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let raw = std::env::temp_dir().join(format!("srx-kernel-mdm-{tag}-{nanos}-{seq}"));
    let _ = std::fs::remove_dir_all(&raw);
    std::fs::create_dir_all(&raw).unwrap_or_else(|e| panic!("mkdir: {e}"));
    std::fs::canonicalize(&raw).unwrap_or_else(|e| panic!("canonicalize: {e}"))
}

#[cfg(unix)]
fn file_uid_and_set_mode(path: &std::path::Path, mode: u32) -> u32 {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .unwrap_or_else(|e| panic!("chmod: {e}"));
    std::fs::metadata(path)
        .unwrap_or_else(|e| panic!("metadata: {e}"))
        .uid()
}

fn encode_hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[test]
fn mdm_missing_file_returns_none() {
    let dir = make_temp_dir("missing");
    let loader = FsMdmPolicyLoader::new(dir.join("absent.json"));
    assert_eq!(loader.load_org_policy(), Ok(None));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mdm_valid_file_loads_and_enforces_org_mdm_precedence_in_config_resolver() {
    let dir = make_temp_dir("valid");
    let path = dir.join("org-mdm.json");
    let body = r#"{"autonomy":"Manual","sandbox":"Tier1MicroVm","egress":"AirgapLocal"}"#;
    std::fs::write(&path, body).unwrap_or_else(|e| panic!("write: {e}"));
    #[cfg(unix)]
    let loader = {
        let uid = file_uid_and_set_mode(&path, 0o644);
        FsMdmPolicyLoader::new(&path).with_required_uid(uid)
    };
    #[cfg(not(unix))]
    let loader = FsMdmPolicyLoader::new(&path);

    let loaded = loader
        .load_org_policy()
        .unwrap_or_else(|e| panic!("load_org_policy: {e}"));
    assert_eq!(loaded.as_deref(), Some(body));

    let resolver = DefaultConfigResolver;
    let resolved = resolver
        .resolve(
            loaded.as_deref(),
            Some(r#"{"autonomy":"DarkFactory","egress":"InternetRelay"}"#),
            None,
            Some(r#"{"sandbox":"Tier2OsSandbox","egress":"InternetRelay"}"#),
            false,
        )
        .unwrap_or_else(|e| panic!("resolve: {e}"));
    assert_eq!(resolved.autonomy, AutonomyMode::Manual);
    assert_eq!(resolved.sandbox, SandboxTier::Tier1MicroVm);
    assert_eq!(resolved.egress, EgressTier::AirgapLocal);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn mdm_rejects_symlink_and_dangling_symlink() {
    let dir = make_temp_dir("symlink");
    let real_file = dir.join("real.json");
    std::fs::write(&real_file, r#"{}"#).unwrap_or_else(|e| panic!("write: {e}"));
    let uid = file_uid_and_set_mode(&real_file, 0o600);

    // Live symlink to valid file.
    let link_live = dir.join("live.json");
    std::os::unix::fs::symlink(&real_file, &link_live).unwrap_or_else(|e| panic!("symlink: {e}"));
    let loader_live = FsMdmPolicyLoader::new(&link_live).with_required_uid(uid);
    assert!(matches!(
        loader_live.load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));

    // Dangling symlink.
    let link_dead = dir.join("dead.json");
    std::os::unix::fs::symlink(dir.join("missing.json"), &link_dead)
        .unwrap_or_else(|e| panic!("dangling symlink: {e}"));
    let loader_dead = FsMdmPolicyLoader::new(&link_dead).with_required_uid(uid);
    assert!(matches!(
        loader_dead.load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));

    // Symlinked parent directory.
    let real_sub = dir.join("sub");
    std::fs::create_dir_all(&real_sub).unwrap_or_else(|e| panic!("mkdir sub: {e}"));
    let nested = real_sub.join("policy.json");
    std::fs::write(&nested, r#"{}"#).unwrap_or_else(|e| panic!("write nested: {e}"));
    file_uid_and_set_mode(&nested, 0o600);
    let link_sub = dir.join("sub-link");
    std::os::unix::fs::symlink(&real_sub, &link_sub).unwrap_or_else(|e| panic!("symlink dir: {e}"));
    let loader_parent = FsMdmPolicyLoader::new(link_sub.join("policy.json")).with_required_uid(uid);
    assert!(matches!(
        loader_parent.load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn mdm_rejects_wrong_owner_uid_and_writable_modes() {
    let dir = make_temp_dir("perms");
    let path = dir.join("org-mdm.json");
    std::fs::write(&path, r#"{}"#).unwrap_or_else(|e| panic!("write: {e}"));
    let uid = file_uid_and_set_mode(&path, 0o600);

    // Default loader requires root (uid == 0).
    if uid != 0 {
        let root_loader = FsMdmPolicyLoader::new(&path);
        assert!(matches!(
            root_loader.load_org_policy(),
            Err(KernelError::PolicyDenied(_))
        ));
    }

    // Group-writable (0664) and world-writable (0646) must fail closed.
    for bad_mode in [0o664, 0o646] {
        file_uid_and_set_mode(&path, bad_mode);
        let loader = FsMdmPolicyLoader::new(&path).with_required_uid(uid);
        assert!(
            matches!(loader.load_org_policy(), Err(KernelError::PolicyDenied(_))),
            "expected PolicyDenied for mode {bad_mode:04o}"
        );
    }

    // 0600 and 0644 succeed.
    for ok_mode in [0o600, 0o644] {
        file_uid_and_set_mode(&path, ok_mode);
        let loader = FsMdmPolicyLoader::new(&path).with_required_uid(uid);
        assert!(
            loader.load_org_policy().is_ok(),
            "expected Ok for mode {ok_mode:04o}"
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mdm_rejects_relative_path_traversal_directory_oversize_and_non_object_json() {
    let dir = make_temp_dir("bounds");

    assert!(matches!(
        FsMdmPolicyLoader::new("relative/org-mdm.json").load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));
    let traversal_path = PathBuf::from(format!("{}/a/../b.json", dir.display()));
    assert!(matches!(
        FsMdmPolicyLoader::new(&traversal_path).load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));
    assert!(matches!(
        FsMdmPolicyLoader::new(&dir).load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));

    let oversize_path = dir.join("big.json");
    std::fs::write(
        &oversize_path,
        r#"{"autonomy":"PlanOnly","pad":"1234567890"}"#,
    )
    .unwrap_or_else(|e| panic!("write big: {e}"));
    #[cfg(unix)]
    let uid = file_uid_and_set_mode(&oversize_path, 0o600);
    #[cfg(unix)]
    let big_loader = FsMdmPolicyLoader::new(&oversize_path)
        .with_required_uid(uid)
        .with_max_bytes(16);
    #[cfg(not(unix))]
    let big_loader = FsMdmPolicyLoader::new(&oversize_path).with_max_bytes(16);
    assert!(matches!(
        big_loader.load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));

    let invalid_utf8_path = dir.join("bad-utf8.json");
    std::fs::write(&invalid_utf8_path, [0xffu8, 0xfe, 0x00])
        .unwrap_or_else(|e| panic!("write utf8: {e}"));
    #[cfg(unix)]
    file_uid_and_set_mode(&invalid_utf8_path, 0o600);
    #[cfg(unix)]
    let utf8_loader = FsMdmPolicyLoader::new(&invalid_utf8_path).with_required_uid(uid);
    #[cfg(not(unix))]
    let utf8_loader = FsMdmPolicyLoader::new(&invalid_utf8_path);
    assert!(matches!(
        utf8_loader.load_org_policy(),
        Err(KernelError::ConfigWeakenDenied(_))
    ));

    let array_path = dir.join("array.json");
    std::fs::write(&array_path, "[1, 2]").unwrap_or_else(|e| panic!("write array: {e}"));
    #[cfg(unix)]
    file_uid_and_set_mode(&array_path, 0o600);
    #[cfg(unix)]
    let arr_loader = FsMdmPolicyLoader::new(&array_path).with_required_uid(uid);
    #[cfg(not(unix))]
    let arr_loader = FsMdmPolicyLoader::new(&array_path);
    assert!(matches!(
        arr_loader.load_org_policy(),
        Err(KernelError::ConfigWeakenDenied(_))
    ));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mdm_ed25519_pin_accepts_raw_and_hex_and_rejects_tamper_missing_or_wrong_key() {
    let dir = make_temp_dir("sig");
    let policy_path = dir.join("org-mdm.json");
    let sig_raw_path = dir.join("org-mdm.sig");
    let sig_hex_path = dir.join("org-mdm.sig.hex");
    let body = br#"{"autonomy":"PlanOnly","egress":"AirgapLocal"}"#;
    std::fs::write(&policy_path, body).unwrap_or_else(|e| panic!("write policy: {e}"));

    let sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let other_pk = SigningKey::from_bytes(&[0x99u8; 32])
        .verifying_key()
        .to_bytes();
    let sig = sign_mdm_policy_payload(body, &sk);
    std::fs::write(&sig_raw_path, sig).unwrap_or_else(|e| panic!("write raw sig: {e}"));
    std::fs::write(&sig_hex_path, format!("{}\n", encode_hex_lower(&sig)))
        .unwrap_or_else(|e| panic!("write hex sig: {e}"));

    #[cfg(unix)]
    let uid = {
        let u = file_uid_and_set_mode(&policy_path, 0o600);
        file_uid_and_set_mode(&sig_raw_path, 0o600);
        file_uid_and_set_mode(&sig_hex_path, 0o600);
        u
    };

    // Raw 64-byte signature succeeds.
    let raw_loader = FsMdmPolicyLoader::new(&policy_path).with_ed25519_pin(&sig_raw_path, pk);
    #[cfg(unix)]
    let raw_loader = raw_loader.with_required_uid(uid);
    assert!(raw_loader.load_org_policy().is_ok());

    // Hex 128-char signature succeeds.
    let hex_loader = FsMdmPolicyLoader::new(&policy_path).with_ed25519_pin(&sig_hex_path, pk);
    #[cfg(unix)]
    let hex_loader = hex_loader.with_required_uid(uid);
    assert!(hex_loader.load_org_policy().is_ok());

    // Missing signature file fails closed.
    let missing_sig =
        FsMdmPolicyLoader::new(&policy_path).with_ed25519_pin(dir.join("missing.sig"), pk);
    #[cfg(unix)]
    let missing_sig = missing_sig.with_required_uid(uid);
    assert!(matches!(
        missing_sig.load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));

    // Wrong pinned key fails closed.
    let wrong_key = FsMdmPolicyLoader::new(&policy_path).with_ed25519_pin(&sig_raw_path, other_pk);
    #[cfg(unix)]
    let wrong_key = wrong_key.with_required_uid(uid);
    assert!(matches!(
        wrong_key.load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));

    // Symlinked signature file fails closed.
    #[cfg(unix)]
    {
        let sig_link = dir.join("link.sig");
        std::os::unix::fs::symlink(&sig_raw_path, &sig_link)
            .unwrap_or_else(|e| panic!("symlink sig: {e}"));
        let sym_loader = FsMdmPolicyLoader::new(&policy_path)
            .with_ed25519_pin(&sig_link, pk)
            .with_required_uid(uid);
        assert!(matches!(
            sym_loader.load_org_policy(),
            Err(KernelError::PolicyDenied(_))
        ));
    }

    // Tampered policy bytes fail closed.
    std::fs::write(
        &policy_path,
        br#"{"autonomy":"Auto","egress":"AirgapLocal"}"#,
    )
    .unwrap_or_else(|e| panic!("tamper policy: {e}"));
    #[cfg(unix)]
    file_uid_and_set_mode(&policy_path, 0o600);
    assert!(matches!(
        raw_loader.load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mdm_rejects_grandparent_symlink_world_writable_parent_and_orphan_signature() {
    let dir = make_temp_dir("ancestors");

    #[cfg(unix)]
    {
        let real_root = dir.join("real");
        let sub = real_root.join("sub");
        std::fs::create_dir_all(&sub).unwrap_or_else(|e| panic!("mkdir sub: {e}"));
        let policy = sub.join("policy.json");
        std::fs::write(&policy, r#"{}"#).unwrap_or_else(|e| panic!("write policy: {e}"));
        let uid = file_uid_and_set_mode(&policy, 0o600);
        let gp_link = dir.join("gp-link");
        std::os::unix::fs::symlink(&real_root, &gp_link)
            .unwrap_or_else(|e| panic!("symlink gp: {e}"));
        let gp_loader =
            FsMdmPolicyLoader::new(gp_link.join("sub/policy.json")).with_required_uid(uid);
        assert!(matches!(
            gp_loader.load_org_policy(),
            Err(KernelError::PolicyDenied(_))
        ));

        let ww_dir = dir.join("ww");
        std::fs::create_dir_all(&ww_dir).unwrap_or_else(|e| panic!("mkdir ww: {e}"));
        let ww_policy = ww_dir.join("policy.json");
        std::fs::write(&ww_policy, r#"{}"#).unwrap_or_else(|e| panic!("write ww policy: {e}"));
        file_uid_and_set_mode(&ww_policy, 0o600);
        file_uid_and_set_mode(&ww_dir, 0o777);
        let ww_loader = FsMdmPolicyLoader::new(&ww_policy).with_required_uid(uid);
        assert!(matches!(
            ww_loader.load_org_policy(),
            Err(KernelError::PolicyDenied(_))
        ));
        file_uid_and_set_mode(&ww_dir, 0o700);
    }

    // Orphan signature present while policy file is absent must fail closed.
    let sk = SigningKey::from_bytes(&[0x55u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let orphan_sig = dir.join("orphan.sig");
    let sig = sign_mdm_policy_payload(br#"{}"#, &sk);
    std::fs::write(&orphan_sig, sig).unwrap_or_else(|e| panic!("write orphan sig: {e}"));
    #[cfg(unix)]
    let orphan_loader = {
        let uid = file_uid_and_set_mode(&orphan_sig, 0o600);
        FsMdmPolicyLoader::new(dir.join("absent-policy.json"))
            .with_ed25519_pin(&orphan_sig, pk)
            .with_required_uid(uid)
    };
    #[cfg(not(unix))]
    let orphan_loader =
        FsMdmPolicyLoader::new(dir.join("absent-policy.json")).with_ed25519_pin(&orphan_sig, pk);
    assert!(matches!(
        orphan_loader.load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));

    // End-to-end DefaultConfigResolver::with_mdm_loader pins OrgMdm = 4 above lower layers.
    let policy_path = dir.join("active-mdm.json");
    let sig_path = dir.join("active-mdm.sig");
    let policy_bytes = br#"{"egress":"AirgapLocal"}"#;
    std::fs::write(&policy_path, policy_bytes).unwrap_or_else(|e| panic!("write active mdm: {e}"));
    let good_sig = sign_mdm_policy_payload(policy_bytes, &sk);
    std::fs::write(&sig_path, good_sig).unwrap_or_else(|e| panic!("write active sig: {e}"));
    #[cfg(unix)]
    let loader = {
        let uid = file_uid_and_set_mode(&policy_path, 0o600);
        let _ = file_uid_and_set_mode(&sig_path, 0o600);
        FsMdmPolicyLoader::new(&policy_path)
            .with_ed25519_pin(&sig_path, pk)
            .with_required_uid(uid)
    };
    #[cfg(not(unix))]
    let loader = FsMdmPolicyLoader::new(&policy_path).with_ed25519_pin(&sig_path, pk);
    let active = DefaultConfigResolver::with_mdm_loader(loader);
    let axes = active
        .resolve_with_os_mdm(Some(r#"{"egress":"InternetRelay"}"#), None, None, false)
        .unwrap_or_else(|e| panic!("resolve_with_os_mdm failed: {e}"));
    assert_eq!(axes.egress, EgressTier::AirgapLocal);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mdm_rejects_group_writable_parent_zero_key_curdir_and_bidi() {
    let dir = make_temp_dir("hardening");
    let sub = dir.join("sub");
    std::fs::create_dir_all(&sub).unwrap_or_else(|e| panic!("mkdir sub: {e}"));
    let policy_path = sub.join("policy.json");
    let sig_path = sub.join("policy.sig");
    std::fs::write(&policy_path, br#"{}"#).unwrap_or_else(|e| panic!("write policy: {e}"));
    std::fs::write(&sig_path, [1u8; 64]).unwrap_or_else(|e| panic!("write sig: {e}"));

    #[cfg(unix)]
    {
        let uid = file_uid_and_set_mode(&policy_path, 0o600);
        let _ = file_uid_and_set_mode(&sig_path, 0o600);
        let _ = file_uid_and_set_mode(&sub, 0o775);
        let gw_loader = FsMdmPolicyLoader::new(&policy_path).with_required_uid(uid);
        assert!(matches!(
            gw_loader.load_org_policy(),
            Err(KernelError::PolicyDenied(_))
        ));

        let _ = file_uid_and_set_mode(&sub, 0o700);
        let zero_key_loader = FsMdmPolicyLoader::new(&policy_path)
            .with_ed25519_pin(&sig_path, [0u8; 32])
            .with_required_uid(uid);
        assert!(matches!(
            zero_key_loader.load_org_policy(),
            Err(KernelError::PolicyDenied(_))
        ));
    }

    let bidi_path = dir.join("bad\u{202E}policy.json");
    assert!(matches!(
        FsMdmPolicyLoader::new(&bidi_path).load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));
    let curdir_path = PathBuf::from(format!("{}/./policy.json", dir.display()));
    assert!(matches!(
        FsMdmPolicyLoader::new(&curdir_path).load_org_policy(),
        Err(KernelError::PolicyDenied(_))
    ));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn org_mdm_enforces_tighten_only_security_axes_and_allows_enterprise_keys() {
    let resolver = DefaultConfigResolver;

    for weakened in [
        r#"{"autonomy":"DarkFactory"}"#,
        r#"{"sandbox":"Tier3WorktreeOnly"}"#,
        r#"{"egress":"InternetRelay"}"#,
        r#"{"hooks.fail_closed":false}"#,
        r#"{"tier3_override":true}"#,
        r#"{"telemetry.otlp.enabled":true}"#,
    ] {
        assert!(
            matches!(
                resolver.resolve(Some(weakened), None, None, None, false),
                Err(KernelError::ConfigWeakenDenied(_))
            ),
            "expected OrgMdm weaken denial for {weakened}"
        );
    }

    // OrgMdm may tighten axes and still configure legitimate enterprise keys.
    let tightened = r#"{"autonomy":"Manual","sandbox":"Tier1MicroVm","egress":"AirgapLocal","llm.base_url":"https://llm.internal.example","mcp.endpoints":["https://mcp.internal.example"],"theme":"sharbh-dark"}"#;
    let axes = resolver
        .resolve(
            Some(tightened),
            Some(r#"{"autonomy":"PairXp","egress":"AirgapLocal"}"#),
            None,
            Some(r#"{"autonomy":"PairXp","sandbox":"Tier2OsSandbox","egress":"AirgapLocal"}"#),
            false,
        )
        .unwrap_or_else(|e| panic!("expected OrgMdm tighten + enterprise keys to succeed: {e}"));
    assert_eq!(axes.autonomy, AutonomyMode::Manual);
    assert_eq!(axes.sandbox, SandboxTier::Tier1MicroVm);
    assert_eq!(axes.egress, EgressTier::AirgapLocal);
}

#[test]
fn org_mdm_resolve_llm_enforces_tighten_only_profile_and_quota() {
    use srx_proto::StandardProfile;

    let resolver = DefaultConfigResolver;

    // Default profile is LocalOnly; OrgMdm cannot weaken LocalOnly -> Hybrid or raise quota.
    assert!(matches!(
        resolver.resolve_llm(
            Some(r#"{"llm.standard_profile":"hybrid"}"#),
            None,
            None,
            None,
            false
        ),
        Err(KernelError::ConfigWeakenDenied(_))
    ));
    assert!(matches!(
        resolver.resolve_llm(
            Some(r#"{"llm.weight_cache_quota_gib":64}"#),
            None,
            None,
            Some(r#"{"llm.weight_cache_quota_gib":16}"#),
            false
        ),
        Err(KernelError::ConfigWeakenDenied(_))
    ));

    // OrgMdm may tighten Hybrid -> LocalOnly and lower quota.
    let cfg = resolver
        .resolve_llm(
            Some(r#"{"llm.standard_profile":"local_only","llm.weight_cache_quota_gib":8}"#),
            None,
            None,
            Some(r#"{"llm.standard_profile":"hybrid","llm.weight_cache_quota_gib":16}"#),
            false,
        )
        .unwrap_or_else(|e| panic!("expected OrgMdm LLM tighten to succeed: {e}"));
    assert_eq!(cfg.standard_profile, StandardProfile::LocalOnly);
    assert_eq!(cfg.weight_cache_quota_gib, 8);
}

fn extract_fenced_block(md: &str, lang: &str) -> String {
    let opener = format!("```{lang}");
    let mut found = false;
    let mut buf = Vec::new();
    for line in md.lines() {
        let trimmed = line.trim();
        if !found {
            if trimmed == opener {
                found = true;
            }
        } else if trimmed == "```" {
            return buf.join("\n");
        } else {
            buf.push(line);
        }
    }
    panic!("missing fenced code block '```{lang}' in design/pilot.md");
}

#[test]
fn pilot_kit_org_mdm_sample_loads_verifies_and_enforces_tighten_only_floor() {
    let pilot_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/pilot.md");
    let md = std::fs::read_to_string(&pilot_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", pilot_path.display()));
    let sample_json = extract_fenced_block(&md, "json");

    let dir = make_temp_dir("pilot-kit");
    let policy_path = dir.join("org-mdm.json");
    let sig_path = dir.join("org-mdm.sig");
    std::fs::write(&policy_path, sample_json.as_bytes()).unwrap_or_else(|e| panic!("write: {e}"));

    let sk = SigningKey::from_bytes(&[0x5au8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let sig = sign_mdm_policy_payload(sample_json.as_bytes(), &sk);
    let sig_hex = encode_hex_lower(&sig);
    std::fs::write(&sig_path, sig_hex.as_bytes()).unwrap_or_else(|e| panic!("write sig: {e}"));

    #[cfg(unix)]
    let loader = {
        let uid = file_uid_and_set_mode(&policy_path, 0o644);
        let _ = file_uid_and_set_mode(&sig_path, 0o644);
        FsMdmPolicyLoader::new(&policy_path)
            .with_required_uid(uid)
            .with_ed25519_pin(&sig_path, pk)
    };
    #[cfg(not(unix))]
    let loader = FsMdmPolicyLoader::new(&policy_path).with_ed25519_pin(&sig_path, pk);

    let loaded = loader
        .load_org_policy()
        .unwrap_or_else(|e| panic!("load pilot OrgMdm policy: {e}"));
    let org_mdm_jcs = loaded.unwrap_or_else(|| panic!("expected Some(org_mdm_jcs)"));

    let weakening_repo_jcs = srx_kernel::repo_config_toml_to_jcs(
        "autonomy = \"DarkFactory\"\nsandbox = \"Tier3WorktreeOnly\"\negress = \"InternetRelay\"\ntier3_override = true\n",
    )
    .unwrap_or_else(|e| panic!("repo_config_toml_to_jcs: {e}"));

    let resolver = DefaultConfigResolver;
    let untrusted = resolver
        .resolve(
            Some(&org_mdm_jcs),
            None,
            Some(&weakening_repo_jcs),
            None,
            false,
        )
        .unwrap_or_else(|e| panic!("untrusted repo should ignore weakening config: {e}"));
    assert_eq!(untrusted.autonomy, AutonomyMode::Manual);
    assert_eq!(untrusted.sandbox, SandboxTier::Tier1MicroVm);
    assert_eq!(untrusted.egress, EgressTier::AirgapLocal);

    assert!(matches!(
        resolver.resolve(
            Some(&org_mdm_jcs),
            None,
            Some(&weakening_repo_jcs),
            None,
            true,
        ),
        Err(KernelError::ConfigWeakenDenied(_))
    ));

    let _ = std::fs::remove_dir_all(&dir);
}
