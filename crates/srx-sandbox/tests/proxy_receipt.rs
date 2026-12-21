#![cfg(feature = "proxy")]
#![forbid(unsafe_code)]

use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256};
use srx_policy::{ActionRisk, ContentDigest, DeclassificationReceipt};
use srx_proto::{EgressTier, SessionId};
use srx_sandbox::{PinnedAllowRule, ProxyConfig, ProxyMode};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn b64url_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    let mut i = 0;
    while i < data.len() {
        let b0 = data[i];
        let b1 = if i + 1 < data.len() { data[i + 1] } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] } else { 0 };
        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < data.len() {
            out.push(TABLE[(((b1 & 0x0F) << 2) | (b2 >> 6)) as usize] as char);
        }
        if i + 2 < data.len() {
            out.push(TABLE[(b2 & 0x3F) as usize] as char);
        }
        i += 3;
    }
    out
}

fn sign_receipt(
    sk: &SigningKey,
    receipt_id: [u8; 16],
    body: &[u8],
    scope: &str,
    expires_ns: i64,
) -> String {
    let digest = ContentDigest(*blake3::hash(body).as_bytes());
    let mut receipt = DeclassificationReceipt {
        receipt_id,
        source_digest: digest,
        destination_scope: scope.to_owned(),
        action_risk: ActionRisk::ExternalMutation,
        approved_by: "sarvex".to_owned(),
        expires_ns,
        signature: [0u8; 64],
    };
    let mut h = Sha256::new();
    h.update(b"srx.declass.v1");
    h.update(receipt.receipt_id);
    h.update(receipt.source_digest.0);
    h.update((receipt.destination_scope.len() as u64).to_le_bytes());
    h.update(receipt.destination_scope.as_bytes());
    h.update([receipt.action_risk as u8]);
    h.update((receipt.approved_by.len() as u64).to_le_bytes());
    h.update(receipt.approved_by.as_bytes());
    h.update(receipt.expires_ns.to_le_bytes());
    let d = h.finalize();
    let mut msg = [0u8; 32];
    msg.copy_from_slice(&d);
    receipt.signature = sk.sign(&msg).to_bytes();
    let json = serde_json::to_vec(&receipt).unwrap_or_else(|e| panic!("receipt json: {e}"));
    b64url_encode(&json)
}

fn send_http_post(addr: &str, body: &[u8], receipt_hdr: &str) -> u16 {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect proxy: {e}"));
    let req = format!(
        "POST /v1/chat/completions HTTP/1.1\r\n\
         Host: api.example.com\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\
         X-Srx-Declassification-Receipt: {receipt_hdr}\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    stream
        .write_all(req.as_bytes())
        .unwrap_or_else(|e| panic!("write head: {e}"));
    stream
        .write_all(body)
        .unwrap_or_else(|e| panic!("write body: {e}"));
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    resp.lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .unwrap_or(0)
}

#[test]
fn proxy_verifies_digest_and_blocks_replay() {
    let upstream = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("bind up: {e}"));
    let up_addr = upstream
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"));
    std::thread::spawn(move || {
        for conn in upstream.incoming().flatten() {
            let mut s = conn;
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let body = b"{\"ok\":true}";
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = s.write_all(resp.as_bytes());
            let _ = s.write_all(body);
        }
    });

    let sk = SigningKey::from_bytes(&[0x33u8; 32]);
    let pk_hex = hex_encode(&sk.verifying_key().to_bytes());
    let cfg = ProxyConfig {
        session_id: SessionId([1u8; 16]),
        mode: ProxyMode::ScopedReverseProxy,
        egress_tier: EgressTier::InternetRelay,
        allowlist: vec![PinnedAllowRule {
            scheme: "https".to_owned(),
            host: "api.example.com".to_owned(),
            path_prefix: "/v1/".to_owned(),
            credential_slot: String::new(),
            account_handle_header: None,
            require_cedar_permit: false,
            max_redirects: 0,
        }],
        deny_private_ranges: true,
        max_body_bytes: 1024 * 1024,
    };
    let run_cfg_json = serde_json::json!({
        "proxy": cfg,
        "upstream_base_url": format!("http://{up_addr}"),
    });
    let cfg_path = std::env::temp_dir().join(format!("srx-proxy-cfg-{}.json", std::process::id()));
    std::fs::write(&cfg_path, run_cfg_json.to_string())
        .unwrap_or_else(|e| panic!("write cfg: {e}"));

    let mut child = Command::new(env!("CARGO_BIN_EXE_srx-proxy"))
        .args([
            "--receipt-pubkey-hex",
            &pk_hex,
            "--config-json",
            cfg_path.to_str().unwrap_or(""),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn srx-proxy: {e}"));

    let stdout = child.stdout.take().unwrap_or_else(|| panic!("no stdout"));
    let mut line = String::new();
    BufReader::new(stdout)
        .read_line(&mut line)
        .unwrap_or_else(|e| panic!("read addr: {e}"));
    let parsed: serde_json::Value =
        serde_json::from_str(line.trim()).unwrap_or_else(|e| panic!("parse '{line}': {e}"));
    let listen_addr = parsed["listen_addr"]
        .as_str()
        .unwrap_or_else(|| panic!("missing listen_addr in {parsed}"))
        .to_owned();

    let now_ns = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
    )
    .unwrap_or(i64::MAX);
    let scope = "https://api.example.com/v1/chat/completions";
    let body = br#"{"msg":"hi"}"#;

    // 1. Valid receipt passes (200).
    let valid_hdr = sign_receipt(&sk, [1u8; 16], body, scope, now_ns + 60_000_000_000);
    assert_eq!(send_http_post(&listen_addr, body, &valid_hdr), 200);

    // 2. Tampered body returns 403.
    let tamper_hdr = sign_receipt(&sk, [2u8; 16], body, scope, now_ns + 60_000_000_000);
    assert_eq!(
        send_http_post(&listen_addr, br#"{"msg":"evil"}"#, &tamper_hdr),
        403
    );

    // 3. Expired TTL returns 403.
    let expired_hdr = sign_receipt(&sk, [3u8; 16], body, scope, now_ns - 1);
    assert_eq!(send_http_post(&listen_addr, body, &expired_hdr), 403);

    // 4. Replayed receipt_id returns 403.
    assert_eq!(send_http_post(&listen_addr, body, &valid_hdr), 403);

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_file(&cfg_path);
}
