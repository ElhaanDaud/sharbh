//! Out-of-process `srx-index`, `srx-verify`, and `srx-relay` CLI subcommands over `srxd` RPC.

use crate::client::rpc_call_empty;
use crate::{default_state_dir, print_or_json};
use clap::Subcommand;
use srx_proto::{
    CMD_INDEX_STATUS, CMD_RELAY_PROBE, CMD_RELAY_STATUS, CMD_VERIFY_SELF_TEST, CMD_VERIFY_STATUS,
    IndexStatusResp, RelayProbeResp, RelayStatusResp, SocketPlane, VerifySelfTestResp,
    VerifyStatusResp,
};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Subcommand)]
pub enum IndexAction {
    /// Query status of the out-of-process srx-index worker via srxd.
    Status {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum VerifyAction {
    /// Query status of the out-of-process srx-verify worker via srxd.
    Status {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run the out-of-process srx-verify self-test via srxd.
    SelfTest {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run the offline 4-layer security containment proof (`sharbh.attack-proof/v1`).
    Drill(Box<crate::drill::VerifyDrillArgs>),
    /// Verify an offline V-INV-21 in-toto v1 + DSSE PR receipt.
    PrReceipt(Box<crate::audit::VerifyPrReceiptArgs>),
}

#[derive(Debug, Subcommand)]
pub enum RelayAction {
    /// Query status of the out-of-process srx-relay worker via srxd.
    Status {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Probe the out-of-process srx-relay bridge via srxd.
    Probe {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

fn emit_worker_output<T: serde::Serialize>(
    resp: &T,
    json: bool,
    human: &str,
) -> Result<(), String> {
    let val = serde_json::to_value(resp).map_err(|e| e.to_string())?;
    print_or_json(&val, json, human)
}

pub fn cmd_index(action: IndexAction) -> Result<ExitCode, String> {
    match action {
        IndexAction::Status { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: IndexStatusResp =
                rpc_call_empty(&dir, SocketPlane::Client, CMD_INDEX_STATUS)?;
            let human = format!(
                "srx index status: worker_found={} db_present={} chunks={} vecs={} ({})",
                resp.worker_found, resp.db_present, resp.chunks, resp.vecs, resp.status_line
            );
            emit_worker_output(&resp, json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

pub fn cmd_verify(action: VerifyAction) -> Result<ExitCode, String> {
    match action {
        VerifyAction::Status { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: VerifyStatusResp =
                rpc_call_empty(&dir, SocketPlane::Client, CMD_VERIFY_STATUS)?;
            let human = format!(
                "srx verify status: worker_found={} version={} cache_db={} advisory_db={}",
                resp.worker_found,
                resp.worker_version.as_deref().unwrap_or("none"),
                resp.cache_db_present,
                resp.advisory_db_present
            );
            emit_worker_output(&resp, json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        VerifyAction::SelfTest { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: VerifySelfTestResp =
                rpc_call_empty(&dir, SocketPlane::Client, CMD_VERIFY_SELF_TEST)?;
            let human = format!(
                "srx verify self-test: ok={} worker_found={} elapsed_ms={} ({})",
                resp.ok, resp.worker_found, resp.elapsed_ms, resp.summary
            );
            emit_worker_output(&resp, json, &human)?;
            Ok(if resp.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        VerifyAction::Drill(args) => crate::drill::run_verify_drill(*args),
        VerifyAction::PrReceipt(args) => crate::audit::cmd_verify_pr_receipt(*args),
    }
}

pub fn cmd_relay(action: RelayAction) -> Result<ExitCode, String> {
    match action {
        RelayAction::Status { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: RelayStatusResp =
                rpc_call_empty(&dir, SocketPlane::Client, CMD_RELAY_STATUS)?;
            let human = format!(
                "srx relay status: worker_found={} version={} egress={:?} relay_allowed={} paired_devices={}",
                resp.worker_found,
                resp.worker_version.as_deref().unwrap_or("none"),
                resp.egress_tier,
                resp.relay_allowed,
                resp.paired_devices
            );
            emit_worker_output(&resp, json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        RelayAction::Probe { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: RelayProbeResp = rpc_call_empty(&dir, SocketPlane::Client, CMD_RELAY_PROBE)?;
            let human = format!(
                "srx relay probe: ok={} worker_found={} egress={:?} ({})",
                resp.ok, resp.worker_found, resp.egress_tier, resp.summary
            );
            emit_worker_output(&resp, json, &human)?;
            Ok(if resp.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
    }
}
