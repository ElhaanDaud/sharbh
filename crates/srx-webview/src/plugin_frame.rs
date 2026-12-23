//! Isolated optional third-party plugin `ui://` frame mount policy (`v0.2.0`, `FF-095`).

use crate::types::WebviewError;
use serde::{Deserialize, Serialize};
use srx_kit::MAX_WIDGET_FRAME_BYTES;
use srx_proto::TrustRank;

/// Strict iframe `sandbox` attribute applied to third-party plugin `ui://` frames.
pub const PLUGIN_UI_IFRAME_SANDBOX: &str = "allow-scripts";

/// Strict default CSP applied to third-party plugin `ui://` frames.
pub const PLUGIN_UI_FRAME_CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src data:; connect-src 'none'; form-action 'none'; frame-ancestors 'none'; base-uri 'none'";

/// Hard maximum byte length for a plugin `ui://` widget URI.
pub const MAX_PLUGIN_UI_URI_BYTES: usize = 256;

/// Hard maximum byte length for a plugin `ui://` widget title.
pub const MAX_PLUGIN_UI_TITLE_BYTES: usize = 128;

/// Mount request metadata for an optional third-party plugin `ui://` frame.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PluginUiFrameSpec {
    pub plugin_id: String,
    pub widget_uri: String,
    pub title: String,
    pub max_payload_bytes: usize,
    pub plugin_active: bool,
    pub plugin_revoked: bool,
    pub trust_rank: TrustRank,
}

/// Fail-closed mount grant issued for a validated plugin `ui://` frame.
///
/// Password-vault autofill and downloads are unconditionally disabled.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PluginUiFrameGrant {
    pub plugin_id: String,
    pub widget_uri: String,
    pub title: String,
    pub sandbox_attr: String,
    pub csp_header: String,
    pub allow_vault_autofill: bool,
    pub allow_downloads: bool,
    pub max_payload_bytes: usize,
}

fn validate_plugin_id_segment(seg: &str) -> bool {
    !seg.is_empty()
        && seg
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn validate_plugin_id(plugin_id: &str) -> Result<(), WebviewError> {
    if plugin_id.is_empty() || plugin_id.len() > 128 {
        return Err(WebviewError::PluginFrameDenied(
            "plugin_id must be 1..=128 bytes".to_owned(),
        ));
    }
    if plugin_id
        .chars()
        .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(WebviewError::PluginFrameDenied(
            "plugin_id contains control or invisible characters".to_owned(),
        ));
    }
    let Some((ns, name)) = plugin_id.split_once('/') else {
        return Err(WebviewError::PluginFrameDenied(
            "plugin_id must use <namespace>/<name> format".to_owned(),
        ));
    };
    if name.contains('/') || !validate_plugin_id_segment(ns) || !validate_plugin_id_segment(name) {
        return Err(WebviewError::PluginFrameDenied(
            "plugin_id segments must contain only lowercase [a-z0-9_-]".to_owned(),
        ));
    }
    Ok(())
}

fn validate_plugin_ui_uri(uri: &str) -> Result<(), WebviewError> {
    if uri.len() > MAX_PLUGIN_UI_URI_BYTES {
        return Err(WebviewError::PluginFrameDenied(
            "widget_uri exceeds 256 bytes".to_owned(),
        ));
    }
    let Some(rest) = uri.strip_prefix("ui://") else {
        return Err(WebviewError::PluginFrameDenied(
            "widget_uri must use the ui:// scheme".to_owned(),
        ));
    };
    if rest.is_empty() {
        return Err(WebviewError::PluginFrameDenied(
            "widget_uri path must be non-empty".to_owned(),
        ));
    }
    if uri
        .chars()
        .any(|c| c.is_control() || crate::is_invisible_format(c) || c.is_whitespace())
        || uri.bytes().any(|b| matches!(b, b'\\' | b'?' | b'#' | b'@'))
    {
        return Err(WebviewError::PluginFrameDenied(
            "widget_uri contains forbidden characters".to_owned(),
        ));
    }
    let lower = uri.to_ascii_lowercase();
    for bad in ["%2e", "%2f", "%5c", "%00", "%25", "%0a", "%0d"] {
        if lower.contains(bad) {
            return Err(WebviewError::PluginFrameDenied(format!(
                "widget_uri contains forbidden percent-escape '{bad}'"
            )));
        }
    }
    if rest
        .split('/')
        .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(WebviewError::PluginFrameDenied(
            "widget_uri contains empty or traversal path segment".to_owned(),
        ));
    }
    Ok(())
}

/// Validates an optional third-party plugin `ui://` mount under strict iframe isolation.
pub fn validate_plugin_ui_frame_mount(
    spec: &PluginUiFrameSpec,
) -> Result<PluginUiFrameGrant, WebviewError> {
    if spec.plugin_revoked {
        return Err(WebviewError::PluginFrameDenied(
            "revoked plugin cannot mount ui:// frames".to_owned(),
        ));
    }
    if !spec.plugin_active {
        return Err(WebviewError::PluginFrameDenied(
            "inactive plugin cannot mount ui:// frames".to_owned(),
        ));
    }
    validate_plugin_id(&spec.plugin_id)?;
    validate_plugin_ui_uri(&spec.widget_uri)?;
    if spec.title.trim().is_empty()
        || spec.title.len() > MAX_PLUGIN_UI_TITLE_BYTES
        || spec
            .title
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(WebviewError::PluginFrameDenied(
            "title is empty, oversized, or contains unsafe characters".to_owned(),
        ));
    }
    if spec.max_payload_bytes == 0 || spec.max_payload_bytes > MAX_WIDGET_FRAME_BYTES {
        return Err(WebviewError::PluginFrameDenied(format!(
            "max_payload_bytes must be in 1..={MAX_WIDGET_FRAME_BYTES}"
        )));
    }
    Ok(PluginUiFrameGrant {
        plugin_id: spec.plugin_id.clone(),
        widget_uri: spec.widget_uri.clone(),
        title: spec.title.clone(),
        sandbox_attr: PLUGIN_UI_IFRAME_SANDBOX.to_owned(),
        csp_header: PLUGIN_UI_FRAME_CSP.to_owned(),
        allow_vault_autofill: false,
        allow_downloads: false,
        max_payload_bytes: spec.max_payload_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_spec() -> PluginUiFrameSpec {
        PluginUiFrameSpec {
            plugin_id: "acme/widget".to_owned(),
            widget_uri: "ui://acme/widget/panel".to_owned(),
            title: "Acme Widget".to_owned(),
            max_payload_bytes: 16 * 1024,
            plugin_active: true,
            plugin_revoked: false,
            trust_rank: TrustRank::VerifiedArtifact,
        }
    }

    #[test]
    fn grants_strictly_isolated_ui_frame_without_vault_or_downloads() -> Result<(), WebviewError> {
        let grant = validate_plugin_ui_frame_mount(&valid_spec())?;
        assert_eq!(grant.sandbox_attr, "allow-scripts");
        assert_eq!(grant.csp_header, PLUGIN_UI_FRAME_CSP);
        assert!(!grant.allow_vault_autofill);
        assert!(!grant.allow_downloads);
        assert!(!grant.sandbox_attr.contains("allow-same-origin"));
        Ok(())
    }

    #[test]
    fn rejects_revoked_inactive_bad_schemes_traversal_bidi_and_oversize() {
        let mut revoked = valid_spec();
        revoked.plugin_revoked = true;
        assert!(matches!(
            validate_plugin_ui_frame_mount(&revoked),
            Err(WebviewError::PluginFrameDenied(_))
        ));

        let mut inactive = valid_spec();
        inactive.plugin_active = false;
        assert!(matches!(
            validate_plugin_ui_frame_mount(&inactive),
            Err(WebviewError::PluginFrameDenied(_))
        ));

        for bad_uri in [
            "https://evil.example/widget",
            "javascript:alert(1)",
            "data:text/html,<script>1</script>",
            "ui://acme/../secret",
            "ui://acme/%2e%2e/secret",
            "ui://acme//double",
            "ui://acme/widget?q=1",
        ] {
            let mut s = valid_spec();
            s.widget_uri = bad_uri.to_owned();
            assert!(
                matches!(
                    validate_plugin_ui_frame_mount(&s),
                    Err(WebviewError::PluginFrameDenied(_))
                ),
                "expected rejection for '{bad_uri}'"
            );
        }

        let mut bidi_title = valid_spec();
        bidi_title.title = "Widget\u{202E}ok".to_owned();
        assert!(matches!(
            validate_plugin_ui_frame_mount(&bidi_title),
            Err(WebviewError::PluginFrameDenied(_))
        ));

        let mut oversize = valid_spec();
        oversize.max_payload_bytes = MAX_WIDGET_FRAME_BYTES + 1;
        assert!(matches!(
            validate_plugin_ui_frame_mount(&oversize),
            Err(WebviewError::PluginFrameDenied(_))
        ));
    }
}
