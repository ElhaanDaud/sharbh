//! Offline `models.dev` snapshot with 42 provider names and 16 model entries.

use crate::{BillingClass, BlobDigest, ModelCatalog, ZdrAssurance};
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

/// Default aggregator, billing, and `ZDR` metadata for one provider (`ADR-0014`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProviderProfile {
    pub provider: &'static str,
    pub is_aggregator: bool,
    pub default_billing: BillingClass,
    pub default_zdr: ZdrAssurance,
}

/// Offline list of 42 provider names (no outbound metadata requests).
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
    "opencode-zen",
    "opencode-go",
    "sharbh-gateway",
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
    CatalogEntry {
        provider: "huggingface",
        model_id: "deepseek-ai/DeepSeek-V3",
        context_window: 128_000,
        input_micros_per_mtok: 270_000,
        output_micros_per_mtok: 1_100_000,
    },
    CatalogEntry {
        provider: "opencode-zen",
        model_id: "opencode-zen/claude-sonnet-4",
        context_window: 200_000,
        input_micros_per_mtok: 3_000_000,
        output_micros_per_mtok: 15_000_000,
    },
    CatalogEntry {
        provider: "opencode-go",
        model_id: "opencode-go/qwen3-coder",
        context_window: 131_072,
        input_micros_per_mtok: 0,
        output_micros_per_mtok: 0,
    },
    CatalogEntry {
        provider: "sharbh-gateway",
        model_id: "sharbh-gateway/qwen3-coder",
        context_window: 131_072,
        input_micros_per_mtok: 0,
        output_micros_per_mtok: 0,
    },
];

/// Returns `true` when `model_id` contains a dynamic aggregator suffix (`:fastest`, `:cheapest`, `:auto`).
pub fn has_dynamic_aggregator_suffix(model_id: &str) -> bool {
    let Some((_, suffix)) = model_id.rsplit_once(':') else {
        return false;
    };
    suffix.eq_ignore_ascii_case("fastest")
        || suffix.eq_ignore_ascii_case("cheapest")
        || suffix.eq_ignore_ascii_case("auto")
}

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

    /// Returns the provider profile metadata (aggregator, billing class, and `ZDR` tier).
    pub fn provider_profile(&self, provider: &str) -> Option<ProviderProfile> {
        let profile = match provider {
            "huggingface" => ProviderProfile {
                provider: "huggingface",
                is_aggregator: true,
                default_billing: BillingClass::MeteredPayg,
                default_zdr: ZdrAssurance::SelfReportedAggregator,
            },
            "openrouter" => ProviderProfile {
                provider: "openrouter",
                is_aggregator: true,
                default_billing: BillingClass::MeteredPayg,
                default_zdr: ZdrAssurance::SelfReportedAggregator,
            },
            "opencode-zen" => ProviderProfile {
                provider: "opencode-zen",
                is_aggregator: true,
                default_billing: BillingClass::MeteredPayg,
                default_zdr: ZdrAssurance::SelfReportedAggregator,
            },
            "opencode-go" => ProviderProfile {
                provider: "opencode-go",
                is_aggregator: true,
                default_billing: BillingClass::QuotaPack,
                default_zdr: ZdrAssurance::Unverified,
            },
            "sharbh-gateway" => ProviderProfile {
                provider: "sharbh-gateway",
                is_aggregator: true,
                default_billing: BillingClass::MeteredPayg,
                default_zdr: ZdrAssurance::ContractualDpaPinned,
            },
            "ollama" | "llama-cpp" | "mlx-lm" | "lm-studio" | "vllm" => {
                if let Some(&name) = STATIC_PROVIDERS.iter().find(|&&p| p == provider) {
                    ProviderProfile {
                        provider: name,
                        is_aggregator: false,
                        default_billing: BillingClass::LocalFree,
                        default_zdr: ZdrAssurance::ContractualDpaPinned,
                    }
                } else {
                    return None;
                }
            }
            other => {
                let &name = STATIC_PROVIDERS.iter().find(|&&p| p == other)?;
                ProviderProfile {
                    provider: name,
                    is_aggregator: false,
                    default_billing: BillingClass::ByokDirect,
                    default_zdr: ZdrAssurance::ContractualDpaPinned,
                }
            }
        };
        Some(profile)
    }

    /// Returns the canonical model family for cross-host `Verify` exclusion.
    ///
    /// Strips any leading `<org>/` namespace segment and trailing `:<tag_or_provider>` suffix.
    pub fn family_for_model(&self, model_id: &str) -> Option<&'static str> {
        let trimmed = model_id.trim();
        let after_org = trimmed
            .rsplit_once('/')
            .map(|(_, name)| name)
            .unwrap_or(trimmed);
        let base = after_org
            .split_once(':')
            .map(|(name, _)| name)
            .unwrap_or(after_org)
            .to_ascii_lowercase();

        if base.starts_with("claude") {
            Some("claude")
        } else if base.starts_with("gpt")
            || base.starts_with("o1")
            || base.starts_with("o3")
            || base.starts_with("o4")
        {
            Some("gpt")
        } else if base.starts_with("gemini") {
            Some("gemini")
        } else if base.starts_with("grok") {
            Some("grok")
        } else if base.starts_with("deepseek") {
            Some("deepseek")
        } else if base.starts_with("mistral")
            || base.starts_with("devstral")
            || base.starts_with("codestral")
        {
            Some("mistral")
        } else if base.starts_with("qwen") {
            Some("qwen")
        } else if base.starts_with("glm") {
            Some("glm")
        } else if base.starts_with("kimi") || base.starts_with("moonshot") {
            Some("kimi")
        } else if base.starts_with("minimax") {
            Some("minimax")
        } else if base.starts_with("llama") || base == "local-gguf" {
            Some("llama")
        } else if base == "local-mlx" {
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
