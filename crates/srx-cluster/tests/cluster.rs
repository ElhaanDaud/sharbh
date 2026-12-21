#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srx-cluster` (`FF-114`, `CMP-14`, `TC-22`, `TC-28`, `TC-31`).

use sha2::{Digest, Sha256};
use srx_cluster::{
    BusEnvelope, CACHE_OWNER_MARKER, CachePartitionKey, ClusterEventBus, ClusterNetworkState,
    ClusterOfflineFsm, FencedEventBus, HOLD_EXIT_CODE, HoldReason, K8sJobSpec, K8sJobTarget,
    Principal, PrincipalId, SpiffeId, SpiffePinRegistry, SpiffePrincipal, TenantCacheStore,
    TenantId,
};
use srx_proto::{ContentDigest, IdempotencyKey, PlatformTag, TrustRank};

fn digest(b: u8) -> [u8; 32] {
    [b; 32]
}

fn sample_spec(tenant: TenantId, spiffe_id: &str, svid_digest: [u8; 32]) -> K8sJobSpec {
    K8sJobSpec {
        job_name: "build-job-1".to_owned(),
        namespace: "srx-workers".to_owned(),
        image: format!("ghcr.io/sharbhdev/worker@sha256:{}", "a".repeat(64)),
        runtime_class: "gvisor".to_owned(),
        active_deadline_seconds: 600,
        tenant,
        trust_rank: TrustRank::ToolOutput,
        cache_key: "cargo-target-v1".to_owned(),
        platform: PlatformTag {
            os: "linux".to_owned(),
            arch: "amd64".to_owned(),
        },
        requires_macos_xcode: false,
        peer_spiffe_id: spiffe_id.to_owned(),
        peer_svid_digest: svid_digest,
        cpu_limit: "2".to_owned(),
        memory_limit: "4Gi".to_owned(),
    }
}

#[test]
fn exact_spiffe_pinning_blocks_spoofed_unpinned_and_wildcard_ids()
-> Result<(), Box<dyn std::error::Error>> {
    let valid_id = SpiffeId::parse("spiffe://sharbh.internal/ns/srx/sa/worker")?;
    assert!(SpiffeId::parse("spiffe://sharbh.internal/ns/*").is_err());
    assert!(SpiffeId::parse("spiffe://sharbh.internal/../root").is_err());
    assert!(SpiffeId::parse("https://sharbh.internal/ns/srx").is_err());

    let mut pins = SpiffePinRegistry::new();
    assert!(pins.pin(valid_id.clone(), [0u8; 32]).is_err());
    pins.pin(valid_id.clone(), digest(0xAA))?;

    let principal = SpiffePrincipal::new(valid_id.clone(), pins.clone());
    assert!(
        principal
            .verify_peer(
                &PrincipalId(valid_id.as_str().to_owned()),
                &ContentDigest(digest(0xAA))
            )
            .is_ok()
    );
    assert!(matches!(
        principal.verify_peer(
            &PrincipalId(valid_id.as_str().to_owned()),
            &ContentDigest(digest(0xBB))
        ),
        Err(HoldReason::SpiffeIdentityMismatch(_))
    ));
    assert!(matches!(
        principal.verify_peer(
            &PrincipalId("spiffe://sharbh.internal/ns/srx/sa/other".to_owned()),
            &ContentDigest(digest(0xAA))
        ),
        Err(HoldReason::SpiffeUnpinned(_))
    ));
    Ok(())
}

#[test]
fn tenant_cache_partitions_isolate_tenants_and_trust_ranks()
-> Result<(), Box<dyn std::error::Error>> {
    let t_a = TenantId::parse("acme")?;
    let t_b = TenantId::parse("globex")?;
    let key_a = CachePartitionKey::new(t_a.clone(), TrustRank::ToolOutput, "target-cache")?;
    assert_eq!(key_a.namespace_path(), "tenant/acme/rank-2/target-cache");
    assert!(CachePartitionKey::new(t_a.clone(), TrustRank::ToolOutput, "../escape").is_err());

    let mut store = TenantCacheStore::new();
    assert!(matches!(
        store.put(key_a.clone(), b"data".to_vec(), "foreign-owner"),
        Err(HoldReason::TenantCacheViolation(_))
    ));
    let _ = store.put(key_a.clone(), b"acme-secret".to_vec(), CACHE_OWNER_MARKER)?;

    assert_eq!(
        store.get(&t_a, TrustRank::ToolOutput, &key_a)?,
        Some(b"acme-secret".as_slice())
    );
    assert!(matches!(
        store.get(&t_b, TrustRank::ToolOutput, &key_a),
        Err(HoldReason::TenantCacheViolation(_))
    ));
    assert!(matches!(
        store.get(&t_a, TrustRank::UntrustedExternal, &key_a),
        Err(HoldReason::TenantCacheViolation(_))
    ));
    assert_eq!(store.prune_tenant(&t_b), 0);
    assert_eq!(store.prune_tenant(&t_a), 1);
    Ok(())
}

#[test]
fn offline_fsm_and_fenced_bus_fail_closed() -> Result<(), Box<dyn std::error::Error>> {
    let mut fsm = ClusterOfflineFsm::new();
    assert_eq!(fsm.state(), ClusterNetworkState::LocalFull);

    let err = fsm.request_remote_burst(false, true);
    assert!(matches!(
        err,
        Err((HOLD_EXIT_CODE, HoldReason::TransportLost(_)))
    ));
    assert_eq!(fsm.state(), ClusterNetworkState::BlockedRequiresNetwork);

    fsm.select_local_or_cancel();
    assert_eq!(fsm.state(), ClusterNetworkState::LocalFull);

    assert!(fsm.request_remote_burst(true, true).is_ok());
    assert_eq!(fsm.state(), ClusterNetworkState::DegradedQueued);

    let bus = FencedEventBus::new(5);
    let payload = b"job-created".to_vec();
    let payload_digest = ContentDigest(Sha256::digest(&payload).into());
    let env = BusEnvelope {
        idempotency_key: IdempotencyKey([0x01u8; 16]),
        fence_token: 5,
        topic: "srx.cluster.jobs".to_owned(),
        payload_digest,
        payload_bytes: payload.clone(),
    };
    let s1 = bus.publish(&env)?;
    let s2 = bus.publish(&env)?;
    assert_eq!(s1, s2);
    assert!(bus.ack("srx.cluster.jobs", s1, 5).is_ok());

    let mut wildcard = env.clone();
    wildcard.topic = "srx.cluster.*".to_owned();
    assert!(matches!(
        bus.publish(&wildcard),
        Err(HoldReason::WildcardTopicRejected(_))
    ));

    bus.advance_fence(8)?;
    assert!(matches!(
        bus.publish(&env),
        Err(HoldReason::StaleFenceToken {
            active: 8,
            received: 5
        })
    ));
    Ok(())
}

#[test]
fn k8s_job_target_enforces_hardening_spiffe_image_pin_and_platform()
-> Result<(), Box<dyn std::error::Error>> {
    let spiffe_str = "spiffe://sharbh.internal/ns/srx/sa/worker";
    let mut pins = SpiffePinRegistry::new();
    pins.pin(SpiffeId::parse(spiffe_str)?, digest(0xCC))?;
    let target = K8sJobTarget::new(pins);
    let mut fsm = ClusterOfflineFsm::new();
    let tenant = TenantId::parse("tenant-one")?;

    // Unpinned/mismatched SPIFFE rejected BEFORE job dispatch.
    let bad_spiffe = sample_spec(tenant.clone(), spiffe_str, digest(0xDD));
    assert!(matches!(
        target.prepare_dispatch(&mut fsm, true, true, &bad_spiffe),
        Err((HOLD_EXIT_CODE, HoldReason::SpiffeIdentityMismatch(_)))
    ));

    // Mutable :latest tag rejected.
    let mut mutable_img = sample_spec(tenant.clone(), spiffe_str, digest(0xCC));
    mutable_img.image = "ghcr.io/sharbhdev/worker:latest".to_owned();
    assert!(matches!(
        target.prepare_dispatch(&mut fsm, true, true, &mutable_img),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // macOS Xcode burst refused on Linux pod.
    let mut mac_spec = sample_spec(tenant.clone(), spiffe_str, digest(0xCC));
    mac_spec.requires_macos_xcode = true;
    assert!(matches!(
        target.prepare_dispatch(&mut fsm, true, true, &mac_spec),
        Err((HOLD_EXIT_CODE, HoldReason::PlatformUnavailable(_)))
    ));

    // Valid hardened dispatch succeeds with restricted PodSecurity and default-deny NetworkPolicy.
    let spec = sample_spec(tenant, spiffe_str, digest(0xCC));
    let manifest = target
        .prepare_dispatch(&mut fsm, true, true, &spec)
        .map_err(|(code, r)| format!("exit {code}: {r}"))?;
    assert_eq!(
        manifest.cache_namespace,
        "tenant/tenant-one/rank-2/cargo-target-v1"
    );
    assert_eq!(
        manifest.job_json["spec"]["template"]["spec"]["automountServiceAccountToken"],
        serde_json::json!(false)
    );
    assert_eq!(
        manifest.job_json["spec"]["template"]["spec"]["runtimeClassName"],
        serde_json::json!("gvisor")
    );
    assert_eq!(
        manifest.job_json["spec"]["template"]["spec"]["securityContext"]["runAsNonRoot"],
        serde_json::json!(true)
    );
    assert_eq!(
        manifest.job_json["spec"]["template"]["spec"]["containers"][0]["securityContext"]["allowPrivilegeEscalation"],
        serde_json::json!(false)
    );
    assert_eq!(
        manifest.network_policy_json["spec"]["policyTypes"],
        serde_json::json!(["Ingress", "Egress"])
    );
    assert_eq!(
        manifest.resource_quota_json["kind"],
        serde_json::json!("ResourceQuota")
    );
    Ok(())
}

#[test]
fn cluster_hardening_rejects_bad_images_quantities_runtime_class_and_spiffe_domains()
-> Result<(), Box<dyn std::error::Error>> {
    let spiffe_str = "spiffe://sharbh.internal/ns/srx/sa/worker";
    let mut pins = SpiffePinRegistry::new();
    pins.pin(SpiffeId::parse(spiffe_str)?, digest(0xCC))?;
    let target = K8sJobTarget::new(pins);
    let mut fsm = ClusterOfflineFsm::new();
    let tenant = TenantId::parse("tenant-one")?;

    let good_digest = "a".repeat(64);
    for bad_img in [
        format!("@sha256:{good_digest}"),
        format!("ghcr.io/sharbhdev/worker@sha256:{}", "A".repeat(64)),
        format!("ghcr.io/sharbhdev/worker@sha256:{}", "0".repeat(64)),
        format!("ghcr.io/sharbhdev/worker@sha256:{good_digest}\n"),
        format!("ghcr.io/sharbhdev/worker @sha256:{good_digest}"),
    ] {
        let mut s = sample_spec(tenant.clone(), spiffe_str, digest(0xCC));
        s.image = bad_img.clone();
        assert!(
            matches!(
                target.prepare_dispatch(&mut fsm, true, true, &s),
                Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
            ),
            "expected InvalidJobSpec for image {bad_img:?}"
        );
    }

    let mut bad_rc = sample_spec(tenant.clone(), spiffe_str, digest(0xCC));
    bad_rc.runtime_class = "gvisor\n".to_owned();
    assert!(matches!(
        target.prepare_dispatch(&mut fsm, true, true, &bad_rc),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    for bad_cpu in ["0", "", "-1", "0.0"] {
        let mut s = sample_spec(tenant.clone(), spiffe_str, digest(0xCC));
        s.cpu_limit = bad_cpu.to_owned();
        assert!(
            matches!(
                target.prepare_dispatch(&mut fsm, true, true, &s),
                Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
            ),
            "expected InvalidJobSpec for cpu_limit {bad_cpu:?}"
        );
    }
    for bad_mem in ["0Gi", "100XYZ", ""] {
        let mut s = sample_spec(tenant.clone(), spiffe_str, digest(0xCC));
        s.memory_limit = bad_mem.to_owned();
        assert!(
            matches!(
                target.prepare_dispatch(&mut fsm, true, true, &s),
                Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
            ),
            "expected InvalidJobSpec for memory_limit {bad_mem:?}"
        );
    }

    for bad_spiffe in [
        "spiffe://.evil./ns/a",
        "spiffe://-bad/ns/a",
        "spiffe://a..b/ns/a",
    ] {
        assert!(
            matches!(
                SpiffeId::parse(bad_spiffe),
                Err(HoldReason::SpiffeIdentityMismatch(_))
            ),
            "expected SpiffeIdentityMismatch for {bad_spiffe:?}"
        );
    }

    for (cpu, mem) in [("500m", "512Mi"), ("0.5", "1Gi")] {
        let mut s = sample_spec(tenant.clone(), spiffe_str, digest(0xCC));
        s.cpu_limit = cpu.to_owned();
        s.memory_limit = mem.to_owned();
        assert!(target.prepare_dispatch(&mut fsm, true, true, &s).is_ok());
    }
    Ok(())
}

#[test]
fn k8s_rejects_non_linux_platforms_and_bus_enforces_strict_bounds()
-> Result<(), Box<dyn std::error::Error>> {
    let spiffe_str = "spiffe://prod.sharbh.internal/ns/srx/sa/worker-z";
    let mut pins = SpiffePinRegistry::new();
    pins.pin(SpiffeId::parse(spiffe_str)?, digest(0xDD))?;
    let target = K8sJobTarget::new(pins);
    let tenant = TenantId::parse("tenant-z")?;
    let mut fsm = ClusterOfflineFsm::new();

    for (os, arch) in [
        ("windows", "amd64"),
        ("", "amd64"),
        ("linux", ""),
        ("linux", "riscv64"),
    ] {
        let mut spec = sample_spec(tenant.clone(), spiffe_str, digest(0xDD));
        spec.platform = PlatformTag {
            os: os.to_owned(),
            arch: arch.to_owned(),
        };
        assert!(
            matches!(
                target.prepare_dispatch(&mut fsm, true, true, &spec),
                Err((HOLD_EXIT_CODE, HoldReason::PlatformUnavailable(_)))
            ),
            "expected PlatformUnavailable for {os}/{arch}"
        );
    }

    // Unknown JSON fields in K8sJobSpec must be rejected.
    let spec = sample_spec(tenant, spiffe_str, digest(0xDD));
    let mut val = serde_json::to_value(&spec)?;
    if let Some(obj) = val.as_object_mut() {
        obj.insert("unexpected".to_owned(), serde_json::json!(true));
    }
    assert!(serde_json::from_value::<K8sJobSpec>(val).is_err());

    // `?` wildcard topics rejected on FencedEventBus.
    let bus = FencedEventBus::new(1);
    let env = BusEnvelope {
        idempotency_key: IdempotencyKey([7u8; 16]),
        fence_token: 1,
        topic: "srx.jobs.?".to_owned(),
        payload_digest: ContentDigest([0u8; 32]),
        payload_bytes: Vec::new(),
    };
    assert!(matches!(
        bus.publish(&env),
        Err(HoldReason::WildcardTopicRejected(_))
    ));
    Ok(())
}
