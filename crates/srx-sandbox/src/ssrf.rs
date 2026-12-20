//! Global-unicast IPv4/IPv6 SSRF guard, pinned allowlist, redirect check, and anti-spoof headers.

use crate::{PinnedAllowRule, SandboxError};
use srx_proto::EgressTier;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Default maximum HTTP redirects followed by `srx-proxy`.
pub const DEFAULT_MAX_REDIRECTS: u8 = 3;

/// Default maximum request body size accepted by `srx-proxy` (`16 MiB`).
pub const DEFAULT_MAX_BODY_BYTES: u64 = 16 * 1024 * 1024;

/// Checks whether a parsed IP address is safe for outbound proxy connections.
///
/// Blocks loopback, unspecified, link-local, metadata, CGNAT, ULA, NAT64, 6to4,
/// Teredo, multicast, broadcast, reserved, and RFC1918 ranges outside allowed `LanVpnMesh`.
pub fn check_ip_allowed(
    ip: IpAddr,
    egress_tier: EgressTier,
    allow_lan_rfc1918: bool,
) -> Result<(), SandboxError> {
    match ip {
        IpAddr::V4(v4) => check_ipv4_allowed(v4, egress_tier, allow_lan_rfc1918),
        IpAddr::V6(v6) => check_ipv6_allowed(v6, egress_tier, allow_lan_rfc1918),
    }
}

fn block_ip(ip: impl std::fmt::Display, rule: &str) -> Result<(), SandboxError> {
    Err(SandboxError::SsrfBlocked {
        target_ip: ip.to_string(),
        rule: rule.to_owned(),
    })
}

fn check_ipv4_allowed(
    ip: Ipv4Addr,
    egress_tier: EgressTier,
    allow_lan_rfc1918: bool,
) -> Result<(), SandboxError> {
    let o = ip.octets();
    if o[0] == 0 {
        return block_ip(ip, "ipv4_unspecified_0_8");
    }
    if ip.is_loopback() {
        return block_ip(ip, "ipv4_loopback");
    }
    if ip.is_link_local() {
        return block_ip(ip, "ipv4_link_local_metadata");
    }
    if o[0] == 100 && (64..=127).contains(&o[1]) {
        return block_ip(ip, "ipv4_cgnat_100_64_10");
    }
    if ip.is_multicast() {
        return block_ip(ip, "ipv4_multicast");
    }
    if ip.is_broadcast() || o[0] >= 240 {
        return block_ip(ip, "ipv4_reserved_or_broadcast");
    }
    if ip.is_private() {
        if egress_tier == EgressTier::LanVpnMesh && allow_lan_rfc1918 {
            return Ok(());
        }
        return block_ip(ip, "ipv4_rfc1918_denied");
    }
    Ok(())
}

fn check_ipv6_allowed(
    ip: Ipv6Addr,
    egress_tier: EgressTier,
    allow_lan_rfc1918: bool,
) -> Result<(), SandboxError> {
    if let Some(mapped) = ip.to_ipv4_mapped() {
        return check_ipv4_allowed(mapped, egress_tier, allow_lan_rfc1918);
    }
    let s = ip.segments();
    if ip.is_unspecified() {
        return block_ip(ip, "ipv6_unspecified");
    }
    if ip.is_loopback() {
        return block_ip(ip, "ipv6_loopback");
    }
    if (s[0] & 0xffc0) == 0xfe80 {
        return block_ip(ip, "ipv6_link_local");
    }
    if (s[0] & 0xfe00) == 0xfc00 {
        return block_ip(ip, "ipv6_ula_fc00_7");
    }
    if ip.is_multicast() {
        return block_ip(ip, "ipv6_multicast");
    }
    // NAT64 well-known (64:ff9b::/96) and local-use (64:ff9b:1::/48)
    if s[0] == 0x0064 && s[1] == 0xff9b {
        return block_ip(ip, "ipv6_nat64");
    }
    // 6to4 (2002::/16)
    if s[0] == 0x2002 {
        return block_ip(ip, "ipv6_6to4");
    }
    // Teredo (2001:0000::/32)
    if s[0] == 0x2001 && s[1] == 0x0000 {
        return block_ip(ip, "ipv6_teredo");
    }
    Ok(())
}

/// Checks a host string and rejects IPv6 zone IDs (`%eth0`) before parsing.
pub fn parse_and_check_host_ip(
    host: &str,
    egress_tier: EgressTier,
    allow_lan_rfc1918: bool,
) -> Result<Option<IpAddr>, SandboxError> {
    let trimmed = host.trim().trim_start_matches('[').trim_end_matches(']');
    if trimmed.contains('%') {
        return Err(SandboxError::SsrfBlocked {
            target_ip: host.to_owned(),
            rule: "ipv6_zone_id_denied".to_owned(),
        });
    }
    if let Ok(ip) = trimmed.parse::<IpAddr>() {
        check_ip_allowed(ip, egress_tier, allow_lan_rfc1918)?;
        return Ok(Some(ip));
    }
    Ok(None)
}

/// Finds the first pinned allowlist rule that matches `(scheme, host, path)`.
pub fn match_pinned_allowlist<'a>(
    scheme: &str,
    host: &str,
    path: &str,
    rules: &'a [PinnedAllowRule],
) -> Option<&'a PinnedAllowRule> {
    let s = scheme.to_ascii_lowercase();
    let h = host.to_ascii_lowercase();
    rules.iter().find(|r| {
        r.scheme.eq_ignore_ascii_case(&s)
            && r.host.eq_ignore_ascii_case(&h)
            && path.starts_with(&r.path_prefix)
    })
}

/// Outcome of validating one HTTP redirect hop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RedirectDecision {
    pub next_scheme: String,
    pub next_host: String,
    pub next_path: String,
    pub strip_auth_headers: bool,
}

/// Validates an HTTP `30x` redirect location against hop caps, allowlist, and SSRF guards.
pub fn check_redirect(
    orig_scheme: &str,
    orig_host: &str,
    location: &str,
    rules: &[PinnedAllowRule],
    egress_tier: EgressTier,
    redirects_used: u8,
    max_redirects: u8,
) -> Result<RedirectDecision, SandboxError> {
    if redirects_used >= max_redirects {
        return Err(SandboxError::RedirectBlocked {
            location: location.to_owned(),
        });
    }
    let Some((scheme, rest)) = location.split_once("://") else {
        return Err(SandboxError::RedirectBlocked {
            location: location.to_owned(),
        });
    };
    let (authority, path_part) = match rest.split_once('/') {
        Some((a, p)) => (a, format!("/{p}")),
        None => (rest, "/".to_owned()),
    };
    let host = strip_port(authority);
    if host.is_empty() {
        return Err(SandboxError::RedirectBlocked {
            location: location.to_owned(),
        });
    }
    if parse_and_check_host_ip(host, egress_tier, false).is_err() {
        return Err(SandboxError::RedirectBlocked {
            location: location.to_owned(),
        });
    }
    if match_pinned_allowlist(scheme, host, &path_part, rules).is_none() {
        return Err(SandboxError::RedirectBlocked {
            location: location.to_owned(),
        });
    }
    let same_origin =
        orig_scheme.eq_ignore_ascii_case(scheme) && orig_host.eq_ignore_ascii_case(host);
    Ok(RedirectDecision {
        next_scheme: scheme.to_ascii_lowercase(),
        next_host: host.to_ascii_lowercase(),
        next_path: path_part,
        strip_auth_headers: !same_origin,
    })
}

fn strip_port(authority: &str) -> &str {
    if authority.starts_with('[')
        && let Some((bracketed, _)) = authority.split_once(']')
    {
        return bracketed.trim_start_matches('[');
    }
    match authority.rsplit_once(':') {
        Some((h, port)) if port.chars().all(|c| c.is_ascii_digit()) => h,
        _ => authority,
    }
}

/// Removes spoofable internal proxy headers before forwarding a request.
pub fn strip_anti_spoof_headers(headers: &mut Vec<(String, String)>) {
    headers.retain(|(name, _)| {
        let lower = name.to_ascii_lowercase();
        !lower.starts_with("x-srx-")
            && lower != "srx.policy_applied"
            && lower != "srx.telemetry_role"
    });
}
