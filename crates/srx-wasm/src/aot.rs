//! Optional `v0.4.0` `wasmtime` 48 LTS AOT execution backend (`FF-172`, `ADR-0015`, `ADR-0007`).
//!
//! Uses strictly safe `wasmtime` APIs (`#![forbid(unsafe_code)]`) with fuel metering,
//! bounded `StoreLimits`, zero ambient host/WASI imports, and portable-`.wasm`-only inputs.

use crate::error::WasmError;
use crate::module::{ParsedWasmModule, WasmExecResult};
use srx_wit::ExtensionLimits;
use wasmtime::{Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, Trap, Val};

/// Pinned `wasmtime` LTS baseline version (`ADR-0015`, `FF-172`).
pub const WASMTIME_LTS_BASELINE: &str = "48.0.12";

/// Safe, fuel-metered `wasmtime` 48 LTS execution host for portable `.wasm` modules.
pub struct WasmtimeAotHost {
    engine: Engine,
}

impl WasmtimeAotHost {
    /// Constructs a fail-closed `wasmtime` engine with fuel consumption enabled
    /// and threads/backtraces disabled.
    pub fn new() -> Result<Self, WasmError> {
        let mut config = Config::new();
        config.consume_fuel(true);
        // `threads` feature is disabled at compile time in Cargo.toml.
        config.wasm_backtrace_max_frames(None);
        let engine = Engine::new(&config)
            .map_err(|e| WasmError::InvalidModule(format!("wasmtime engine init failed: {e}")))?;
        Ok(Self { engine })
    }

    /// Validates a portable `.wasm` module and compiles machine-local AOT `.cwasm` bytes.
    ///
    /// Lockfiles must pin portable `.wasm` digests only; serialized bytes belong strictly
    /// in ephemeral machine-local caches.
    pub fn compile_portable_wasm_to_cwasm_bytes(
        &self,
        wasm_bytes: &[u8],
    ) -> Result<Vec<u8>, WasmError> {
        let _ = ParsedWasmModule::parse(wasm_bytes)?;
        let module = Module::new(&self.engine, wasm_bytes)
            .map_err(|e| WasmError::InvalidModule(format!("wasmtime compile failed: {e}")))?;
        module
            .serialize()
            .map_err(|e| WasmError::InvalidModule(format!("wasmtime serialize failed: {e}")))
    }

    /// Executes an exported `i32` function inside a fresh `Store` with fuel and memory caps
    /// and zero ambient host imports.
    pub fn execute_i32_export(
        &self,
        wasm_bytes: &[u8],
        export_name: &str,
        args: &[i32],
        limits: &ExtensionLimits,
    ) -> Result<WasmExecResult, WasmError> {
        limits
            .validate()
            .map_err(|e| WasmError::InvalidModule(format!("invalid extension limits: {e}")))?;
        let _ = ParsedWasmModule::parse(wasm_bytes)?;
        let module = Module::new(&self.engine, wasm_bytes)
            .map_err(|e| WasmError::InvalidModule(format!("wasmtime compile failed: {e}")))?;

        let mem_limit = usize::try_from(limits.max_linear_memory_bytes).unwrap_or(usize::MAX);
        let store_limits: StoreLimits = StoreLimitsBuilder::new()
            .memory_size(mem_limit)
            .table_elements(limits.max_table_elements as usize)
            .instances(1)
            .memories(1)
            .tables(1)
            .build();
        let mut store = Store::new(&self.engine, store_limits);
        store.limiter(|s| s);
        store
            .set_fuel(limits.fuel_budget)
            .map_err(|e| WasmError::InvalidModule(format!("wasmtime set_fuel failed: {e}")))?;

        let linker = Linker::new(&self.engine);
        let instance = linker.instantiate(&mut store, &module).map_err(|e| {
            WasmError::UndeclaredCapability(format!("wasmtime instantiate rejected: {e}"))
        })?;
        let func = instance
            .get_func(&mut store, export_name)
            .ok_or_else(|| WasmError::InvalidModule(format!("missing export '{export_name}'")))?;

        let val_args: Vec<Val> = args.iter().copied().map(Val::I32).collect();
        let result_count = func.ty(&store).results().len();
        let mut results = vec![Val::I32(0); result_count];
        if let Err(err) = func.call(&mut store, &val_args, &mut results) {
            if let Some(trap) = err.downcast_ref::<Trap>() {
                return Err(match trap {
                    Trap::OutOfFuel => WasmError::FuelExhausted,
                    Trap::MemoryOutOfBounds | Trap::HeapMisaligned => {
                        WasmError::MemoryLimitExceeded
                    }
                    other => WasmError::GuestTrap(format!("{other:?}")),
                });
            }
            return Err(WasmError::GuestTrap(err.to_string()));
        }

        let mut values = Vec::with_capacity(results.len());
        for val in results {
            match val {
                Val::I32(v) => values.push(v),
                other => {
                    return Err(WasmError::InvalidModule(format!(
                        "unsupported non-i32 export result: {other:?}"
                    )));
                }
            }
        }
        let fuel_left = store.get_fuel().unwrap_or(0);
        let fuel_used = limits.fuel_budget.saturating_sub(fuel_left);
        let memory_pages = instance
            .get_memory(&mut store, "memory")
            .map(|m| u32::try_from(m.size(&store)).unwrap_or(u32::MAX))
            .unwrap_or(0);
        Ok(WasmExecResult {
            values,
            fuel_used,
            memory_pages,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::asm_fixture;

    #[test]
    fn aot_executes_add_module_and_meters_fuel() -> Result<(), WasmError> {
        let host = WasmtimeAotHost::new()?;
        let wasm = asm_fixture::add_module();
        let cwasm = host.compile_portable_wasm_to_cwasm_bytes(&wasm)?;
        assert!(!cwasm.is_empty());

        let limits = ExtensionLimits::default();
        let res = host.execute_i32_export(&wasm, "add", &[19, 23], &limits)?;
        assert_eq!(res.values, vec![42]);
        assert!(res.fuel_used > 0);
        // `asm_fixture::add_module` does not export `"memory"`.
        assert_eq!(res.memory_pages, 0);
        Ok(())
    }

    #[test]
    fn aot_halts_infinite_loop_on_fuel_exhaustion() -> Result<(), WasmError> {
        let host = WasmtimeAotHost::new()?;
        let wasm = asm_fixture::infinite_loop_module();
        let limits = ExtensionLimits {
            fuel_budget: 200,
            ..ExtensionLimits::default()
        };
        let err = host.execute_i32_export(&wasm, "spin", &[], &limits);
        assert_eq!(err, Err(WasmError::FuelExhausted));
        Ok(())
    }

    #[test]
    fn aot_rejects_native_elf_and_undeclared_imports() -> Result<(), WasmError> {
        let host = WasmtimeAotHost::new()?;
        let limits = ExtensionLimits::default();
        let elf_err = host.compile_portable_wasm_to_cwasm_bytes(b"\x7fELF\x02\x01\x01\x00");
        assert!(matches!(elf_err, Err(WasmError::InvalidModule(_))));

        let imp_wasm = asm_fixture::import_blob_write_module();
        let imp_err = host.execute_i32_export(&imp_wasm, "run", &[], &limits);
        assert!(matches!(imp_err, Err(WasmError::UndeclaredCapability(_))));
        Ok(())
    }
}
