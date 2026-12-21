//! Sandboxed DAP debugger, disassembly view, ANSI console scrubber,
//! durable hypothesis/probe store, and `collapsed-stacks` profiler CAS (`FF-056`).

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

pub mod dap;
pub mod disasm;
pub mod sandbox;
pub mod store;
pub mod types;

pub use dap::{
    BreakpointSpec, BreakpointState, DapMessage, DapSessionState, MAX_DAP_FRAME_BYTES,
    decode_dap_frame, encode_dap_frame,
};
pub use disasm::{
    AnsiDebugConsole, ConsoleCategory, ConsoleEntry, DisassemblyInstruction, DisassemblyView,
    MAX_CONSOLE_ENTRIES, MAX_CONSOLE_LINE_BYTES, MAX_DISASM_INSTRUCTIONS, scrub_debug_secrets,
    strip_all_escapes_and_controls,
};
pub use sandbox::{
    AdapterAllowlist, ConfinedAdapterPlan, DEFAULT_ALLOWED_ADAPTER_NAMES,
    build_confined_adapter_plan, evaluate_dap_expression_policy, is_mutating_or_sensitive_eval,
};
pub use store::{SOURCE_MARKER_PREFIX, StoredDebugController};
pub use types::{
    DebugController, DebugError, DebugHypothesis, DebugWorkflowScope, HypothesisState, ProbeRecord,
    ProfilerCapture,
};
