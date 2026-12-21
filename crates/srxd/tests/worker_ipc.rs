#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live UDS IPC tests for out-of-process `srx-index`, `srx-verify`, and `srx-relay` handlers.

#[cfg(unix)]
mod unix_worker_ipc {
    use srx_proto::{
        CMD_INDEX_STATUS, CMD_RELAY_PROBE, CMD_RELAY_STATUS, CMD_VERIFY_SELF_TEST,
        CMD_VERIFY_STATUS, EgressTier, IndexStatusResp, LocalRpcClient, MapRpcRequest,
        ProtoVersion, RelayProbeResp, RelayStatusResp, RpcEnvelope, SocketPlane,
        VerifySelfTestResp, VerifyStatusResp, rpc_kind,
    };
    use srxd::{DaemonConfig, DaemonError, DaemonRuntime, server::serve_daemon};
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tokio::sync::Notify;

    fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let dir = std::env::temp_dir().join(format!("sx-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    async fn wait_for_socket(path: &std::path::Path) {
        for _ in 0..50 {
            if path.exists() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    #[tokio::test]
    async fn live_uds_index_verify_and_relay_airgap_fail_closed_and_audit_chain()
    -> Result<(), Box<dyn std::error::Error>> {
        let state_dir = temp_dir("as")?;
        let work_dir = temp_dir("aw")?;
        std::fs::write(work_dir.join("main.rs"), "pub fn entry() {}\n")?;

        let rt = Arc::new(DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))?);
        let client_sock = rt.client_sock.clone();
        let shutdown = Arc::new(Notify::new());
        let server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));
        wait_for_socket(&client_sock).await;

        let sock = client_sock.clone();
        tokio::task::spawn_blocking(
            move || -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
                let mut client = LocalRpcClient::connect(&sock, SocketPlane::Client)?;

                // Populate srx-index.db via offline /map RPC, then inspect CMD_INDEX_STATUS.
                let map_req = serde_json::to_vec(&MapRpcRequest {
                    query: "entry".to_owned(),
                    max_depth: 2,
                })?;
                let _ = client.call_raw(rpc_kind::INDEX_RANGE_START, map_req)?;
                let idx_raw = client.call_raw(CMD_INDEX_STATUS, Vec::new())?;
                let idx_status: IndexStatusResp = serde_json::from_slice(&idx_raw)?;
                if idx_status.worker_found {
                    assert!(idx_status.db_present);
                    assert!(idx_status.chunks >= 1);
                }

                // Verify status and self-test over UDS.
                let vst_raw = client.call_raw(CMD_VERIFY_STATUS, Vec::new())?;
                let vst: VerifyStatusResp = serde_json::from_slice(&vst_raw)?;
                let vs_raw = client.call_raw(CMD_VERIFY_SELF_TEST, Vec::new())?;
                let vs: VerifySelfTestResp = serde_json::from_slice(&vs_raw)?;
                if vst.worker_found {
                    assert!(vs.worker_found);
                    assert!(vs.ok, "unexpected self-test summary: {}", vs.summary);
                    assert!(vs.summary.contains("lanes=pass"));
                }

                // Relay status reports AirgapLocal and disallows relay sockets.
                let rs_raw = client.call_raw(CMD_RELAY_STATUS, Vec::new())?;
                let rs: RelayStatusResp = serde_json::from_slice(&rs_raw)?;
                assert_eq!(rs.egress_tier, EgressTier::AirgapLocal);
                assert!(!rs.relay_allowed);
                assert_eq!(rs.paired_devices, 0);

                // Relay probe fails closed under AirgapLocal.
                assert!(client.call_raw(CMD_RELAY_PROBE, Vec::new()).is_err());
                Ok(())
            },
        )
        .await?
        .map_err(|e| e.to_string())?;

        let verified_rows = rt.verify_audit_chain()?;
        assert!(verified_rows >= 2);

        shutdown.notify_waiters();
        let _ = tokio::time::timeout(Duration::from_secs(2), server_task).await;
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
        Ok(())
    }

    #[tokio::test]
    async fn live_uds_relay_probe_lan_and_symlink_and_plane_rejection()
    -> Result<(), Box<dyn std::error::Error>> {
        let state_dir = temp_dir("ls")?;
        let work_dir = temp_dir("lw")?;
        let mut cfg = DaemonConfig::zero_config(state_dir.clone(), work_dir.clone());
        cfg.cli_overrides_jcs = Some(r#"{"egress":"LanVpnMesh"}"#.to_owned());

        let rt = Arc::new(DaemonRuntime::open(cfg)?);
        let client_sock = rt.client_sock.clone();
        let shutdown = Arc::new(Notify::new());
        let server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));
        wait_for_socket(&client_sock).await;

        let sock = client_sock.clone();
        tokio::task::spawn_blocking(
            move || -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
                let mut client = LocalRpcClient::connect(&sock, SocketPlane::Client)?;
                let rs_raw = client.call_raw(CMD_RELAY_STATUS, Vec::new())?;
                let rs: RelayStatusResp = serde_json::from_slice(&rs_raw)?;
                assert_eq!(rs.egress_tier, EgressTier::LanVpnMesh);
                assert!(rs.relay_allowed);

                let rp_raw = client.call_raw(CMD_RELAY_PROBE, Vec::new())?;
                let rp: RelayProbeResp = serde_json::from_slice(&rp_raw)?;
                assert_eq!(rp.egress_tier, EgressTier::LanVpnMesh);
                if rp.worker_found {
                    assert!(rp.ok, "unexpected relay probe summary: {}", rp.summary);
                    assert!(rp.summary.contains("srx-relay bridge ready"));
                }
                Ok(())
            },
        )
        .await?
        .map_err(|e| e.to_string())?;

        // Symlinked srx-index.db fails closed.
        let target = state_dir.join("real.db");
        std::fs::write(&target, b"")?;
        let symlink_path = state_dir.join("srx-index.db");
        std::os::unix::fs::symlink(&target, &symlink_path)?;
        let idx_env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_INDEX_STATUS,
            body_bytes: Vec::new(),
            ext_bytes: Vec::new(),
        };
        assert!(matches!(
            rt.handle_rpc(SocketPlane::Client, &idx_env),
            Err(DaemonError::BadRequest(_))
        ));

        // Worker plane rejected for verify/relay/index commands.
        for kind in [
            CMD_INDEX_STATUS,
            CMD_VERIFY_SELF_TEST,
            CMD_VERIFY_STATUS,
            CMD_RELAY_STATUS,
            CMD_RELAY_PROBE,
        ] {
            let env = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind,
                body_bytes: Vec::new(),
                ext_bytes: Vec::new(),
            };
            assert!(matches!(
                rt.handle_rpc(SocketPlane::Worker, &env),
                Err(DaemonError::UnauthorizedPlane(k)) if k == kind
            ));
        }

        shutdown.notify_waiters();
        let _ = tokio::time::timeout(Duration::from_secs(2), server_task).await;
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
        Ok(())
    }

    #[tokio::test]
    async fn verify_status_rejects_symlinked_cache_and_advisory_dbs()
    -> Result<(), Box<dyn std::error::Error>> {
        let state_dir = temp_dir("vs")?;
        let work_dir = temp_dir("vw")?;
        let rt = Arc::new(DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))?);
        let target = state_dir.join("real.db");
        std::fs::write(&target, b"")?;

        let verify_env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_VERIFY_STATUS,
            body_bytes: Vec::new(),
            ext_bytes: Vec::new(),
        };

        let cache_link = state_dir.join("verify-cache.db");
        std::os::unix::fs::symlink(&target, &cache_link)?;
        assert!(matches!(
            rt.handle_rpc(SocketPlane::Client, &verify_env),
            Err(DaemonError::BadRequest(_))
        ));
        let _ = std::fs::remove_file(&cache_link);

        let adv_link = state_dir.join("srx-advisory.db");
        std::os::unix::fs::symlink(&target, &adv_link)?;
        assert!(matches!(
            rt.handle_rpc(SocketPlane::Client, &verify_env),
            Err(DaemonError::BadRequest(_))
        ));
        let _ = std::fs::remove_file(&adv_link);

        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
        Ok(())
    }
}
