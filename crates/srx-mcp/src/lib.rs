#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust MCP JSON-RPC 2.0 router, launcher guard, and read-only DB introspection contract.

pub mod db;
pub mod policy;
pub mod wire;

pub use db::{
    DbIntrospect, DbIntrospectError, DbObjectKind, DbObjectSummary, DbSchemaSnapshot,
    ReadOnlyDbGuard,
};
pub use policy::{
    MAX_TOOL_STUB_TOKENS, McpAppManifest, McpError, McpPolicyPermit, McpPromptEntry,
    McpResourceEntry, McpRouter, McpScopePolicy, McpServerSpec, McpToolEntry, McpToolOutput,
    McpTransport, ToolStub, compute_schema_digest, validate_app_manifest, validate_launcher,
};
pub use wire::{JsonRpcError, JsonRpcRequest, JsonRpcResponse, McpMethod};
