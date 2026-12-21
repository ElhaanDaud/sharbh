//! Proxy-side broker secret reference parser and resolver (`FF-012`).
//!
//! Keeps all credential values strictly inside the host broker boundary; only opaque
//! references (`aws://`, `op://`, `keychain://`) cross into configs or child planners.

use crate::SandboxError;
use serde::{Deserialize, Serialize};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use std::collections::BTreeMap;

/// Maximum byte length allowed for any raw broker reference URI.
pub const MAX_BROKER_REF_BYTES: usize = 512;

/// Parsed opaque credential reference resolved strictly inside `srx-proxy --broker`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BrokerSecretRef {
    /// AWS Secrets Manager reference (`aws://<region>/<secret-id>[#<json-key>]`).
    AwsSecretsManager {
        region: String,
        secret_id: String,
        json_key: Option<String>,
    },
    /// 1Password reference (`op://<vault>/<item>/<field>`).
    OnePassword {
        vault: String,
        item: String,
        field: String,
    },
    /// OS Keychain reference (`keychain://<service>/<account>`).
    OsKeychain { service: String, account: String },
}

impl BrokerSecretRef {
    /// Returns a redacted opaque identifier string safe for audit logs and UI cards.
    pub fn redacted_label(&self) -> String {
        match self {
            Self::AwsSecretsManager {
                region,
                secret_id,
                json_key,
            } => match json_key {
                Some(key) => format!("aws://{region}/{secret_id}#{key}"),
                None => format!("aws://{region}/{secret_id}"),
            },
            Self::OnePassword { vault, item, field } => format!("op://{vault}/{item}/{field}"),
            Self::OsKeychain { service, account } => format!("keychain://{service}/{account}"),
        }
    }
}

fn validate_segment(label: &str, seg: &str) -> Result<(), SandboxError> {
    if seg.is_empty()
        || seg == "."
        || seg == ".."
        || seg.contains("..")
        || seg.chars().any(|c| {
            c.is_whitespace()
                || c.is_control()
                || matches!(c, ';' | '|' | '&' | '$' | '`' | '<' | '>' | '\\')
        })
    {
        return Err(SandboxError::PolicyDenied(format!(
            "invalid broker reference {label} segment"
        )));
    }
    Ok(())
}

/// Parses and validates an opaque `aws://`, `op://`, or `keychain://` credential reference.
///
/// Rejects plaintext secrets, path traversal, shell metacharacters, whitespace, and control chars.
pub fn parse_broker_secret_ref(raw: &str) -> Result<BrokerSecretRef, SandboxError> {
    if raw.is_empty() || raw.len() > MAX_BROKER_REF_BYTES {
        return Err(SandboxError::PolicyDenied(
            "broker reference length out of bounds".to_owned(),
        ));
    }
    if raw.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(SandboxError::PolicyDenied(
            "broker reference must not contain whitespace or control characters".to_owned(),
        ));
    }
    let matcher = LinearSecretMatcher::new();
    if matches!(
        matcher.scan(raw.as_bytes()),
        ScrubStatus::SecretFound { .. }
    ) {
        return Err(SandboxError::PolicyDenied(
            "broker reference must not contain a plaintext secret".to_owned(),
        ));
    }

    if let Some(rest) = raw.strip_prefix("aws://") {
        let (path_part, json_key) = match rest.split_once('#') {
            Some((p, k)) => {
                validate_segment("json_key", k)?;
                (p, Some(k.to_owned()))
            }
            None => (rest, None),
        };
        let (region, secret_id) = path_part.split_once('/').ok_or_else(|| {
            SandboxError::PolicyDenied(
                "aws:// broker reference requires <region>/<secret-id>".to_owned(),
            )
        })?;
        validate_segment("region", region)?;
        if secret_id.is_empty() {
            return Err(SandboxError::PolicyDenied(
                "aws:// broker reference requires non-empty secret-id".to_owned(),
            ));
        }
        for seg in secret_id.split('/') {
            validate_segment("secret_id", seg)?;
        }
        Ok(BrokerSecretRef::AwsSecretsManager {
            region: region.to_owned(),
            secret_id: secret_id.to_owned(),
            json_key,
        })
    } else if let Some(rest) = raw.strip_prefix("op://") {
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() != 3 {
            return Err(SandboxError::PolicyDenied(
                "op:// broker reference requires <vault>/<item>/<field>".to_owned(),
            ));
        }
        validate_segment("vault", parts[0])?;
        validate_segment("item", parts[1])?;
        validate_segment("field", parts[2])?;
        Ok(BrokerSecretRef::OnePassword {
            vault: parts[0].to_owned(),
            item: parts[1].to_owned(),
            field: parts[2].to_owned(),
        })
    } else if let Some(rest) = raw.strip_prefix("keychain://") {
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() != 2 {
            return Err(SandboxError::PolicyDenied(
                "keychain:// broker reference requires <service>/<account>".to_owned(),
            ));
        }
        validate_segment("service", parts[0])?;
        validate_segment("account", parts[1])?;
        Ok(BrokerSecretRef::OsKeychain {
            service: parts[0].to_owned(),
            account: parts[1].to_owned(),
        })
    } else {
        Err(SandboxError::PolicyDenied(
            "unsupported broker reference scheme (expected aws://, op://, or keychain://)"
                .to_owned(),
        ))
    }
}

/// Resolves validated [`BrokerSecretRef`] values strictly inside the host broker process.
pub trait BrokerSecretResolver: Send + Sync {
    fn resolve(&self, reference: &BrokerSecretRef) -> Result<String, SandboxError>;
}

/// In-memory [`BrokerSecretResolver`] for tests and explicit broker fixture injection.
#[derive(Default)]
pub struct InMemoryBrokerResolver {
    secrets: BTreeMap<String, String>,
}

impl InMemoryBrokerResolver {
    /// Creates an empty broker secret map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a secret under a validated opaque reference without echoing the value in errors.
    pub fn insert(&mut self, raw_ref: &str, value: impl Into<String>) -> Result<(), SandboxError> {
        let parsed = parse_broker_secret_ref(raw_ref)?;
        let secret = value.into();
        if secret.is_empty() {
            return Err(SandboxError::PolicyDenied(
                "broker secret value must be non-empty".to_owned(),
            ));
        }
        self.secrets.insert(parsed.redacted_label(), secret);
        Ok(())
    }
}

impl BrokerSecretResolver for InMemoryBrokerResolver {
    fn resolve(&self, reference: &BrokerSecretRef) -> Result<String, SandboxError> {
        let label = reference.redacted_label();
        self.secrets.get(&label).cloned().ok_or_else(|| {
            SandboxError::PolicyDenied(format!("broker reference not found: {label}"))
        })
    }
}
