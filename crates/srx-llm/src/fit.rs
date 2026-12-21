#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust, zero-dependency GGUF v2/v3 header parser and memory fit predictor (`llmfit` supersession).
//!
//! Performs TOCTOU-safe metadata inspection without loading tensor weights or allocating unbounded
//! arrays for large tokenizer vocabularies.

use crate::{LlmError, estimate_model_mib};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const GGUF_MAGIC: &[u8; 4] = b"GGUF";
const MAX_TENSOR_COUNT: u64 = 1_048_576;
const MAX_KV_COUNT: u64 = 65_536;
const MAX_KEY_BYTES: u64 = 1_024;
const MAX_STRING_BYTES: u64 = 1_048_576;
const MAX_ARRAY_LEN: u64 = 1_048_576;
const MAX_ARRAY_NESTING: u8 = 4;
const ONE_MIB_U128: u128 = 1_048_576;
const DENSE_OVERHEAD_MIB: u32 = 256;
const MOE_OVERHEAD_MIB: u32 = 512;
const CTX_LADDER: &[u32] = &[2_048, 4_096, 8_192, 16_384, 32_768];
pub const DEFAULT_BANDWIDTH_GB_S: f64 = 100.0;
const CALIBRATION_SCHEMA_VERSION: u32 = 1;
const MAX_CALIBRATION_RECORDS: usize = 64;
const MAX_CALIBRATION_FILE_BYTES: u64 = 256 * 1024;
const EFFECTIVE_BW_FACTOR: f64 = 0.75;
const MAX_EST_TOK_PER_S: f64 = 10_000.0;

/// Parsed metadata subset from a GGUF v2/v3 file header.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GgufHeaderSummary {
    pub version: u32,
    pub tensor_count: u64,
    pub file_size_bytes: u64,
    pub architecture: String,
    pub name: Option<String>,
    pub file_type: Option<u32>,
    pub quant_label: String,
    pub block_count: Option<u32>,
    pub embedding_length: Option<u32>,
    pub head_count: Option<u32>,
    pub head_count_kv: Option<u32>,
    pub key_length: Option<u32>,
    pub context_length: Option<u32>,
    pub expert_count: Option<u32>,
    pub expert_used_count: Option<u32>,
}

/// Memory-budget fit verdict for a model at a target context length.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FitVerdict {
    FitsComfortably,
    FitsTight,
    TooLarge,
}

/// Memory footprint estimate produced from a GGUF header (or conservative fallback).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FitEstimate {
    pub architecture: String,
    pub quant_label: String,
    pub file_size_bytes: u64,
    pub ctx_tokens: u32,
    pub budget_mib: u32,
    pub weights_mib: u32,
    pub kv_cache_mib: u32,
    pub overhead_mib: u32,
    pub total_mib: u32,
    pub used_header_kv_formula: bool,
    pub recommended_max_ctx: Option<u32>,
    pub verdict: FitVerdict,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_tok_per_s: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calibrated_rss_mib: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calibrated_device: Option<String>,
}

/// One observed peak-RSS and throughput sample persisted in `llm-calibration.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalibrationRecord {
    pub model_key: String,
    pub device: String,
    pub ctx_tokens: u32,
    pub observed_peak_rss_mib: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed_decode_tok_per_s: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed_ttft_ms: Option<f64>,
    pub updated_unix_s: u64,
}

/// Bounded JSON cache of observed per-device headroom and decode measurements.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CalibrationStore {
    pub schema_version: u32,
    pub records: Vec<CalibrationRecord>,
}

impl CalibrationStore {
    /// Returns an empty calibration store using the current schema version.
    pub fn empty() -> Self {
        Self {
            schema_version: CALIBRATION_SCHEMA_VERSION,
            records: Vec::new(),
        }
    }

    /// Loads a calibration store from `path`, rejecting symlinks, non-regular files, and oversized JSON.
    pub fn load(path: &Path) -> Result<Self, LlmError> {
        if path.to_string_lossy().chars().any(char::is_control) {
            return Err(LlmError::TransportFailed {
                detail: "calibration path contains control characters".to_owned(),
            });
        }
        let link_meta = match std::fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::empty()),
            Err(e) => {
                return Err(LlmError::TransportFailed {
                    detail: format!("stat calibration {}: {e}", path.display()),
                });
            }
        };
        if link_meta.file_type().is_symlink() || !link_meta.file_type().is_file() {
            return Err(LlmError::TransportFailed {
                detail: format!(
                    "calibration {} must be a regular non-symlink file",
                    path.display()
                ),
            });
        }
        let file = open_calibration_nofollow(path)?;
        let file_meta = file.metadata().map_err(|e| LlmError::TransportFailed {
            detail: format!("metadata calibration {}: {e}", path.display()),
        })?;
        if !file_meta.file_type().is_file() {
            return Err(LlmError::TransportFailed {
                detail: format!(
                    "opened calibration {} is not a regular file",
                    path.display()
                ),
            });
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if (file_meta.dev(), file_meta.ino()) != (link_meta.dev(), link_meta.ino()) {
                return Err(LlmError::TransportFailed {
                    detail: format!(
                        "calibration {} changed between stat and open",
                        path.display()
                    ),
                });
            }
        }
        if file_meta.len() > MAX_CALIBRATION_FILE_BYTES {
            return Err(LlmError::TransportFailed {
                detail: format!(
                    "calibration {} exceeds cap {MAX_CALIBRATION_FILE_BYTES} bytes",
                    path.display()
                ),
            });
        }
        let mut buf = Vec::new();
        file.take(MAX_CALIBRATION_FILE_BYTES + 1)
            .read_to_end(&mut buf)
            .map_err(|e| LlmError::TransportFailed {
                detail: format!("read calibration {}: {e}", path.display()),
            })?;
        if buf.len() as u64 > MAX_CALIBRATION_FILE_BYTES {
            return Err(LlmError::TransportFailed {
                detail: format!(
                    "calibration {} exceeds cap {MAX_CALIBRATION_FILE_BYTES} bytes",
                    path.display()
                ),
            });
        }
        let store: Self = serde_json::from_slice(&buf).map_err(|e| LlmError::TransportFailed {
            detail: format!("parse calibration {}: {e}", path.display()),
        })?;
        Ok(store)
    }

    /// Atomically persists the store to `path` with mode `0600` (and parent mode `0700` on Unix).
    pub fn save(&self, path: &Path) -> Result<(), LlmError> {
        if path.to_string_lossy().chars().any(char::is_control) {
            return Err(LlmError::TransportFailed {
                detail: "calibration path contains control characters".to_owned(),
            });
        }
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        if parent.exists() {
            let pm = std::fs::symlink_metadata(parent).map_err(|e| LlmError::TransportFailed {
                detail: format!("stat calibration dir {}: {e}", parent.display()),
            })?;
            if pm.file_type().is_symlink() || !pm.file_type().is_dir() {
                return Err(LlmError::TransportFailed {
                    detail: format!(
                        "calibration dir {} must be a non-symlink directory",
                        parent.display()
                    ),
                });
            }
        } else {
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                std::fs::DirBuilder::new()
                    .recursive(true)
                    .mode(0o700)
                    .create(parent)
                    .map_err(|e| LlmError::TransportFailed {
                        detail: format!("create calibration dir {}: {e}", parent.display()),
                    })?;
            }
            #[cfg(not(unix))]
            {
                std::fs::create_dir_all(parent).map_err(|e| LlmError::TransportFailed {
                    detail: format!("create calibration dir {}: {e}", parent.display()),
                })?;
            }
        }
        if let Ok(tm) = std::fs::symlink_metadata(path)
            && (tm.file_type().is_symlink() || !tm.file_type().is_file())
        {
            return Err(LlmError::TransportFailed {
                detail: format!(
                    "calibration target {} must be a regular non-symlink file",
                    path.display()
                ),
            });
        }

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp_name = format!(".llm-calibration.{}.{nanos}.tmp", std::process::id());
        let tmp_path = parent.join(tmp_name);

        let mut normalized = self.clone();
        normalized.schema_version = CALIBRATION_SCHEMA_VERSION;
        if normalized.records.len() > MAX_CALIBRATION_RECORDS {
            normalized
                .records
                .sort_by_key(|r| std::cmp::Reverse(r.updated_unix_s));
            normalized.records.truncate(MAX_CALIBRATION_RECORDS);
        }
        let encoded =
            serde_json::to_vec_pretty(&normalized).map_err(|e| LlmError::TransportFailed {
                detail: format!("serialize calibration: {e}"),
            })?;

        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut tmp_file = opts
            .open(&tmp_path)
            .map_err(|e| LlmError::TransportFailed {
                detail: format!("create temp calibration {}: {e}", tmp_path.display()),
            })?;
        let write_res = tmp_file
            .write_all(&encoded)
            .and_then(|()| tmp_file.sync_all());
        drop(tmp_file);
        if let Err(e) = write_res {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(LlmError::TransportFailed {
                detail: format!("write temp calibration {}: {e}", tmp_path.display()),
            });
        }
        if let Err(e) = std::fs::rename(&tmp_path, path) {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(LlmError::TransportFailed {
                detail: format!("rename calibration {}: {e}", path.display()),
            });
        }
        Ok(())
    }

    /// Inserts or replaces a record matching `(model_key, device, ctx_tokens)` and enforces LRU cap.
    pub fn upsert(&mut self, rec: CalibrationRecord) {
        self.schema_version = CALIBRATION_SCHEMA_VERSION;
        if let Some(existing) = self.records.iter_mut().find(|r| {
            r.model_key == rec.model_key && r.device == rec.device && r.ctx_tokens == rec.ctx_tokens
        }) {
            *existing = rec;
        } else {
            self.records.push(rec);
        }
        if self.records.len() > MAX_CALIBRATION_RECORDS {
            self.records
                .sort_by_key(|r| std::cmp::Reverse(r.updated_unix_s));
            self.records.truncate(MAX_CALIBRATION_RECORDS);
        }
    }

    /// Finds the best matching record for `(model_key, device, ctx_tokens)`.
    pub fn find(
        &self,
        model_key: &str,
        device: Option<&str>,
        ctx_tokens: u32,
    ) -> Option<&CalibrationRecord> {
        if let Some(dev) = device {
            if let Some(exact) = self
                .records
                .iter()
                .find(|r| r.model_key == model_key && r.device == dev && r.ctx_tokens == ctx_tokens)
            {
                return Some(exact);
            }
            return self
                .records
                .iter()
                .filter(|r| r.model_key == model_key && r.device == dev)
                .max_by_key(|r| r.updated_unix_s);
        }
        if let Some(exact) = self
            .records
            .iter()
            .filter(|r| r.model_key == model_key && r.ctx_tokens == ctx_tokens)
            .max_by_key(|r| r.updated_unix_s)
        {
            return Some(exact);
        }
        self.records
            .iter()
            .filter(|r| r.model_key == model_key)
            .max_by_key(|r| r.updated_unix_s)
    }
}

/// Returns the default OS cache path for `llm-calibration.json`.
pub fn default_calibration_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("srx").join("llm-calibration.json"));
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME")
            && !home.is_empty()
        {
            return Some(
                PathBuf::from(home)
                    .join("Library")
                    .join("Caches")
                    .join("srx")
                    .join("llm-calibration.json"),
            );
        }
        None
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Ok(home) = std::env::var("HOME")
            && !home.is_empty()
        {
            return Some(
                PathBuf::from(home)
                    .join(".cache")
                    .join("srx")
                    .join("llm-calibration.json"),
            );
        }
        None
    }
    #[cfg(windows)]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA")
            && !local.is_empty()
        {
            return Some(
                PathBuf::from(local)
                    .join("srx")
                    .join("llm-calibration.json"),
            );
        }
        None
    }
}

/// Derives a stable cache key from a CAS `<sha256>/model.gguf` path or basename + size.
pub fn model_key(path: &Path, file_size_bytes: u64) -> String {
    if let Some(parent_name) = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        && parent_name.len() == 64
        && parent_name.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return format!("sha256:{}", parent_name.to_ascii_lowercase());
    }
    let base = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");
    format!("file:{base}:{file_size_bytes}")
}

/// Estimates decode tokens/second from weight size and memory bandwidth (75% efficiency factor).
pub fn estimate_tok_per_s(file_size_bytes: u64, bandwidth_gb_s: f64) -> Option<f64> {
    if file_size_bytes == 0 || !bandwidth_gb_s.is_finite() || bandwidth_gb_s <= 0.0 {
        return None;
    }
    let model_gb = (file_size_bytes as f64) / 1_000_000_000.0;
    let raw = (bandwidth_gb_s * EFFECTIVE_BW_FACTOR) / model_gb;
    if !raw.is_finite() || raw <= 0.0 {
        return None;
    }
    Some((raw.min(MAX_EST_TOK_PER_S) * 100.0).round() / 100.0)
}

/// Loads `cal_path`, upserts one observed measurement for `model_path`, and saves atomically.
pub fn record_calibration(
    cal_path: &Path,
    model_path: &Path,
    device: &str,
    ctx_tokens: u32,
    observed_peak_rss_mib: u32,
    observed_decode_tok_per_s: Option<f64>,
    observed_ttft_ms: Option<f64>,
) -> Result<CalibrationRecord, LlmError> {
    let meta = std::fs::symlink_metadata(model_path).map_err(|e| LlmError::TransportFailed {
        detail: format!("stat model {}: {e}", model_path.display()),
    })?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(LlmError::TransportFailed {
            detail: format!(
                "model {} must be a regular non-symlink file",
                model_path.display()
            ),
        });
    }
    let key = model_key(model_path, meta.len());
    let now_s = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let rec = CalibrationRecord {
        model_key: key,
        device: device.to_ascii_lowercase(),
        ctx_tokens,
        observed_peak_rss_mib,
        observed_decode_tok_per_s: observed_decode_tok_per_s.filter(|v| v.is_finite() && *v > 0.0),
        observed_ttft_ms: observed_ttft_ms.filter(|v| v.is_finite() && *v >= 0.0),
        updated_unix_s: now_s,
    };
    let mut store = CalibrationStore::load(cal_path)?;
    store.upsert(rec.clone());
    store.save(cal_path)?;
    Ok(rec)
}

fn open_calibration_nofollow(path: &Path) -> Result<File, LlmError> {
    #[cfg(unix)]
    {
        use rustix::fs::{Mode, OFlags, openat};
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let name = path.file_name().ok_or_else(|| LlmError::TransportFailed {
            detail: "calibration path missing file name".to_owned(),
        })?;
        let dir_fd = openat(
            rustix::fs::CWD,
            parent,
            OFlags::RDONLY | OFlags::DIRECTORY,
            Mode::empty(),
        )
        .map_err(|e| LlmError::TransportFailed {
            detail: format!("open calibration dir {}: {e}", parent.display()),
        })?;
        let fd = openat(
            &dir_fd,
            name,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK,
            Mode::empty(),
        )
        .map_err(|e| LlmError::TransportFailed {
            detail: format!("open calibration {}: {e}", path.display()),
        })?;
        Ok(File::from(fd))
    }
    #[cfg(not(unix))]
    {
        File::open(path).map_err(|e| LlmError::TransportFailed {
            detail: format!("open calibration {}: {e}", path.display()),
        })
    }
}

/// Maps standard GGML `LLAMA_FTYPE` IDs to human-readable quantization labels.
pub fn quant_label(file_type: u32) -> &'static str {
    match file_type {
        0 => "F32",
        1 => "F16",
        2 => "Q4_0",
        3 => "Q4_1",
        7 => "Q8_0",
        8 => "Q5_0",
        9 => "Q5_1",
        10 => "Q2_K",
        11 => "Q3_K_S",
        12 => "Q3_K_M",
        13 => "Q3_K_L",
        14 => "Q4_K_S",
        15 => "Q4_K_M",
        16 => "Q5_K_S",
        17 => "Q5_K_M",
        18 => "Q6_K",
        19 => "IQ2_XXS",
        20 => "IQ2_XS",
        21 => "Q2_K_S",
        22 => "IQ3_XS",
        23 => "IQ3_XXS",
        24 => "IQ1_S",
        25 => "IQ4_NL",
        26 => "IQ3_S",
        27 => "IQ3_M",
        28 => "IQ2_S",
        29 => "IQ2_M",
        30 => "IQ4_XS",
        31 => "IQ1_M",
        32 => "BF16",
        _ => "unknown",
    }
}

/// Parses a GGUF v2/v3 file header safely without loading weights or large tokenizer arrays.
pub fn parse_gguf_header(path: &Path) -> Result<GgufHeaderSummary, LlmError> {
    if path.to_string_lossy().chars().any(char::is_control) {
        return Err(LlmError::TransportFailed {
            detail: "gguf path contains control characters".to_owned(),
        });
    }
    let link_meta = std::fs::symlink_metadata(path).map_err(|e| LlmError::TransportFailed {
        detail: format!("stat gguf {}: {e}", path.display()),
    })?;
    if link_meta.file_type().is_symlink() || !link_meta.file_type().is_file() {
        return Err(LlmError::TransportFailed {
            detail: format!("gguf {} must be a regular non-symlink file", path.display()),
        });
    }
    let file = File::open(path).map_err(|e| LlmError::TransportFailed {
        detail: format!("open gguf {}: {e}", path.display()),
    })?;
    let file_meta = file.metadata().map_err(|e| LlmError::TransportFailed {
        detail: format!("metadata gguf {}: {e}", path.display()),
    })?;
    if !file_meta.file_type().is_file() {
        return Err(LlmError::TransportFailed {
            detail: format!("opened gguf {} is not a regular file", path.display()),
        });
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (file_meta.dev(), file_meta.ino()) != (link_meta.dev(), link_meta.ino()) {
            return Err(LlmError::TransportFailed {
                detail: format!("gguf {} changed between stat and open", path.display()),
            });
        }
    }
    let file_size_bytes = file_meta.len();
    let mut reader = BufReader::new(file);

    let mut magic = [0u8; 4];
    read_exact_err(&mut reader, &mut magic, "gguf magic")?;
    if &magic != GGUF_MAGIC {
        return Err(LlmError::TransportFailed {
            detail: "file is missing 4-byte GGUF magic".to_owned(),
        });
    }
    let version = read_u32(&mut reader, "gguf version")?;
    if !(2..=3).contains(&version) {
        return Err(LlmError::TransportFailed {
            detail: format!("unsupported gguf version {version} (expected 2 or 3)"),
        });
    }
    let tensor_count = read_u64(&mut reader, "gguf tensor_count")?;
    if tensor_count > MAX_TENSOR_COUNT {
        return Err(LlmError::TransportFailed {
            detail: format!("gguf tensor_count {tensor_count} exceeds cap {MAX_TENSOR_COUNT}"),
        });
    }
    let kv_count = read_u64(&mut reader, "gguf kv_count")?;
    if kv_count > MAX_KV_COUNT {
        return Err(LlmError::TransportFailed {
            detail: format!("gguf kv_count {kv_count} exceeds cap {MAX_KV_COUNT}"),
        });
    }

    let mut architecture: Option<String> = None;
    let mut name: Option<String> = None;
    let mut file_type: Option<u32> = None;
    let mut arch_fields: Vec<(String, u32)> = Vec::new();

    for _ in 0..kv_count {
        let key = read_string(&mut reader, MAX_KEY_BYTES, "gguf metadata key")?;
        let vtype = read_u32(&mut reader, "gguf metadata value type")?;
        if key == "general.architecture" && vtype == 8 {
            let val = read_string(&mut reader, MAX_KEY_BYTES, "general.architecture")?;
            architecture = Some(val.to_ascii_lowercase());
        } else if key == "general.name" && vtype == 8 {
            let val = read_string(&mut reader, MAX_KEY_BYTES, "general.name")?;
            name = Some(val);
        } else if key == "general.file_type" {
            if let Some(ft) = read_int_as_u32(&mut reader, vtype)? {
                file_type = Some(ft);
            } else {
                skip_value(&mut reader, vtype, 0)?;
            }
        } else if is_interesting_arch_suffix(&key) {
            if let Some(n) = read_int_as_u32(&mut reader, vtype)? {
                arch_fields.push((key, n));
            } else {
                skip_value(&mut reader, vtype, 0)?;
            }
        } else {
            skip_value(&mut reader, vtype, 0)?;
        }
    }

    let arch = architecture.unwrap_or_else(|| "unknown".to_owned());
    let find_arch_u32 = |suffix: &str| -> Option<u32> {
        let full = format!("{arch}.{suffix}");
        arch_fields
            .iter()
            .find(|(k, _)| *k == full)
            .map(|(_, v)| *v)
            .or_else(|| {
                arch_fields
                    .iter()
                    .find(|(k, _)| k.ends_with(&format!(".{suffix}")))
                    .map(|(_, v)| *v)
            })
    };

    let block_count = find_arch_u32("block_count");
    let embedding_length = find_arch_u32("embedding_length");
    let head_count = find_arch_u32("attention.head_count");
    let head_count_kv = find_arch_u32("attention.head_count_kv");
    let key_length = find_arch_u32("attention.key_length");
    let context_length = find_arch_u32("context_length");
    let expert_count = find_arch_u32("expert_count");
    let expert_used_count = find_arch_u32("expert_used_count");

    let q_label = file_type.map_or("unknown", quant_label).to_owned();
    Ok(GgufHeaderSummary {
        version,
        tensor_count,
        file_size_bytes,
        architecture: arch,
        name,
        file_type,
        quant_label: q_label,
        block_count,
        embedding_length,
        head_count,
        head_count_kv,
        key_length,
        context_length,
        expert_count,
        expert_used_count,
    })
}

/// Computes memory footprint and verdict from a parsed [`GgufHeaderSummary`].
pub fn predict_fit_from_summary(
    summary: &GgufHeaderSummary,
    ctx_tokens: u32,
    budget_mib: u32,
) -> FitEstimate {
    let (weights_mib, kv_cache_mib, overhead_mib, total_mib, used_header_kv_formula) =
        compute_footprint(summary, ctx_tokens);
    let verdict = classify_verdict(total_mib, budget_mib);

    let max_ctx_cap = summary.context_length.filter(|&c| c > 0);
    let mut recommended_max_ctx = None;
    for &candidate in CTX_LADDER {
        let effective = max_ctx_cap.map_or(candidate, |cap| candidate.min(cap));
        let (_, _, _, cand_total, _) = compute_footprint(summary, effective);
        if cand_total <= budget_mib {
            recommended_max_ctx = Some(match recommended_max_ctx {
                Some(prev) if prev >= effective => prev,
                _ => effective,
            });
        }
    }

    FitEstimate {
        architecture: summary.architecture.clone(),
        quant_label: summary.quant_label.clone(),
        file_size_bytes: summary.file_size_bytes,
        ctx_tokens,
        budget_mib,
        weights_mib,
        kv_cache_mib,
        overhead_mib,
        total_mib,
        used_header_kv_formula,
        recommended_max_ctx,
        verdict,
        estimated_tok_per_s: estimate_tok_per_s(summary.file_size_bytes, DEFAULT_BANDWIDTH_GB_S),
        calibrated_rss_mib: None,
        calibrated_device: None,
    }
}

/// Parses `path` and computes a [`FitEstimate`] for `ctx_tokens` against `budget_mib`.
pub fn predict_fit(path: &Path, ctx_tokens: u32, budget_mib: u32) -> Result<FitEstimate, LlmError> {
    let summary = parse_gguf_header(path)?;
    Ok(predict_fit_from_summary(&summary, ctx_tokens, budget_mib))
}

/// Parses `path` and applies memory bandwidth and optional observed calibration overrides.
pub fn predict_fit_calibrated(
    path: &Path,
    ctx_tokens: u32,
    budget_mib: u32,
    bandwidth_gb_s: f64,
    device: Option<&str>,
    store: Option<&CalibrationStore>,
) -> Result<FitEstimate, LlmError> {
    let summary = parse_gguf_header(path)?;
    let mut est = predict_fit_from_summary(&summary, ctx_tokens, budget_mib);
    est.estimated_tok_per_s = estimate_tok_per_s(summary.file_size_bytes, bandwidth_gb_s);
    if let Some(cal) = store {
        let key = model_key(path, summary.file_size_bytes);
        if let Some(rec) = cal.find(&key, device, ctx_tokens) {
            est.calibrated_rss_mib = Some(rec.observed_peak_rss_mib);
            est.calibrated_device = Some(rec.device.clone());
            // Fail-safe upper bound: never under-report observed peak RSS.
            est.total_mib = est.total_mib.max(rec.observed_peak_rss_mib);
            est.verdict = classify_verdict(est.total_mib, budget_mib);
            est.estimated_tok_per_s = rec.observed_decode_tok_per_s.or(est.estimated_tok_per_s);
        }
    }
    Ok(est)
}

fn compute_footprint(summary: &GgufHeaderSummary, ctx_tokens: u32) -> (u32, u32, u32, u32, bool) {
    if let (Some(blocks), Some(emb), Some(heads)) = (
        summary.block_count.filter(|&v| v > 0),
        summary.embedding_length.filter(|&v| v > 0),
        summary.head_count.filter(|&v| v > 0),
    ) && let Some(head_dim) = summary
        .key_length
        .filter(|&k| k > 0)
        .or_else(|| (emb / heads > 0).then_some(emb / heads))
    {
        let kv_heads = summary.head_count_kv.filter(|&k| k > 0).unwrap_or(heads);
        // FP16 K + V cache: 2 (K,V) * blocks * kv_heads * head_dim * ctx_tokens * 2 bytes/elem.
        let kv_bytes = 2u128
            .saturating_mul(u128::from(blocks))
            .saturating_mul(u128::from(kv_heads))
            .saturating_mul(u128::from(head_dim))
            .saturating_mul(u128::from(ctx_tokens))
            .saturating_mul(2);
        let kv_mib = u32::try_from(kv_bytes.div_ceil(ONE_MIB_U128)).unwrap_or(u32::MAX);
        let weights_mib = u32::try_from(u128::from(summary.file_size_bytes).div_ceil(ONE_MIB_U128))
            .unwrap_or(u32::MAX);
        let overhead_mib = if summary.expert_count.unwrap_or(0) > 1 {
            MOE_OVERHEAD_MIB
        } else {
            DENSE_OVERHEAD_MIB
        };
        let total_mib = weights_mib
            .saturating_add(kv_mib)
            .saturating_add(overhead_mib);
        return (weights_mib, kv_mib, overhead_mib, total_mib, true);
    }

    let total_mib = estimate_model_mib(summary.file_size_bytes, ctx_tokens);
    let weights_mib = u32::try_from(u128::from(summary.file_size_bytes).div_ceil(ONE_MIB_U128))
        .unwrap_or(u32::MAX);
    let kv_mib =
        u32::try_from(u64::from(ctx_tokens.div_ceil(1_024)).saturating_mul(64)).unwrap_or(u32::MAX);
    let overhead_mib = total_mib.saturating_sub(weights_mib.saturating_add(kv_mib));
    (weights_mib, kv_mib, overhead_mib, total_mib, false)
}

fn classify_verdict(total_mib: u32, budget_mib: u32) -> FitVerdict {
    let total = u128::from(total_mib);
    let budget = u128::from(budget_mib);
    if total.saturating_mul(5) <= budget.saturating_mul(4) {
        FitVerdict::FitsComfortably
    } else if total <= budget {
        FitVerdict::FitsTight
    } else {
        FitVerdict::TooLarge
    }
}

fn is_interesting_arch_suffix(key: &str) -> bool {
    key.ends_with(".block_count")
        || key.ends_with(".embedding_length")
        || key.ends_with(".attention.head_count")
        || key.ends_with(".attention.head_count_kv")
        || key.ends_with(".attention.key_length")
        || key.ends_with(".context_length")
        || key.ends_with(".expert_count")
        || key.ends_with(".expert_used_count")
}

fn read_exact_err<R: Read>(r: &mut R, buf: &mut [u8], label: &str) -> Result<(), LlmError> {
    r.read_exact(buf).map_err(|e| LlmError::TransportFailed {
        detail: format!("read {label}: {e}"),
    })
}

fn read_u32<R: Read>(r: &mut R, label: &str) -> Result<u32, LlmError> {
    let mut b = [0u8; 4];
    read_exact_err(r, &mut b, label)?;
    Ok(u32::from_le_bytes(b))
}

fn read_u64<R: Read>(r: &mut R, label: &str) -> Result<u64, LlmError> {
    let mut b = [0u8; 8];
    read_exact_err(r, &mut b, label)?;
    Ok(u64::from_le_bytes(b))
}

fn read_string<R: Read>(r: &mut R, cap: u64, label: &str) -> Result<String, LlmError> {
    let len = read_u64(r, label)?;
    if len > cap {
        return Err(LlmError::TransportFailed {
            detail: format!("{label} length {len} exceeds cap {cap}"),
        });
    }
    let len_usize = usize::try_from(len).map_err(|_| LlmError::TransportFailed {
        detail: format!("{label} length overflow"),
    })?;
    let mut buf = vec![0u8; len_usize];
    read_exact_err(r, &mut buf, label)?;
    String::from_utf8(buf).map_err(|e| LlmError::TransportFailed {
        detail: format!("invalid utf8 in {label}: {e}"),
    })
}

fn read_int_as_u32<R: Read>(r: &mut R, vtype: u32) -> Result<Option<u32>, LlmError> {
    match vtype {
        0 => {
            let mut b = [0u8; 1];
            read_exact_err(r, &mut b, "u8")?;
            Ok(Some(u32::from(b[0])))
        }
        1 => {
            let mut b = [0u8; 1];
            read_exact_err(r, &mut b, "i8")?;
            Ok(u32::try_from(b[0] as i8).ok())
        }
        2 => {
            let mut b = [0u8; 2];
            read_exact_err(r, &mut b, "u16")?;
            Ok(Some(u32::from(u16::from_le_bytes(b))))
        }
        3 => {
            let mut b = [0u8; 2];
            read_exact_err(r, &mut b, "i16")?;
            Ok(u32::try_from(i16::from_le_bytes(b)).ok())
        }
        4 => Ok(Some(read_u32(r, "u32")?)),
        5 => {
            let mut b = [0u8; 4];
            read_exact_err(r, &mut b, "i32")?;
            Ok(u32::try_from(i32::from_le_bytes(b)).ok())
        }
        10 => Ok(u32::try_from(read_u64(r, "u64")?).ok()),
        11 => {
            let mut b = [0u8; 8];
            read_exact_err(r, &mut b, "i64")?;
            Ok(u32::try_from(i64::from_le_bytes(b)).ok())
        }
        _ => Ok(None),
    }
}

fn fixed_scalar_bytes(vtype: u32) -> Option<u64> {
    match vtype {
        0 | 1 | 7 => Some(1), // u8, i8, bool
        2 | 3 => Some(2),     // u16, i16
        4..=6 => Some(4),     // u32, i32, f32
        10..=12 => Some(8),   // u64, i64, f64
        _ => None,
    }
}

fn skip_bytes<R: Read + Seek>(r: &mut R, len: u64, label: &str) -> Result<(), LlmError> {
    if len == 0 {
        return Ok(());
    }
    let delta = i64::try_from(len).map_err(|_| LlmError::TransportFailed {
        detail: format!("{label} skip overflow"),
    })?;
    r.seek(SeekFrom::Current(delta))
        .map(|_| ())
        .map_err(|e| LlmError::TransportFailed {
            detail: format!("skip {label}: {e}"),
        })
}

fn skip_value<R: Read + Seek>(r: &mut R, vtype: u32, depth: u8) -> Result<(), LlmError> {
    if let Some(n) = fixed_scalar_bytes(vtype) {
        return skip_bytes(r, n, "scalar");
    }
    match vtype {
        8 => {
            let len = read_u64(r, "string len")?;
            if len > MAX_STRING_BYTES {
                return Err(LlmError::TransportFailed {
                    detail: format!("gguf string length {len} exceeds cap {MAX_STRING_BYTES}"),
                });
            }
            skip_bytes(r, len, "string")
        }
        9 => {
            if depth >= MAX_ARRAY_NESTING {
                return Err(LlmError::TransportFailed {
                    detail: "gguf array nesting exceeds cap".to_owned(),
                });
            }
            let elem_type = read_u32(r, "array elem type")?;
            let count = read_u64(r, "array count")?;
            if count > MAX_ARRAY_LEN {
                return Err(LlmError::TransportFailed {
                    detail: format!("gguf array length {count} exceeds cap {MAX_ARRAY_LEN}"),
                });
            }
            if let Some(sz) = fixed_scalar_bytes(elem_type) {
                let total = count
                    .checked_mul(sz)
                    .ok_or_else(|| LlmError::TransportFailed {
                        detail: "gguf array byte length overflow".to_owned(),
                    })?;
                return skip_bytes(r, total, "array");
            }
            for _ in 0..count {
                skip_value(r, elem_type, depth + 1)?;
            }
            Ok(())
        }
        other => Err(LlmError::TransportFailed {
            detail: format!("unknown gguf value type {other}"),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CalibrationRecord, CalibrationStore, FitVerdict, MAX_CALIBRATION_RECORDS,
        estimate_tok_per_s, model_key, parse_gguf_header, predict_fit_calibrated,
        predict_fit_from_summary, quant_label,
    };
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_path(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!("srx-fit-{tag}-{}-{nanos}.gguf", std::process::id()))
    }

    fn push_str(out: &mut Vec<u8>, s: &str) {
        out.extend_from_slice(&(s.len() as u64).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
    }

    fn push_kv_str(out: &mut Vec<u8>, k: &str, v: &str) {
        push_str(out, k);
        out.extend_from_slice(&8u32.to_le_bytes());
        push_str(out, v);
    }

    fn push_kv_u32(out: &mut Vec<u8>, k: &str, v: u32) {
        push_str(out, k);
        out.extend_from_slice(&4u32.to_le_bytes());
        out.extend_from_slice(&v.to_le_bytes());
    }

    fn push_kv_str_array(out: &mut Vec<u8>, k: &str, vals: &[&str]) {
        push_str(out, k);
        out.extend_from_slice(&9u32.to_le_bytes());
        out.extend_from_slice(&8u32.to_le_bytes());
        out.extend_from_slice(&(vals.len() as u64).to_le_bytes());
        for v in vals {
            push_str(out, v);
        }
    }

    fn write_synthetic_gguf(
        path: &PathBuf,
        version: u32,
        tensor_count: u64,
        kvs: &[(&str, KvVal<'_>)],
    ) {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"GGUF");
        buf.extend_from_slice(&version.to_le_bytes());
        buf.extend_from_slice(&tensor_count.to_le_bytes());
        buf.extend_from_slice(&(kvs.len() as u64).to_le_bytes());
        for (k, v) in kvs {
            match v {
                KvVal::Str(s) => push_kv_str(&mut buf, k, s),
                KvVal::U32(n) => push_kv_u32(&mut buf, k, *n),
                KvVal::StrArr(arr) => push_kv_str_array(&mut buf, k, arr),
            }
        }
        std::fs::write(path, &buf).unwrap_or_else(|e| panic!("write gguf: {e}"));
    }

    enum KvVal<'a> {
        Str(&'a str),
        U32(u32),
        StrArr(&'a [&'a str]),
    }

    #[test]
    fn parses_dense_llama3_8b_header_and_computes_exact_kv_cache() {
        let p = tmp_path("llama3");
        write_synthetic_gguf(
            &p,
            3,
            291,
            &[
                ("general.architecture", KvVal::Str("llama")),
                ("general.name", KvVal::Str("Llama-3-8B-Instruct")),
                ("general.file_type", KvVal::U32(15)),
                ("llama.block_count", KvVal::U32(32)),
                ("llama.embedding_length", KvVal::U32(4096)),
                ("llama.attention.head_count", KvVal::U32(32)),
                ("llama.attention.head_count_kv", KvVal::U32(8)),
                ("llama.context_length", KvVal::U32(8192)),
                (
                    "tokenizer.ggml.tokens",
                    KvVal::StrArr(&["<|bos|>", "hello", "world"]),
                ),
            ],
        );

        let mut summary = parse_gguf_header(&p).unwrap_or_else(|e| panic!("parse: {e}"));
        let _ = std::fs::remove_file(&p);
        assert_eq!(summary.version, 3);
        assert_eq!(summary.tensor_count, 291);
        assert_eq!(summary.architecture, "llama");
        assert_eq!(summary.name.as_deref(), Some("Llama-3-8B-Instruct"));
        assert_eq!(summary.quant_label, "Q4_K_M");
        assert_eq!(quant_label(15), "Q4_K_M");

        // Simulate a 4 GiB Q4_K_M weight file: 4096 + 1024 (8K KV) + 256 (dense) = 5376 MiB.
        summary.file_size_bytes = 4 * 1024 * 1024 * 1024;
        let tight = predict_fit_from_summary(&summary, 8_192, 6_000);
        assert!(tight.used_header_kv_formula);
        assert_eq!(tight.weights_mib, 4_096);
        assert_eq!(tight.kv_cache_mib, 1_024);
        assert_eq!(tight.overhead_mib, 256);
        assert_eq!(tight.total_mib, 5_376);
        assert_eq!(tight.verdict, FitVerdict::FitsTight);
        assert_eq!(tight.recommended_max_ctx, Some(8_192));

        let comfy = predict_fit_from_summary(&summary, 8_192, 7_000);
        assert_eq!(comfy.verdict, FitVerdict::FitsComfortably);

        // At 4800 MiB budget, 8K (5376) is too large, but 2K (4096+256+256=4608) fits.
        let too_large = predict_fit_from_summary(&summary, 8_192, 4_800);
        assert_eq!(too_large.verdict, FitVerdict::TooLarge);
        assert_eq!(too_large.recommended_max_ctx, Some(2_048));
    }

    #[test]
    fn moe_header_uses_512_mib_overhead() {
        let p = tmp_path("moe");
        write_synthetic_gguf(
            &p,
            2,
            512,
            &[
                ("general.architecture", KvVal::Str("qwen2moe")),
                ("general.file_type", KvVal::U32(14)),
                ("qwen2moe.block_count", KvVal::U32(24)),
                ("qwen2moe.embedding_length", KvVal::U32(2048)),
                ("qwen2moe.attention.head_count", KvVal::U32(16)),
                ("qwen2moe.attention.head_count_kv", KvVal::U32(4)),
                ("qwen2moe.expert_count", KvVal::U32(8)),
                ("qwen2moe.expert_used_count", KvVal::U32(2)),
            ],
        );
        let summary = parse_gguf_header(&p).unwrap_or_else(|e| panic!("parse moe: {e}"));
        let _ = std::fs::remove_file(&p);
        assert_eq!(summary.expert_count, Some(8));
        assert_eq!(summary.expert_used_count, Some(2));
        let est = predict_fit_from_summary(&summary, 2_048, 8_192);
        assert!(est.used_header_kv_formula);
        assert_eq!(est.overhead_mib, 512);
    }

    #[test]
    fn qwen3_key_length_overrides_embedding_div_heads() {
        let p = tmp_path("qwen3-kl");
        write_synthetic_gguf(
            &p,
            3,
            399,
            &[
                ("general.architecture", KvVal::Str("qwen3")),
                ("general.file_type", KvVal::U32(15)),
                ("qwen3.block_count", KvVal::U32(36)),
                ("qwen3.embedding_length", KvVal::U32(2560)),
                ("qwen3.attention.head_count", KvVal::U32(32)),
                ("qwen3.attention.head_count_kv", KvVal::U32(8)),
                ("qwen3.attention.key_length", KvVal::U32(128)),
                ("qwen3.context_length", KvVal::U32(32_768)),
            ],
        );
        let summary = parse_gguf_header(&p).unwrap_or_else(|e| panic!("parse qwen3: {e}"));
        let _ = std::fs::remove_file(&p);
        assert_eq!(summary.architecture, "qwen3");
        assert_eq!(summary.key_length, Some(128));
        // 2 * 36 * 8 * 128 * 8192 * 2 bytes = 1_207_959_552 bytes = 1_152 MiB (not 720 MiB).
        let est = predict_fit_from_summary(&summary, 8_192, 8_192);
        assert!(est.used_header_kv_formula);
        assert_eq!(est.kv_cache_mib, 1_152);
    }

    #[test]
    fn rejects_adversarial_and_malformed_headers() {
        // Control char path.
        assert!(parse_gguf_header(&PathBuf::from("/tmp/bad\nname.gguf")).is_err());

        // Bad magic.
        let p = tmp_path("bad-magic");
        std::fs::write(&p, b"NOPE\x03\x00\x00\x00").unwrap_or_default();
        assert!(parse_gguf_header(&p).is_err());
        let _ = std::fs::remove_file(&p);

        // Bad version.
        let p = tmp_path("bad-ver");
        write_synthetic_gguf(&p, 99, 0, &[]);
        assert!(parse_gguf_header(&p).is_err());
        let _ = std::fs::remove_file(&p);

        // Huge tensor_count.
        let p = tmp_path("huge-tensors");
        write_synthetic_gguf(&p, 3, u64::MAX, &[]);
        assert!(parse_gguf_header(&p).is_err());
        let _ = std::fs::remove_file(&p);

        // Huge kv_count.
        let p = tmp_path("huge-kv");
        let mut raw = b"GGUF\x03\x00\x00\x00".to_vec();
        raw.extend_from_slice(&0u64.to_le_bytes());
        raw.extend_from_slice(&1_000_000u64.to_le_bytes());
        std::fs::write(&p, &raw).unwrap_or_default();
        assert!(parse_gguf_header(&p).is_err());
        let _ = std::fs::remove_file(&p);

        // Huge string length.
        let p = tmp_path("huge-str");
        let mut raw = b"GGUF\x03\x00\x00\x00".to_vec();
        raw.extend_from_slice(&0u64.to_le_bytes());
        raw.extend_from_slice(&1u64.to_le_bytes());
        raw.extend_from_slice(&u64::MAX.to_le_bytes());
        std::fs::write(&p, &raw).unwrap_or_default();
        assert!(parse_gguf_header(&p).is_err());
        let _ = std::fs::remove_file(&p);

        // Truncated file.
        let p = tmp_path("trunc");
        std::fs::write(&p, b"GGUF\x03\x00\x00\x00\x00").unwrap_or_default();
        assert!(parse_gguf_header(&p).is_err());
        let _ = std::fs::remove_file(&p);

        // Symlink.
        #[cfg(unix)]
        {
            let target = tmp_path("target");
            let link = tmp_path("link");
            write_synthetic_gguf(&target, 3, 0, &[]);
            if std::os::unix::fs::symlink(&target, &link).is_ok() {
                assert!(parse_gguf_header(&link).is_err());
                let _ = std::fs::remove_file(&link);
            }
            let _ = std::fs::remove_file(&target);
        }
    }

    #[test]
    fn bandwidth_throughput_scales_with_model_size() {
        assert_eq!(estimate_tok_per_s(2_500_000_000, 100.0), Some(30.0));
        assert_eq!(estimate_tok_per_s(0, 100.0), None);
        assert_eq!(estimate_tok_per_s(1_000_000_000, -5.0), None);
        assert_eq!(estimate_tok_per_s(1_000_000_000, f64::NAN), None);
    }

    #[test]
    fn calibration_store_roundtrip_lru_eviction_and_symlink_rejection() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("srx-cal-{}-{nanos}", std::process::id()));
        let cal_path = dir.join("llm-calibration.json");
        let _ = std::fs::remove_dir_all(&dir);

        let mut store = CalibrationStore::empty();
        for i in 0..=(MAX_CALIBRATION_RECORDS as u64) {
            store.upsert(CalibrationRecord {
                model_key: format!("file:m{i}.gguf:100"),
                device: "metal".to_owned(),
                ctx_tokens: 8_192,
                observed_peak_rss_mib: 1_000 + i as u32,
                observed_decode_tok_per_s: Some(30.0 + i as f64),
                observed_ttft_ms: Some(120.0),
                updated_unix_s: i,
            });
        }
        assert_eq!(store.records.len(), MAX_CALIBRATION_RECORDS);
        assert!(
            store
                .find("file:m0.gguf:100", Some("metal"), 8_192)
                .is_none()
        );
        assert!(
            store
                .find(
                    &format!("file:m{MAX_CALIBRATION_RECORDS}.gguf:100"),
                    Some("metal"),
                    8_192
                )
                .is_some()
        );

        store
            .save(&cal_path)
            .unwrap_or_else(|e| panic!("save calibration: {e}"));
        let reloaded =
            CalibrationStore::load(&cal_path).unwrap_or_else(|e| panic!("load calibration: {e}"));
        assert_eq!(reloaded.schema_version, 1);
        assert_eq!(reloaded.records.len(), MAX_CALIBRATION_RECORDS);

        #[cfg(unix)]
        {
            let link = dir.join("link-cal.json");
            if std::os::unix::fs::symlink(&cal_path, &link).is_ok() {
                assert!(CalibrationStore::load(&link).is_err());
                assert!(reloaded.save(&link).is_err());
                let _ = std::fs::remove_file(&link);
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn calibrated_fit_raises_rss_floor_and_overrides_tok_per_s() {
        let p = tmp_path("cal-override");
        write_synthetic_gguf(
            &p,
            3,
            100,
            &[
                ("general.architecture", KvVal::Str("llama")),
                ("general.file_type", KvVal::U32(15)),
                ("llama.block_count", KvVal::U32(8)),
                ("llama.embedding_length", KvVal::U32(512)),
                ("llama.attention.head_count", KvVal::U32(8)),
                ("llama.attention.head_count_kv", KvVal::U32(8)),
            ],
        );
        let meta = std::fs::metadata(&p).unwrap_or_else(|e| panic!("stat: {e}"));
        let key = model_key(&p, meta.len());

        let base = predict_fit_calibrated(&p, 8_192, 4_000, 100.0, Some("metal"), None)
            .unwrap_or_else(|e| panic!("base fit: {e}"));
        assert_eq!(base.verdict, FitVerdict::FitsComfortably);
        assert_eq!(base.calibrated_rss_mib, None);

        let mut store = CalibrationStore::empty();
        store.upsert(CalibrationRecord {
            model_key: key,
            device: "metal".to_owned(),
            ctx_tokens: 8_192,
            observed_peak_rss_mib: 4_500,
            observed_decode_tok_per_s: Some(42.5),
            observed_ttft_ms: Some(150.0),
            updated_unix_s: 1_700_000_000,
        });
        let cal = predict_fit_calibrated(&p, 8_192, 4_000, 100.0, Some("metal"), Some(&store))
            .unwrap_or_else(|e| panic!("calibrated fit: {e}"));
        let _ = std::fs::remove_file(&p);

        assert_eq!(cal.calibrated_rss_mib, Some(4_500));
        assert_eq!(cal.calibrated_device.as_deref(), Some("metal"));
        assert_eq!(cal.total_mib, 4_500);
        assert_eq!(cal.verdict, FitVerdict::TooLarge);
        assert_eq!(cal.estimated_tok_per_s, Some(42.5));

        let sha = "a".repeat(64);
        let cas_path = Path::new("/weights").join(&sha).join("model.gguf");
        assert_eq!(model_key(&cas_path, 123), format!("sha256:{sha}"));
    }
}
