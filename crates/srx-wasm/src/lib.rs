#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Standalone `WASI 0.3` plugin host with fuel/memory ceilings and Codemode `PtcRuntime`
//! (`specs/sandbox.md` §2.5, `FF-039`, `FF-116`).

pub mod codemode;
pub mod error;
pub mod module;
pub mod runtime;

pub use codemode::{
    CodemodePolicyChecker, CodemodeRunner, CodemodeToolHandler, DefaultCodemodePolicyGate,
    PtcRuntime,
};
pub use error::WasmError;
pub use module::{
    FuncType, MAX_WASM_BLOCK_DEPTH, MAX_WASM_CALL_DEPTH, MAX_WASM_VALUE_STACK, NullHostDispatcher,
    ParsedWasmModule, WASM_MAGIC, WASM_PAGE_BYTES, WasmExecResult, WasmHostDispatcher, WasmImport,
    asm_fixture, map_import_to_capability,
};
pub use runtime::{ExtensionCall, ExtensionRuntime, SandboxedWasmHost};
