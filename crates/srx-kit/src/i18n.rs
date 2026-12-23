//! Headless `wasm32`-clean i18n display-language lookup and external pack loader (`FF-070`).
//!
//! `srx-kit` embeds ONLY canonical `en` core UI labels. Additional locale packs load at runtime
//! outside `srx-kit` core through [`TranslationPack::from_kv_text`] or [`I18nCatalog::register_pack`].

use crate::types::SurfaceError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Maximum byte length of a validated BCP-47 locale tag.
pub const MAX_LOCALE_TAG_BYTES: usize = 32;
/// Maximum number of external locale packs retained in [`I18nCatalog`].
pub const MAX_LOCALE_PACKS: usize = 32;
/// Maximum key-value entries accepted per [`TranslationPack`].
pub const MAX_PACK_ENTRIES: usize = 4_096;
/// Maximum total bytes accepted when parsing one translation pack (`512 KiB`).
pub const MAX_PACK_BYTES: usize = 512 * 1024;
/// Maximum formatted output bytes returned by [`I18nCatalog::t_fmt`].
pub const MAX_FORMATTED_I18N_BYTES: usize = 4_096;

/// Validated BCP-47 display-language tag (for example `en`, `en-US`, `hi-IN`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LocaleTag(String);

impl LocaleTag {
    /// Parses and validates a BCP-47 locale tag.
    pub fn parse(raw: &str) -> Result<Self, SurfaceError> {
        if raw.chars().any(char::is_control) {
            return Err(SurfaceError::Platform(
                "locale tag contains control character".to_owned(),
            ));
        }
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.len() > MAX_LOCALE_TAG_BYTES {
            return Err(SurfaceError::Platform(
                "invalid locale tag length".to_owned(),
            ));
        }
        let parts: Vec<&str> = trimmed.split('-').collect();
        if parts.is_empty() || parts.len() > 4 {
            return Err(SurfaceError::Platform(
                "invalid locale tag shape".to_owned(),
            ));
        }
        for (idx, part) in parts.iter().enumerate() {
            if part.is_empty() || part.len() > 8 || !part.bytes().all(|b| b.is_ascii_alphanumeric())
            {
                return Err(SurfaceError::Platform(
                    "locale tag subtag must be ASCII alphanumeric".to_owned(),
                ));
            }
            if idx == 0 && !(2..=3).contains(&part.len()) {
                return Err(SurfaceError::Platform(
                    "primary locale subtag must be 2..=3 ASCII letters".to_owned(),
                ));
            }
        }
        Ok(Self(normalize_locale(trimmed)))
    }

    /// Returns the canonical normalized BCP-47 tag string.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the base primary language subtag (for example `en` from `en-US`).
    pub fn language(&self) -> &str {
        self.0.split('-').next().unwrap_or(self.0.as_str())
    }
}

fn normalize_locale(raw: &str) -> String {
    let mut parts = Vec::new();
    for (idx, part) in raw.split('-').enumerate() {
        if idx == 0 {
            parts.push(part.to_ascii_lowercase());
        } else if part.len() == 2 && part.bytes().all(|b| b.is_ascii_alphabetic()) {
            parts.push(part.to_ascii_uppercase());
        } else {
            parts.push(part.to_ascii_lowercase());
        }
    }
    parts.join("-")
}

/// External translation pack loaded at runtime outside `srx-kit` core.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationPack {
    pub locale: LocaleTag,
    pub entries: BTreeMap<String, String>,
}

impl TranslationPack {
    /// Creates an empty translation pack for `locale`.
    pub fn new(locale: LocaleTag) -> Self {
        Self {
            locale,
            entries: BTreeMap::new(),
        }
    }

    /// Parses a simple `key = "value"` or `key = value` line-oriented pack (zero `std::fs`).
    pub fn from_kv_text(locale: LocaleTag, raw: &str) -> Result<Self, SurfaceError> {
        if raw.len() > MAX_PACK_BYTES {
            return Err(SurfaceError::PlanCapExceeded {
                detail: format!("translation pack exceeds {MAX_PACK_BYTES} B"),
            });
        }
        let mut entries = BTreeMap::new();
        for (line_idx, line) in raw.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if entries.len() >= MAX_PACK_ENTRIES {
                return Err(SurfaceError::PlanCapExceeded {
                    detail: format!("translation pack exceeds {MAX_PACK_ENTRIES} entries"),
                });
            }
            let Some((key_raw, val_raw)) = trimmed.split_once('=') else {
                return Err(SurfaceError::Platform(format!(
                    "invalid translation pack line {}",
                    line_idx + 1
                )));
            };
            let key = key_raw.trim();
            if key.is_empty() || key.len() > 128 || key.chars().any(char::is_control) {
                return Err(SurfaceError::Platform(format!(
                    "invalid translation key on line {}",
                    line_idx + 1
                )));
            }
            let val_trimmed = val_raw.trim();
            let val = if let Some(inner) = val_trimmed
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
            {
                inner.to_owned()
            } else {
                val_trimmed.to_owned()
            };
            if val.len() > MAX_FORMATTED_I18N_BYTES || val.chars().any(char::is_control) {
                return Err(SurfaceError::Platform(format!(
                    "invalid translation value on line {}",
                    line_idx + 1
                )));
            }
            entries.insert(key.to_owned(), val);
        }
        Ok(Self { locale, entries })
    }
}

/// Core English labels embedded directly inside `srx-kit`.
const CORE_EN_LABELS: &[(&str, &str)] = &[
    ("workbench.explorer", "Explorer"),
    ("workbench.search", "Search"),
    ("workbench.scm", "Source Control"),
    ("workbench.debug", "Run and Debug"),
    ("workbench.testing", "Testing"),
    ("workbench.extensions", "Plugins"),
    ("workbench.problems", "Problems"),
    ("workbench.output", "Output"),
    ("workbench.terminal", "Terminal"),
    ("workbench.settings", "Settings"),
    ("workbench.keybindings", "Keyboard Shortcuts"),
    ("workbench.trust.restricted", "Restricted Mode"),
    ("workbench.trust.trusted", "Trusted Workspace"),
    ("tasks.run", "Run Task"),
    ("tasks.build", "Run Build Task"),
    ("tasks.test", "Run Test Task"),
    ("palette.placeholder", "Type a command or file name"),
    ("editor.find", "Find"),
    ("editor.replace", "Replace"),
    ("editor.save_conflict", "File changed on disk"),
    ("editor.lines", "{count} lines"),
];

/// Display-language catalog with `lang-region -> lang -> en` fallback and missing-key counting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct I18nCatalog {
    active_locale: LocaleTag,
    packs: BTreeMap<String, TranslationPack>,
    core_en: BTreeMap<&'static str, &'static str>,
    missing_count: u64,
}

impl Default for I18nCatalog {
    fn default() -> Self {
        let mut core_en = BTreeMap::new();
        for (k, v) in CORE_EN_LABELS {
            core_en.insert(*k, *v);
        }
        Self {
            active_locale: LocaleTag("en".to_owned()),
            packs: BTreeMap::new(),
            core_en,
            missing_count: 0,
        }
    }
}

impl I18nCatalog {
    /// Creates a catalog initialized to canonical `en` core labels.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the currently active locale tag.
    pub fn active_locale(&self) -> &LocaleTag {
        &self.active_locale
    }

    /// Sets the active locale tag.
    pub fn set_active_locale(&mut self, locale: LocaleTag) {
        self.active_locale = locale;
    }

    /// Registers an external locale pack outside `srx-kit` core.
    pub fn register_pack(&mut self, pack: TranslationPack) -> Result<(), SurfaceError> {
        let key = pack.locale.as_str().to_owned();
        if !self.packs.contains_key(&key) && self.packs.len() >= MAX_LOCALE_PACKS {
            return Err(SurfaceError::PlanCapExceeded {
                detail: format!("locale pack cap reached ({MAX_LOCALE_PACKS})"),
            });
        }
        self.packs.insert(key, pack);
        Ok(())
    }

    /// Lists registered external locale tags.
    pub fn registered_locales(&self) -> Vec<&str> {
        self.packs.keys().map(String::as_str).collect()
    }

    /// Returns cumulative count of keys that fell back to the raw key string.
    pub fn missing_count(&self) -> u64 {
        self.missing_count
    }

    /// Looks up `key` using fallback chain `lang-region -> lang -> en`.
    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        let active = self.active_locale.as_str();
        if let Some(pack) = self.packs.get(active)
            && let Some(val) = pack.entries.get(key)
        {
            return val.as_str();
        }
        let lang = self.active_locale.language();
        if lang != active
            && let Some(pack) = self.packs.get(lang)
            && let Some(val) = pack.entries.get(key)
        {
            return val.as_str();
        }
        if let Some(val) = self.core_en.get(key) {
            return val;
        }
        key
    }

    /// Looks up `key` and increments [`Self::missing_count`] when absent from all fallback tiers.
    pub fn t_tracked<'a>(&'a mut self, key: &'a str) -> &'a str {
        let active = self.active_locale.as_str().to_owned();
        let lang = self.active_locale.language().to_owned();
        let found = self
            .packs
            .get(&active)
            .is_some_and(|p| p.entries.contains_key(key))
            || (lang != active
                && self
                    .packs
                    .get(&lang)
                    .is_some_and(|p| p.entries.contains_key(key)))
            || self.core_en.contains_key(key);
        if !found {
            self.missing_count = self.missing_count.saturating_add(1);
        }
        self.t(key)
    }

    /// Formats a localized template substituting `{name}` placeholders within [`MAX_FORMATTED_I18N_BYTES`].
    pub fn t_fmt(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut out = self.t(key).to_owned();
        for (name, value) in args {
            let token = format!("{{{name}}}");
            out = out.replace(&token, value);
            if out.len() > MAX_FORMATTED_I18N_BYTES {
                out.truncate(MAX_FORMATTED_I18N_BYTES);
                while !out.is_char_boundary(out.len()) && !out.is_empty() {
                    out.pop();
                }
                break;
            }
        }
        out
    }
}
