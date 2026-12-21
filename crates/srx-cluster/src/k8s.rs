//! Hardened `K8sJobTarget` manifest generator and pre-dispatch guard (`FF-114`, `CMP-14`).

use crate::cache::{CachePartitionKey, TenantId};
use crate::fsm::ClusterOfflineFsm;
use crate::spiffe::SpiffePinRegistry;
use crate::types::HoldReason;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use srx_proto::{PlatformTag, TrustRank};

/// Hard maximum `activeDeadlineSeconds` allowed on any cluster job (`1 h`).
pub const MAX_JOB_DEADLINE_SECONDS: u32 = 3_600;

/// Input specification validated by [`K8sJobTarget::prepare_dispatch`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct K8sJobSpec {
    pub job_name: String,
    pub namespace: String,
    /// Must carry a pinned `@sha256:<64-hex>` digest (mutable tags rejected).
    pub image: String,
    pub runtime_class: String,
    pub active_deadline_seconds: u32,
    pub tenant: TenantId,
    pub trust_rank: TrustRank,
    pub cache_key: String,
    pub platform: PlatformTag,
    pub requires_macos_xcode: bool,
    pub peer_spiffe_id: String,
    pub peer_svid_digest: [u8; 32],
    pub cpu_limit: String,
    pub memory_limit: String,
}

/// Hardened Kubernetes Job + default-deny `NetworkPolicy` + `ResourceQuota` output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardenedK8sManifest {
    pub job_json: Value,
    pub network_policy_json: Value,
    pub resource_quota_json: Value,
    pub cache_namespace: String,
}

fn validate_dns_label(label: &str, name: &str) -> Result<(), HoldReason> {
    if label.is_empty()
        || label.len() > 63
        || label.starts_with('-')
        || label.ends_with('-')
        || !label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid DNS label for {name}: '{label}'"
        )));
    }
    Ok(())
}

const MAX_IMAGE_BYTES: usize = 512;
const MAX_IMAGE_REPO_BYTES: usize = 256;
const MAX_QUANTITY_BYTES: usize = 32;
const VALID_QUANTITY_SUFFIXES: &[&str] = &[
    "", "m", "k", "M", "G", "T", "P", "E", "Ki", "Mi", "Gi", "Ti", "Pi", "Ei",
];

fn validate_pinned_image(image: &str) -> Result<(), HoldReason> {
    if image.len() > MAX_IMAGE_BYTES
        || image
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '?' | '#' | '\\'))
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid image string: '{image}'"
        )));
    }
    let Some((repo, digest)) = image.split_once("@sha256:") else {
        return Err(HoldReason::InvalidJobSpec(format!(
            "image must be pinned with @sha256:<64-hex>: '{image}'"
        )));
    };
    if repo.is_empty()
        || repo.len() > MAX_IMAGE_REPO_BYTES
        || repo.contains('@')
        || repo.starts_with('/')
        || repo.ends_with('/')
        || repo.starts_with(':')
        || repo.ends_with(':')
        || repo.contains("::")
        || repo.contains("//")
        || repo.contains("..")
        || !repo
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/' | b':'))
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid image repository in '{image}'"
        )));
    }
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        || digest.bytes().all(|b| b == b'0')
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid sha256 image digest in '{image}'"
        )));
    }
    Ok(())
}

fn validate_k8s_quantity(raw: &str, name: &str) -> Result<(), HoldReason> {
    if raw.is_empty()
        || raw.len() > MAX_QUANTITY_BYTES
        || raw.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid K8s quantity for {name}: '{raw}'"
        )));
    }
    let num_end = raw
        .bytes()
        .take_while(|b| b.is_ascii_digit() || *b == b'.')
        .count();
    let num = &raw[..num_end];
    let suffix = &raw[num_end..];
    if num.is_empty()
        || num == "."
        || num.starts_with('.')
        || num.ends_with('.')
        || num.bytes().filter(|b| *b == b'.').count() > 1
        || !num.bytes().any(|b| matches!(b, b'1'..=b'9'))
        || !VALID_QUANTITY_SUFFIXES.contains(&suffix)
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid K8s quantity for {name}: '{raw}'"
        )));
    }
    Ok(())
}

/// Hardened single-target Kubernetes scheduler (`specs/compute.md` §5.1).
#[derive(Debug, Clone)]
pub struct K8sJobTarget {
    spiffe_pins: SpiffePinRegistry,
}

impl K8sJobTarget {
    pub fn new(spiffe_pins: SpiffePinRegistry) -> Self {
        Self { spiffe_pins }
    }

    /// Validates offline FSM, platform compatibility, exact SPIFFE identity, image pin,
    /// and tenant cache partition before emitting a hardened Kubernetes Job manifest.
    pub fn prepare_dispatch(
        &self,
        fsm: &mut ClusterOfflineFsm,
        network_up: bool,
        user_opt_in: bool,
        spec: &K8sJobSpec,
    ) -> Result<HardenedK8sManifest, (i32, HoldReason)> {
        fsm.request_remote_burst(network_up, user_opt_in)?;

        // Enforce strict Linux amd64/arm64 allowlist for K8s pods (`CMP-14`).
        let is_linux = spec.platform.os.eq_ignore_ascii_case("linux");
        let is_supported_arch = matches!(spec.platform.arch.as_str(), "amd64" | "arm64");
        if spec.requires_macos_xcode || !is_linux || !is_supported_arch {
            return Err((
                75,
                HoldReason::PlatformUnavailable(format!(
                    "unsupported K8s pod platform '{}/{}' (requires linux/amd64 or linux/arm64)",
                    spec.platform.os, spec.platform.arch
                )),
            ));
        }

        // Exact SPIFFE ID pinning MUST pass BEFORE any job manifest is dispatched.
        let verified_spiffe = self
            .spiffe_pins
            .verify_exact(&spec.peer_spiffe_id, &spec.peer_svid_digest)
            .map_err(|r| (75, r))?;

        validate_dns_label(&spec.job_name, "job_name").map_err(|r| (75, r))?;
        validate_dns_label(&spec.namespace, "namespace").map_err(|r| (75, r))?;
        validate_pinned_image(&spec.image).map_err(|r| (75, r))?;
        validate_dns_label(&spec.runtime_class, "runtime_class").map_err(|r| (75, r))?;
        validate_k8s_quantity(&spec.cpu_limit, "cpu_limit").map_err(|r| (75, r))?;
        validate_k8s_quantity(&spec.memory_limit, "memory_limit").map_err(|r| (75, r))?;
        if spec.active_deadline_seconds == 0
            || spec.active_deadline_seconds > MAX_JOB_DEADLINE_SECONDS
        {
            return Err((
                75,
                HoldReason::InvalidJobSpec(format!(
                    "active_deadline_seconds must be within 1..={MAX_JOB_DEADLINE_SECONDS}"
                )),
            ));
        }

        let _ = TenantId::parse(spec.tenant.as_str()).map_err(|r| (75, r))?;
        let netpol_name = format!("{}-default-deny", spec.job_name);
        validate_dns_label(&netpol_name, "network_policy_name").map_err(|r| (75, r))?;
        let quota_name = format!("{}-quota", spec.tenant.as_str());
        validate_dns_label(&quota_name, "resource_quota_name").map_err(|r| (75, r))?;

        let partition =
            CachePartitionKey::new(spec.tenant.clone(), spec.trust_rank, &spec.cache_key)
                .map_err(|r| (75, r))?;
        let cache_namespace = partition.namespace_path();

        let job_json = json!({
            "apiVersion": "batch/v1",
            "kind": "Job",
            "metadata": {
                "name": spec.job_name,
                "namespace": spec.namespace,
                "labels": {
                    "sharbh.dev/tenant": spec.tenant.as_str(),
                    "sharbh.dev/trust-rank": (spec.trust_rank as u8).to_string(),
                    "pod-security.kubernetes.io/enforce": "restricted",
                },
                "annotations": {
                    "sharbh.dev/spiffe-id": verified_spiffe.as_str(),
                    "sharbh.dev/cache-namespace": cache_namespace,
                }
            },
            "spec": {
                "activeDeadlineSeconds": spec.active_deadline_seconds,
                "backoffLimit": 0,
                "template": {
                    "metadata": {
                        "labels": {
                            "app": spec.job_name,
                            "sharbh.dev/tenant": spec.tenant.as_str(),
                        }
                    },
                    "spec": {
                        "restartPolicy": "Never",
                        "automountServiceAccountToken": false,
                        "hostNetwork": false,
                        "hostPID": false,
                        "hostIPC": false,
                        "runtimeClassName": spec.runtime_class,
                        "securityContext": {
                            "runAsNonRoot": true,
                            "seccompProfile": { "type": "RuntimeDefault" }
                        },
                        "containers": [{
                            "name": "worker",
                            "image": spec.image,
                            "securityContext": {
                                "allowPrivilegeEscalation": false,
                                "readOnlyRootFilesystem": true,
                                "capabilities": { "drop": ["ALL"] }
                            },
                            "resources": {
                                "limits": {
                                    "cpu": spec.cpu_limit,
                                    "memory": spec.memory_limit,
                                }
                            },
                            "env": [
                                { "name": "SRX_CACHE_NAMESPACE", "value": cache_namespace }
                            ]
                        }]
                    }
                }
            }
        });

        let network_policy_json = json!({
            "apiVersion": "networking.k8s.io/v1",
            "kind": "NetworkPolicy",
            "metadata": {
                "name": format!("{}-default-deny", spec.job_name),
                "namespace": spec.namespace,
            },
            "spec": {
                "podSelector": { "matchLabels": { "app": spec.job_name } },
                "policyTypes": ["Ingress", "Egress"],
                "ingress": [],
                "egress": []
            }
        });

        let resource_quota_json = json!({
            "apiVersion": "v1",
            "kind": "ResourceQuota",
            "metadata": {
                "name": format!("{}-quota", spec.tenant.as_str()),
                "namespace": spec.namespace,
            },
            "spec": {
                "hard": {
                    "limits.cpu": spec.cpu_limit,
                    "limits.memory": spec.memory_limit,
                    "pods": "1"
                }
            }
        });

        Ok(HardenedK8sManifest {
            job_json,
            network_policy_json,
            resource_quota_json,
            cache_namespace,
        })
    }
}
