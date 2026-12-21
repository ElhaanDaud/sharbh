<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-0002-7000-8000-000000000401"
key = "e-v04-remote-cluster"
kind = "epic"
title = "Remote Hosts, Cluster Scheduler, Telemetry, and Schema v4"
status = "todo"
priority = "p2"

[ext]
checkpoint = "4A"
milestone = "v0.4.0"
```

# Remote Hosts, Cluster Scheduler, Telemetry, and Schema v4

## Scope

Deliver `v0.4.0` schema v4, MDM policy loading, remote host management, cluster scheduling, and local telemetry.

* Migrate `srx-kernel.db` forward to `user_version = 4` and activate `OrgMdm`, deterministic tar archives, and signed delta updates.
* Implement `srx-remote` for SSH servers, WSL 2 `vsock`, cloud VMs, and federated dispatch.
* Implement `srx-cluster` (`K8sJobTarget`) and local-first `srx-telemetry` (OTLP/SARIF).

## Verification Gates

* Pass `user_version = 3 -> 4` migration, `O_NOFOLLOW` `OrgMdm`, and tar traversal refusal tests.
* Verify zero `kube`, `async-nats`, or `spiffe` dependencies outside `srx-cluster`.
