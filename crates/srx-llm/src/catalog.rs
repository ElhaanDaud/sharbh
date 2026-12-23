//! Offline `models.dev` snapshot with 39 provider names and 12 model entries.

use crate::{BlobDigest, ModelCatalog};
use sha2::{Digest, Sha256};
use srx_proto::ContentDigest;

/// Static entry with the context limit and token prices for one model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogEntry {
    pub provider: &'static str,
    pub model_id: &'static str,
    pub context_window: u32,
    pub input_micros_per_mtok: u64,
    pub output_micros_per_mtok: u64,
}

/// Offline list of 39 provider names (no outbound metadata requests).
pub const STATIC_PROVIDERS: &[&str] = &[
    "anthropic",
    "openai",
    "google",
    "google-vertex",
    "xai",
    "deepseek",
    "mistral",
    "qwen",
    "meta-llama",
    "amazon-bedrock",
    "azure-openai",
    "azure-ai-foundry",
    "cohere",
    "groq",
    "cerebras",
    "verda",
    "fireworks",
    "together",
    "openrouter",
    "perplexity",
    "nvidia-nim",
    "huggingface",
    "replicate",
    "deepinfra",
    "sambanova",
    "hyperbolic",
    "nebius",
    "chutes",
    "baseten",
    "novita",
    "moonshot",
    "zhipu",
    "minimax",
    "yi",
    "ollama",
    "llama-cpp",
    "mlx-lm",
    "lm-studio",
    "vllm",
];

const STATIC_MODELS: &[CatalogEntry] = &[
    CatalogEntry {
        provider: "anthropic",
        model_id: "claude-sonnet-4",
        context_window: 200_000,
        input_micros_per_mtok: 3_000_000,
        output_micros_per_mtok: 15_000_000,
    },
    CatalogEntry {
        provider: "anthropic",
        model_id: "claude-opus-4",
        context_window: 200_000,
        input_micros_per_mtok: 15_000_000,
        output_micros_per_mtok: 75_000_000,
    },
    CatalogEntry {
        provider: "openai",
        model_id: "gpt-5",
        context_window: 200_000,
        input_micros_per_mtok: 2_500_000,
        output_micros_per_mtok: 10_000_000,
    },
    CatalogEntry {
        provider: "google",
        model_id: "gemini-2.5-pro",
        context_window: 1_000_000,
        input_micros_per_mtok: 1_250_000,
        output_micros_per_mtok: 10_000_000,
    },
    CatalogEntry {
        provider: "xai",
        model_id: "grok-3",
        context_window: 131_072,
        input_micros_per_mtok: 3_000_000,
        output_micros_per_mtok: 15_000_000,
    },
    CatalogEntry {
        provider: "deepseek",
        model_id: "deepseek-r1",
        context_window: 128_000,
        input_micros_per_mtok: 550_000,
        output_micros_per_mtok: 2_190_000,
    },
    CatalogEntry {
        provider: "mistral",
        model_id: "devstral-small",
        context_window: 128_000,
        input_micros_per_mtok: 100_000,
        output_micros_per_mtok: 300_000,
    },
    CatalogEntry {
        provider: "cerebras",
        model_id: "qwen-3-32b",
        context_window: 131_072,
        input_micros_per_mtok: 400_000,
        output_micros_per_mtok: 800_000,
    },
    CatalogEntry {
        provider: "verda",
        model_id: "qwen3-coder-30b-a3b",
        context_window: 131_072,
        input_micros_per_mtok: 150_000,
        output_micros_per_mtok: 600_000,
    },
    CatalogEntry {
        provider: "ollama",
        model_id: "qwen2.5-coder:7b",
        context_window: 32_768,
        input_micros_per_mtok: 0,
        output_micros_per_mtok: 0,
    },
    CatalogEntry {
        provider: "llama-cpp",
        model_id: "local-gguf",
        context_window: 32_768,
        input_micros_per_mtok: 0,
        output_micros_per_mtok: 0,
    },
    CatalogEntry {
        provider: "mlx-lm",
        model_id: "local-mlx",
        context_window: 32_768,
        input_micros_per_mtok: 0,
        output_micros_per_mtok: 0,
    },
];

/// Offline catalog that reads [`STATIC_PROVIDERS`] and [`STATIC_MODELS`].
#[derive(Clone, Copy, Debug, Default)]
pub struct StaticModelCatalog;

impl StaticModelCatalog {
    /// Creates the default catalog snapshot.
    pub fn new() -> Self {
        Self
    }

    /// Returns the list of all bundled provider identifiers.
    pub fn providers(&self) -> &'static [&'static str] {
        STATIC_PROVIDERS
    }

    /// Returns the list of bundled model entries.
    pub fn models(&self) -> &'static [CatalogEntry] {
        STATIC_MODELS
    }

    /// Returns the provider identifier for a bundled `model_id`.
    pub fn provider_for_model(&self, model_id: &str) -> Option<&'static str> {
        STATIC_MODELS
            .iter()
            .find(|m| m.model_id == model_id)
            .map(|m| m.provider)
    }

    /// Returns the canonical model family for cross-host `Verify` exclusion.
    pub fn family_for_model(&self, model_id: &str) -> Option<&'static str> {
        if model_id.starts_with("claude-") {
            Some("claude")
        } else if model_id.starts_with("gpt-") {
            Some("gpt")
        } else if model_id.starts_with("gemini-") {
            Some("gemini")
        } else if model_id.starts_with("grok-") {
            Some("grok")
        } else if model_id.starts_with("deepseek-") {
            Some("deepseek")
        } else if model_id.starts_with("devstral-") {
            Some("mistral")
        } else if model_id.starts_with("qwen") {
            Some("qwen")
        } else if model_id == "local-gguf" {
            Some("llama")
        } else if model_id == "local-mlx" {
            Some("mlx")
        } else {
            None
        }
    }
}

impl ModelCatalog for StaticModelCatalog {
    fn context_window(&self, model_id: &str) -> Option<u32> {
        STATIC_MODELS
            .iter()
            .find(|m| m.model_id == model_id)
            .map(|m| m.context_window)
    }

    fn price_micros_per_mtok(&self, model_id: &str) -> Option<(u64, u64)> {
        STATIC_MODELS
            .iter()
            .find(|m| m.model_id == model_id)
            .map(|m| (m.input_micros_per_mtok, m.output_micros_per_mtok))
    }

    fn provider_count(&self) -> usize {
        STATIC_PROVIDERS.len()
    }

    fn catalog_digest(&self) -> BlobDigest {
        let mut hasher = Sha256::new();
        for p in STATIC_PROVIDERS {
            hasher.update(p.as_bytes());
            hasher.update(b"\n");
        }
        for m in STATIC_MODELS {
            hasher.update(m.provider.as_bytes());
            hasher.update(b":");
            hasher.update(m.model_id.as_bytes());
            hasher.update(b":");
            hasher.update(m.context_window.to_le_bytes());
            hasher.update(m.input_micros_per_mtok.to_le_bytes());
            hasher.update(m.output_micros_per_mtok.to_le_bytes());
        }
        let digest = hasher.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest);
        BlobDigest(ContentDigest(out))
    }
}
