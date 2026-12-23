#![forbid(unsafe_code)]

use srx_sandbox::{IpCidr, SsrfPolicy, check_ip_with_policy, parse_and_check_host_with_policy};
use std::net::IpAddr;

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap_or_else(|e| panic!("parse ip {s}: {e}"))
}

#[test]
fn ip_cidr_parse_and_match_bounds() {
    let v4 = IpCidr::parse("198.51.200.0/24").unwrap_or_else(|e| panic!("cidr v4: {e}"));
    assert!(v4.contains(ip("198.51.200.1")));
    assert!(!v4.contains(ip("198.51.201.1")));
    assert!(!v4.contains(ip("2001:db9::1")));

    let v4_zero = IpCidr::parse("0.0.0.0/0").unwrap_or_else(|e| panic!("cidr v4/0: {e}"));
    assert!(v4_zero.contains(ip("1.2.3.4")));

    let v6 = IpCidr::parse("2001:db9::/32").unwrap_or_else(|e| panic!("cidr v6: {e}"));
    assert!(v6.contains(ip("2001:db9::42")));
    assert!(!v6.contains(ip("2001:dba::1")));

    let v6_zero = IpCidr::parse("::/0").unwrap_or_else(|e| panic!("cidr v6/0: {e}"));
    assert!(v6_zero.contains(ip("fd00::1")));

    for bad in ["", "10.0.0.0", "10.0.0.0/33", "fd00::/129", "10.0.0.0/8\n"] {
        assert!(IpCidr::parse(bad).is_err(), "expected error for {bad:?}");
    }
}

#[test]
fn ssrf_policy_airgap_lan_vpn_mesh_and_internet_relay() {
    let airgap = SsrfPolicy::AirgapLocal;
    for addr in ["10.0.0.1", "100.64.1.2", "fd12::1", "1.1.1.1", "127.0.0.1"] {
        assert!(check_ip_with_policy(ip(addr), &airgap).is_err());
    }

    let lan = SsrfPolicy::LanVpnMesh {
        vpn_cidrs: vec![
            IpCidr::parse("198.51.200.0/24").unwrap_or_else(|e| panic!("v4 cidr: {e}")),
            IpCidr::parse("2001:db9::/32").unwrap_or_else(|e| panic!("v6 cidr: {e}")),
        ],
    };
    for allowed in [
        "10.0.0.5",
        "192.168.1.20",
        "100.64.1.2",
        "100.127.255.254",
        "fd12:3456::1",
        "::ffff:100.64.1.2",
        "198.51.200.42",
        "2001:db9::7",
    ] {
        assert!(
            check_ip_with_policy(ip(allowed), &lan).is_ok(),
            "expected {allowed} allowed under LanVpnMesh"
        );
    }
    for denied in [
        "127.0.0.1",
        "::1",
        "::ffff:127.0.0.1",
        "169.254.169.254",
        "::ffff:169.254.169.254",
        "fe80::1",
        "224.0.0.1",
        "1.1.1.1",
        "2606:4700::1",
    ] {
        assert!(
            check_ip_with_policy(ip(denied), &lan).is_err(),
            "expected {denied} denied under LanVpnMesh"
        );
    }

    let inet = SsrfPolicy::InternetRelay;
    assert!(check_ip_with_policy(ip("1.1.1.1"), &inet).is_ok());
    for denied in [
        "10.0.0.5",
        "100.64.1.2",
        "fd12::1",
        "127.0.0.1",
        "169.254.169.254",
        "224.0.0.1",
    ] {
        assert!(check_ip_with_policy(ip(denied), &inet).is_err());
    }

    assert!(parse_and_check_host_with_policy("localhost", &lan).is_err());
    assert!(parse_and_check_host_with_policy("100.64.2.3", &lan).is_ok());
    assert!(parse_and_check_host_with_policy("1.1.1.1", &lan).is_err());
}
