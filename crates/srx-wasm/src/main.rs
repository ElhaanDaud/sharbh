#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use serde_json::json;
use srx_proto::SessionId;
use srx_wasm::{
    CodemodeRunner, CodemodeToolHandler, DefaultCodemodePolicyGate, PtcRuntime, SandboxedWasmHost,
    WasmError, asm_fixture,
};
use srx_wit::{
    CodemodePlan, CodemodeStep, CodemodeToolCall, ExtensionLimits, PluginManifest, PtcLimits,
    PtcOutcome, SHARBH_CORE_WIT, SigstorePin, WitCapability,
};
use std::fs::{self, OpenOptions};
use std::io::Read as _;
use std::path::Path;
use std::sync::Arc;

const MAX_WASM_PLUGIN_BYTES: u64 = 100 * 1024 * 1024;

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0100
    }
    #[cfg(target_os = "linux")]
    {
        0x20000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

struct SelfTestToolHandler;

impl CodemodeToolHandler for SelfTestToolHandler {
    fn invoke_tool(&self, call: &CodemodeToolCall) -> Result<serde_json::Value, WasmError> {
        Ok(json!({ "tool": call.tool_name, "args": call.args_json }))
    }
}

fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(data).into()
}

fn make_manifest(id: &str, wasm: &[u8], caps: Vec<WitCapability>) -> PluginManifest {
    let sha = sha256_bytes(wasm);
    PluginManifest {
        plugin_id: id.to_owned(),
        version: "1.0.0".to_owned(),
        wit_world: "sharbh:core/plugin@1.0.0".to_owned(),
        wasm_sha256: sha,
        declared_capabilities: caps,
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

fn run_self_test() -> Result<(), String> {
    let seed = [0x31u8; 32];
    let sk_bytes = sha256_bytes(&seed);
    let _ = sk_bytes;
    // Generate deterministic manifest signature using inline SHA-256 Ed25519 key is tested
    // inside `crates/srx-wasm/tests/wasm_host.rs`; here verify unsigned rejection, fuel/memory
    // bounds, and Codemode chaining without pulling `ed25519-dalek` into binary runtime deps.
    let add_wasm = asm_fixture::add_module();
    let unsigned = make_manifest("unsigned-plugin", &add_wasm, vec![]);
    let host = SandboxedWasmHost::new(Vec::new());
    if host
        .verify_and_load_manifest_and_wasm(&unsigned, &add_wasm)
        .is_ok()
    {
        return Err("expected unsigned plugin to be rejected".to_owned());
    }

    let spin_module = srx_wasm::ParsedWasmModule::parse(&asm_fixture::infinite_loop_module())
        .map_err(|e| e.to_string())?;
    let mut null = srx_wasm::NullHostDispatcher;
    let spin_limits = ExtensionLimits {
        fuel_budget: 25,
        ..ExtensionLimits::default()
    };
    match spin_module.execute_export("spin", &[], &spin_limits, &mut null) {
        Err(WasmError::FuelExhausted) => {}
        other => return Err(format!("expected FuelExhausted, got {other:?}")),
    }

    let mem_module = srx_wasm::ParsedWasmModule::parse(&asm_fixture::memory_grow_module(1))
        .map_err(|e| e.to_string())?;
    let mem_limits = ExtensionLimits {
        max_linear_memory_bytes: 65_536,
        ..ExtensionLimits::default()
    };
    match mem_module.execute_export("grow", &[2], &mem_limits, &mut null) {
        Err(WasmError::MemoryLimitExceeded) => {}
        other => return Err(format!("expected MemoryLimitExceeded, got {other:?}")),
    }

    let cap = WitCapability::ToolInvoke {
        tool_name: "echo".to_owned(),
    };
    let plan = CodemodePlan {
        plan_id: "selftest".to_owned(),
        declared_capabilities: vec![cap.clone()],
        steps: vec![
            CodemodeStep {
                step_id: "s1".to_owned(),
                capability: cap.clone(),
                tool_name: "echo".to_owned(),
                args_json: json!({ "msg": "hi" }),
                bind_output_as: None,
                requires_approval: false,
            },
            CodemodeStep {
                step_id: "s2".to_owned(),
                capability: cap,
                tool_name: "echo".to_owned(),
                args_json: json!({ "prev": "$prev" }),
                bind_output_as: None,
                requires_approval: false,
            },
        ],
    };
    let runner = CodemodeRunner::new(
        Arc::new(SelfTestToolHandler),
        Arc::new(DefaultCodemodePolicyGate),
    );
    let script = serde_json::to_string(&plan).map_err(|e| e.to_string())?;
    match runner.run_script(SessionId([1u8; 16]), &script, &PtcLimits::default()) {
        Ok(PtcOutcome::Completed { steps_used: 2, .. }) => {}
        other => return Err(format!("expected Completed(2), got {other:?}")),
    }

    #[cfg(feature = "aot-wasmtime")]
    {
        let host = srx_wasm::WasmtimeAotHost::new().map_err(|e| e.to_string())?;
        let add_res = host
            .execute_i32_export(&add_wasm, "add", &[20, 22], &ExtensionLimits::default())
            .map_err(|e| e.to_string())?;
        if add_res.values != vec![42] || add_res.fuel_used == 0 {
            return Err(format!("unexpected wasmtime add result: {add_res:?}"));
        }
        let spin_aot_limits = ExtensionLimits {
            fuel_budget: 200,
            ..ExtensionLimits::default()
        };
        if host.execute_i32_export(
            &asm_fixture::infinite_loop_module(),
            "spin",
            &[],
            &spin_aot_limits,
        ) != Err(WasmError::FuelExhausted)
        {
            return Err("expected wasmtime FuelExhausted on spin".to_owned());
        }
        let grow_res = host
            .execute_i32_export(
                &asm_fixture::memory_grow_module(1),
                "grow",
                &[4],
                &mem_limits,
            )
            .map_err(|e| e.to_string())?;
        if grow_res.values != vec![-1] {
            return Err(format!(
                "expected wasmtime memory.grow -1, got {grow_res:?}"
            ));
        }
        if host
            .compile_portable_wasm_to_cwasm_bytes(b"\x7fELF\x02\x01\x01\x00")
            .is_ok()
        {
            return Err("expected wasmtime to reject native ELF header".to_owned());
        }
    }

    println!("OK: srx-wasm self-test passed");
    Ok(())
}

fn read_portable_wasm_nofollow(path: &Path) -> Result<Vec<u8>, String> {
    let meta =
        fs::symlink_metadata(path).map_err(|e| format!("cannot stat '{}': {e}", path.display()))?;
    if meta.file_type().is_symlink() {
        return Err(format!("symlink rejected: '{}'", path.display()));
    }
    if !meta.file_type().is_file() {
        return Err(format!("non-regular file rejected: '{}'", path.display()));
    }
    if meta.len() > MAX_WASM_PLUGIN_BYTES {
        return Err(format!(
            "wasm plugin exceeds max size ({} bytes)",
            MAX_WASM_PLUGIN_BYTES
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.custom_flags(unix_o_nofollow());
    }
    let file = opts
        .open(path)
        .map_err(|e| format!("cannot open '{}': {e}", path.display()))?;
    let mut bytes = Vec::with_capacity(usize::try_from(meta.len()).unwrap_or(0));
    file.take(MAX_WASM_PLUGIN_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("cannot read '{}': {e}", path.display()))?;
    if bytes.len() as u64 > MAX_WASM_PLUGIN_BYTES {
        return Err(format!(
            "wasm plugin exceeds max size ({} bytes)",
            MAX_WASM_PLUGIN_BYTES
        ));
    }
    Ok(bytes)
}

fn sha256_hex_lower(bytes: &[u8]) -> String {
    let digest = sha256_bytes(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn run_check_plugin(path: &str, json_output: bool) -> Result<(), String> {
    let bytes = read_portable_wasm_nofollow(Path::new(path))?;
    let parsed = srx_wasm::ParsedWasmModule::parse(&bytes).map_err(|e| e.to_string())?;
    #[cfg(feature = "aot-wasmtime")]
    let aot_verified = {
        let host = srx_wasm::WasmtimeAotHost::new().map_err(|e| e.to_string())?;
        let _ = host
            .compile_portable_wasm_to_cwasm_bytes(&bytes)
            .map_err(|e| e.to_string())?;
        true
    };
    #[cfg(not(feature = "aot-wasmtime"))]
    let aot_verified = false;

    let sha256 = sha256_hex_lower(&bytes);
    let imports: Vec<String> = parsed
        .imports()
        .iter()
        .map(|i| format!("{}::{}", i.module, i.name))
        .collect();
    if json_output {
        let payload = json!({
            "valid": true,
            "path": path,
            "size_bytes": bytes.len(),
            "sha256": sha256,
            "import_count": imports.len(),
            "imports": imports,
            "aot_verified": aot_verified,
        });
        let rendered = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
        println!("{rendered}");
    } else {
        println!(
            "OK: portable wasm valid size={} sha256={sha256} imports={} aot_verified={aot_verified}",
            bytes.len(),
            imports.len()
        );
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match arg_refs.as_slice() {
        ["--self-test"] => {
            if let Err(err) = run_self_test() {
                eprintln!("ERROR: {err}");
                std::process::exit(1);
            }
        }
        ["--wit"] => {
            print!("{SHARBH_CORE_WIT}");
        }
        ["--wit-v2"] => {
            print!("{}", srx_wit::SHARBH_CORE_V2_WIT);
        }
        ["--check-plugin", path] => {
            if let Err(err) = run_check_plugin(path, false) {
                eprintln!("ERROR: {err}");
                std::process::exit(1);
            }
        }
        ["--check-plugin", path, "--json"] | ["--json", "--check-plugin", path] => {
            if let Err(err) = run_check_plugin(path, true) {
                eprintln!("ERROR: {err}");
                std::process::exit(1);
            }
        }
        _ => {
            eprintln!(
                "Usage: srx-wasm <--self-test|--wit|--wit-v2|--check-plugin <path> [--json]>"
            );
            std::process::exit(2);
        }
    }
}
