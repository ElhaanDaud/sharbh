//! Federated `--on <server>` dispatch router (`FF-122`, `task_leases.target_host_id`).

use crate::{RemoteError, validate_cli_identifier, validate_short_id};
use serde::{Deserialize, Serialize};
use srx_proto::EgressTier;
use std::collections::BTreeMap;
use uuid::Uuid;

/// Maximum federated remote hosts registered inside one router.
pub const MAX_FEDERATED_HOSTS: usize = 256;
/// Allowlisted authenticated transports for federated `--on <server>` dispatch.
pub const ALLOWED_FEDERATED_TRANSPORTS: &[&str] = &["ssh", "vsock", "iroh", "quic"];

/// Registered remote host eligible for federated `--on <server>` task dispatch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FederatedHostSpec {
    pub host_id: String,
    pub transport: String,
    pub healthy: bool,
    pub egress_required: EgressTier,
}

/// Deterministic lease routing record binding a task dispatch to `target_host_id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FederatedLeaseAssignment {
    pub lease_id: Uuid,
    pub task_id: Uuid,
    pub target_host_id: String,
    pub assigned_ns: i64,
}

/// Routes `--on <server>` task dispatches strictly across healthy, egress-permitted hosts.
#[derive(Default, Debug, Clone)]
pub struct FederatedDispatchRouter {
    hosts: BTreeMap<String, FederatedHostSpec>,
}

impl FederatedDispatchRouter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers or updates one federated remote host definition.
    pub fn register_host(&mut self, host: FederatedHostSpec) -> Result<(), RemoteError> {
        validate_cli_identifier("host_id", &host.host_id, 128)?;
        validate_short_id("transport", &host.transport, 32)?;
        if !ALLOWED_FEDERATED_TRANSPORTS.contains(&host.transport.as_str()) {
            return Err(RemoteError::InvalidInput(format!(
                "disallowed federated transport '{}'",
                host.transport
            )));
        }
        if !self.hosts.contains_key(&host.host_id) && self.hosts.len() >= MAX_FEDERATED_HOSTS {
            return Err(RemoteError::InvalidInput(format!(
                "federated host limit ({MAX_FEDERATED_HOSTS}) reached"
            )));
        }
        self.hosts.insert(host.host_id.clone(), host);
        Ok(())
    }

    /// Resolves and validates `--on <target_host_id>` under the active `host_egress` tier.
    pub fn route_dispatch(
        &self,
        task_id: Uuid,
        target_host_id: &str,
        host_egress: EgressTier,
        now_ns: i64,
    ) -> Result<FederatedLeaseAssignment, RemoteError> {
        validate_cli_identifier("target_host_id", target_host_id, 128)?;
        if host_egress == EgressTier::AirgapLocal {
            return Err(RemoteError::AirgapBlocked(format!(
                "remote dispatch '--on {target_host_id}' blocked in AirgapLocal"
            )));
        }
        let Some(host) = self.hosts.get(target_host_id) else {
            return Err(RemoteError::HostNotFound(target_host_id.to_owned()));
        };
        if !host.healthy {
            return Err(RemoteError::HostNotFound(format!(
                "host '{target_host_id}' is unhealthy"
            )));
        }
        if host_egress < host.egress_required {
            return Err(RemoteError::AirgapBlocked(format!(
                "host '{target_host_id}' requires egress {:?}",
                host.egress_required
            )));
        }
        Ok(FederatedLeaseAssignment {
            lease_id: Uuid::now_v7(),
            task_id,
            target_host_id: host.host_id.clone(),
            assigned_ns: now_ns,
        })
    }
}
