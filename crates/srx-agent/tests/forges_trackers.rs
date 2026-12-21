//! Tests for `t-v02-forges-trackers`: GitLab, Bitbucket, Azure DevOps, Gitea,
//! GitHub Projects v2/Stacks, Linear, Jira `ADF <-> Markdown`, `plan/` import,
//! 13-provider quotas, broker-ref accounts, and age-gated CLI updater.

use srx_agent::{
    ALL_ACCOUNT_PROVIDERS, AccountSlot, AgentError, AzureDevOpsForgeClient, BitbucketForgeClient,
    CliReleaseCandidate, CliUpdatePolicy, CliUpdateVerdict, DEFAULT_MIN_RELEASE_AGE_SECS,
    ForgeHttpRequest, ForgeHttpResponse, ForgeHttpTransport, GitLabForgeClient, GiteaForgeClient,
    MultiAccountRegistry, MutationContext, StackBranch, adf_to_markdown,
    build_github_project_v2_status_mutation, build_jira_update_payload,
    build_linear_update_mutation, evaluate_cli_update, import_tracker_issue_to_plan_markdown,
    markdown_to_adf, parse_jira_issue_json, parse_linear_issues_graphql,
    parse_provider_quota_headers, plan_stack_merge_through,
};
use srx_proto::{
    ApprovalDecision, ApprovalReceipt, ContentDigest, EgressTier, HardwareSig, SessionId,
    Sha256Digest,
};
use std::collections::{BTreeMap, VecDeque};
use std::sync::Mutex;

struct MockTransport {
    responses: Mutex<VecDeque<ForgeHttpResponse>>,
    seen_urls: Mutex<Vec<String>>,
}

impl MockTransport {
    fn new(responses: Vec<ForgeHttpResponse>) -> Self {
        Self {
            responses: Mutex::new(VecDeque::from(responses)),
            seen_urls: Mutex::new(Vec::new()),
        }
    }

    fn urls(&self) -> Vec<String> {
        self.seen_urls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

impl ForgeHttpTransport for MockTransport {
    fn send(&self, req: &ForgeHttpRequest) -> Result<ForgeHttpResponse, AgentError> {
        self.seen_urls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(req.url.clone());
        self.responses
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pop_front()
            .ok_or_else(|| AgentError::TransportFailed {
                detail: "no mock response queued".to_owned(),
            })
    }
}

fn valid_receipt(expires_ns: i64) -> ApprovalReceipt {
    ApprovalReceipt {
        receipt_id: [1u8; 16],
        host_node_id: [2u8; 32],
        device_id: [3u8; 16],
        session_id: SessionId([4u8; 16]),
        request_id: [5u8; 16],
        challenge_nonce: [6u8; 32],
        card_display_digest: Sha256Digest([7u8; 32]),
        action_digest: ContentDigest([8u8; 32]),
        decision: ApprovalDecision::ApproveOnce,
        expires_ns,
        signature: HardwareSig::Ed25519([9u8; 64]),
    }
}

#[test]
fn gitlab_gitea_origin_pinning_bitbucket_and_azure_version_fallback() {
    let gl = GitLabForgeClient::new("https://gitlab.example.com", "aws://us-east-1/gl#token")
        .unwrap_or_else(|e| panic!("gitlab init: {e}"));

    // Cross-origin redirect blocked.
    let mut redir_headers = BTreeMap::new();
    redir_headers.insert(
        "Location".to_owned(),
        "https://evil.example.net/steal".to_owned(),
    );
    let redir_transport = MockTransport::new(vec![ForgeHttpResponse {
        status: 302,
        headers: redir_headers,
        body: String::new(),
    }]);
    assert!(matches!(
        gl.list_merge_requests(&redir_transport, "team%2Fapp", EgressTier::InternetRelay),
        Err(AgentError::OriginMismatch { .. })
    ));

    // Airgap blocks outbound HTTP.
    let airgap_transport = MockTransport::new(vec![]);
    assert!(matches!(
        gl.list_issues(&airgap_transport, "team%2Fapp", EgressTier::AirgapLocal),
        Err(AgentError::PolicyDenied { .. })
    ));

    // Approval-gated create_issue succeeds with valid receipt, blocks without.
    let ok_create = MockTransport::new(vec![ForgeHttpResponse {
        status: 201,
        headers: BTreeMap::new(),
        body: r#"{"iid":42,"web_url":"https://gitlab.example.com/team/app/-/issues/42"}"#
            .to_owned(),
    }]);
    assert!(
        gl.create_issue(
            &ok_create,
            "team%2Fapp",
            "Bug",
            "Details",
            MutationContext {
                approval: None,
                now_ns: 100,
                egress: EgressTier::InternetRelay,
            },
        )
        .is_err()
    );
    let receipt = valid_receipt(200);
    let created = gl
        .create_issue(
            &ok_create,
            "team%2Fapp",
            "Bug",
            "Details",
            MutationContext {
                approval: Some(&receipt),
                now_ns: 100,
                egress: EgressTier::InternetRelay,
            },
        )
        .unwrap_or_else(|e| panic!("create issue: {e}"));
    assert_eq!(created.number, 42);

    // Bitbucket Cloud PR listing.
    let bb = BitbucketForgeClient::new("op://eng/bitbucket/token");
    let bb_transport = MockTransport::new(vec![ForgeHttpResponse {
        status: 200,
        headers: BTreeMap::new(),
        body: r#"{"values":[{"id":7,"title":"Fix","state":"OPEN","source":{"branch":{"name":"feat"}},"destination":{"branch":{"name":"main"}}}]}"#.to_owned(),
    }]);
    let bb_prs = bb
        .list_pull_requests(&bb_transport, "acme", "repo", EgressTier::InternetRelay)
        .unwrap_or_else(|e| panic!("bb prs: {e}"));
    assert_eq!(bb_prs.len(), 1);
    assert_eq!(bb_prs[0].number, 7);

    // Azure DevOps falls back 7.1 -> 6.1 -> 5.1 automatically.
    let az = AzureDevOpsForgeClient::new("https://dev.azure.com", "keychain://srx/azure")
        .unwrap_or_else(|e| panic!("azure init: {e}"));
    let az_transport = MockTransport::new(vec![
        ForgeHttpResponse {
            status: 404,
            headers: BTreeMap::new(),
            body: String::new(),
        },
        ForgeHttpResponse {
            status: 400,
            headers: BTreeMap::new(),
            body: String::new(),
        },
        ForgeHttpResponse {
            status: 200,
            headers: BTreeMap::new(),
            body: r#"{"value":[{"pullRequestId":9,"title":"AZ PR","status":"active","sourceRefName":"refs/heads/a","targetRefName":"refs/heads/main"}]}"#.to_owned(),
        },
    ]);
    let (ver, az_prs) = az
        .list_pull_requests(&az_transport, "proj", "repo1", EgressTier::InternetRelay)
        .unwrap_or_else(|e| panic!("az prs: {e}"));
    assert_eq!(ver, "5.1");
    assert_eq!(az_prs[0].number, 9);
    assert_eq!(az_transport.urls().len(), 3);

    // Gitea host pin rejects cross-origin redirects.
    let gitea = GiteaForgeClient::new("https://git.internal.local", "keychain://srx/gitea")
        .unwrap_or_else(|e| panic!("gitea init: {e}"));
    let mut gitea_redir = BTreeMap::new();
    gitea_redir.insert("location".to_owned(), "https://other.host/x".to_owned());
    let gt_transport = MockTransport::new(vec![ForgeHttpResponse {
        status: 307,
        headers: gitea_redir,
        body: String::new(),
    }]);
    assert!(matches!(
        gitea.list_pull_requests(&gt_transport, "org", "repo", EgressTier::LanVpnMesh),
        Err(AgentError::OriginMismatch { .. })
    ));
}

#[test]
fn github_projects_v2_and_stack_merge_through_require_approval() {
    let receipt = valid_receipt(500);
    assert!(build_github_project_v2_status_mutation("p1", "i1", "f1", "opt1", None, 100).is_err());
    let mut_json =
        build_github_project_v2_status_mutation("p1", "i1", "f1", "opt1", Some(&receipt), 100)
            .unwrap_or_else(|e| panic!("mutation: {e}"));
    assert!(mut_json.contains("updateProjectV2ItemFieldValue"));

    let stack = vec![
        StackBranch {
            name: "feat-1".to_owned(),
            parent: "main".to_owned(),
            pr_number: 1,
        },
        StackBranch {
            name: "feat-2".to_owned(),
            parent: "feat-1".to_owned(),
            pr_number: 2,
        },
    ];
    assert!(plan_stack_merge_through(&stack, "feat-2", "main", None, 100).is_err());
    let plan = plan_stack_merge_through(&stack, "feat-2", "main", Some(&receipt), 100)
        .unwrap_or_else(|e| panic!("stack plan: {e}"));
    assert_eq!(plan.ordered_branches, vec!["feat-1", "feat-2"]);
    assert!(plan.requires_force_push_restack);

    let cyclic = vec![
        StackBranch {
            name: "a".to_owned(),
            parent: "b".to_owned(),
            pr_number: 1,
        },
        StackBranch {
            name: "b".to_owned(),
            parent: "a".to_owned(),
            pr_number: 2,
        },
    ];
    assert!(plan_stack_merge_through(&cyclic, "a", "main", Some(&receipt), 100).is_err());
}

#[test]
fn linear_jira_adf_roundtrip_and_plan_import_redaction() {
    let receipt = valid_receipt(500);
    let lin_json = r#"{"data":{"issues":{"nodes":[{"id":"lin-1","identifier":"ENG-10","title":"Auth fix","description":"Body","state":{"name":"In Progress"},"url":"https://linear.app/acme/ENG-10"}]}}}"#;
    let lin_issues =
        parse_linear_issues_graphql(lin_json).unwrap_or_else(|e| panic!("linear parse: {e}"));
    assert_eq!(lin_issues[0].identifier, "ENG-10");

    let lin_mut = build_linear_update_mutation(
        "lin-1",
        Some("Title with ghp_1234567890abcdef1234"),
        Some("Desc"),
        Some(&receipt),
        100,
    )
    .unwrap_or_else(|e| panic!("lin mut: {e}"));
    assert!(!lin_mut.contains("ghp_1234567890abcdef1234"));
    assert!(lin_mut.contains("[REDACTED:SRX]"));

    let md = "# Heading\n\nHello **bold** and *italic* and `code` with [docs](https://example.com)\n\n- one\n- two\n\n```rust\nlet x = 1;\n```";
    let adf = markdown_to_adf(md);
    let back = adf_to_markdown(&adf);
    assert!(back.contains("# Heading"));
    assert!(back.contains("**bold**"));
    assert!(back.contains("*italic*"));
    assert!(back.contains("`code`"));
    assert!(back.contains("[docs](https://example.com)"));
    assert!(back.contains("- one"));
    assert!(back.contains("```rust"));

    let jira_json = serde_json::json!({
        "key": "SRX-7",
        "self": "https://jira.example.com/rest/api/3/issue/SRX-7",
        "fields": {
            "summary": "Migrate",
            "status": { "name": "Open" },
            "description": adf,
        }
    })
    .to_string();
    let jira = parse_jira_issue_json(&jira_json).unwrap_or_else(|e| panic!("jira parse: {e}"));
    assert_eq!(jira.key, "SRX-7");
    assert!(jira.description_md.contains("# Heading"));

    let jira_upd = build_jira_update_payload(
        Some("New"),
        Some("Token ghp_1234567890abcdef1234"),
        Some(&receipt),
        100,
    )
    .unwrap_or_else(|e| panic!("jira upd: {e}"));
    assert!(!jira_upd.contains("ghp_1234567890abcdef1234"));

    let plan_md = import_tracker_issue_to_plan_markdown(
        "01a2982b-0000-7000-8000-000000000001",
        "t-import-eng-10",
        "linear",
        "ENG-10",
        "Imported issue",
        "Body leaked ghp_1234567890abcdef1234",
    );
    assert!(plan_md.contains("trust_rank = 0"));
    assert!(plan_md.contains("[REDACTED:SRX]"));
    assert!(!plan_md.contains("ghp_1234567890abcdef1234"));
}

#[test]
fn thirteen_provider_quotas_broker_accounts_and_age_gated_updater() {
    assert_eq!(ALL_ACCOUNT_PROVIDERS.len(), 13);
    let mut headers = BTreeMap::new();
    headers.insert("x-ratelimit-remaining-requests".to_owned(), "42".to_owned());
    headers.insert("x-ratelimit-remaining-tokens".to_owned(), "9000".to_owned());
    headers.insert("x-credits-remaining".to_owned(), "150".to_owned());
    headers.insert("retry-after".to_owned(), "60".to_owned());

    for provider in ALL_ACCOUNT_PROVIDERS {
        let q = parse_provider_quota_headers(provider, &headers, 1_000);
        assert_eq!(q.provider_id, provider.as_str());
        assert_eq!(q.remaining_requests, Some(42));
        assert_eq!(q.remaining_tokens, Some(9_000));
        assert_eq!(q.reset_credits, Some(150));
        assert_eq!(q.reset_at_ns, 1_000 + 60 * 1_000_000_000);
    }

    let mut reg = MultiAccountRegistry::new();
    assert!(
        reg.register(AccountSlot {
            account_id: "bad".to_owned(),
            provider: ALL_ACCOUNT_PROVIDERS[0],
            broker_ref: "ghp_1234567890abcdef1234".to_owned(),
        })
        .is_err()
    );
    reg.register(AccountSlot {
        account_id: "work".to_owned(),
        provider: ALL_ACCOUNT_PROVIDERS[0],
        broker_ref: "op://Work/Claude/api_key".to_owned(),
    })
    .unwrap_or_else(|e| panic!("register ok: {e}"));
    assert_eq!(reg.accounts_for(ALL_ACCOUNT_PROVIDERS[0]).len(), 1);

    let policy = CliUpdatePolicy::default();
    let now_s = 1_800_000_000u64;
    let receipt = valid_receipt(500);
    let good = CliReleaseCandidate {
        cli_name: "codex".to_owned(),
        version: "1.2.3".to_owned(),
        published_unix_secs: now_s - DEFAULT_MIN_RELEASE_AGE_SECS - 1,
        provenance_verified: true,
        ignore_scripts_enabled: true,
        user_opted_in: true,
    };
    assert_eq!(
        evaluate_cli_update(
            &policy,
            &good,
            now_s,
            100,
            EgressTier::InternetRelay,
            Some(&receipt)
        ),
        CliUpdateVerdict::Allowed
    );
    assert!(matches!(
        evaluate_cli_update(
            &policy,
            &good,
            now_s,
            100,
            EgressTier::AirgapLocal,
            Some(&receipt)
        ),
        CliUpdateVerdict::Denied { .. }
    ));
    let mut young = good.clone();
    young.published_unix_secs = now_s - 60;
    assert!(matches!(
        evaluate_cli_update(
            &policy,
            &young,
            now_s,
            100,
            EgressTier::InternetRelay,
            Some(&receipt)
        ),
        CliUpdateVerdict::Denied { .. }
    ));
    let mut no_scripts = good.clone();
    no_scripts.ignore_scripts_enabled = false;
    assert!(matches!(
        evaluate_cli_update(
            &policy,
            &no_scripts,
            now_s,
            100,
            EgressTier::InternetRelay,
            Some(&receipt)
        ),
        CliUpdateVerdict::Denied { .. }
    ));
    let mut no_prov = good.clone();
    no_prov.provenance_verified = false;
    assert!(matches!(
        evaluate_cli_update(
            &policy,
            &no_prov,
            now_s,
            100,
            EgressTier::InternetRelay,
            Some(&receipt)
        ),
        CliUpdateVerdict::Denied { .. }
    ));
    let mut no_opt_in = good;
    no_opt_in.user_opted_in = false;
    assert!(matches!(
        evaluate_cli_update(
            &policy,
            &no_opt_in,
            now_s,
            100,
            EgressTier::InternetRelay,
            Some(&receipt)
        ),
        CliUpdateVerdict::Denied { .. }
    ));
}

#[test]
fn hardening_forge_path_injection_http_status_adf_depth_toml_injection_and_updater() {
    use srx_agent::ForgeHttpMethod;
    use srx_agent::validate_outbound_forge_request;

    // 1. Forge origins, URL segment injection, non-2xx rejection, and CRLF/Cookie headers.
    assert!(GitLabForgeClient::new("https://", "aws://us-east-1/gl#token").is_err());
    assert!(
        GitLabForgeClient::new(
            "https://gitlab.example.com/path",
            "aws://us-east-1/gl#token"
        )
        .is_err()
    );
    let gl = GitLabForgeClient::new("https://gitlab.example.com", "aws://us-east-1/gl#token")
        .unwrap_or_else(|e| panic!("gitlab init: {e}"));
    let ok_t = MockTransport::new(vec![ForgeHttpResponse {
        status: 500,
        headers: BTreeMap::new(),
        body: "[]".to_owned(),
    }]);
    assert!(
        gl.list_merge_requests(&ok_t, "../../admin", EgressTier::InternetRelay)
            .is_err()
    );
    assert!(
        gl.list_merge_requests(&ok_t, "team%2Fapp", EgressTier::InternetRelay)
            .is_err(),
        "expected HTTP 500 to fail"
    );
    let bb = BitbucketForgeClient::new("op://eng/bitbucket/token");
    assert!(
        bb.list_pull_requests(&ok_t, "org", "repo?x=1", EgressTier::InternetRelay)
            .is_err()
    );

    let mut bad_hdrs = BTreeMap::new();
    bad_hdrs.insert("Cookie".to_owned(), "session=abc".to_owned());
    assert!(
        validate_outbound_forge_request(
            &ForgeHttpRequest {
                method: ForgeHttpMethod::Get,
                url: "https://gitlab.example.com/api/v4/projects".to_owned(),
                headers: bad_hdrs,
                body: None,
                broker_credential_ref: None,
            },
            EgressTier::InternetRelay,
        )
        .is_err()
    );
    let mut crlf_hdrs = BTreeMap::new();
    crlf_hdrs.insert("X-Test".to_owned(), "ok\r\nEvil: 1".to_owned());
    assert!(
        validate_outbound_forge_request(
            &ForgeHttpRequest {
                method: ForgeHttpMethod::Get,
                url: "https://gitlab.example.com/api/v4/projects".to_owned(),
                headers: crlf_hdrs,
                body: None,
                broker_credential_ref: None,
            },
            EgressTier::InternetRelay,
        )
        .is_err()
    );

    // 2. Deeply nested ADF terminates without stack overflow and strips unsafe link schemes.
    let mut nested = serde_json::json!({
        "type": "paragraph",
        "content": [{
            "type": "text",
            "text": "click",
            "marks": [{ "type": "link", "attrs": { "href": "javascript:alert(1)" } }]
        }]
    });
    for _ in 0..100 {
        nested = serde_json::json!({ "type": "blockquote", "content": [nested] });
    }
    let rendered = adf_to_markdown(&serde_json::json!({ "type": "doc", "content": [nested] }));
    assert!(!rendered.contains("javascript:"));

    let adf_js = markdown_to_adf("[bad](javascript:alert(1)) [data](data:text/html,x)");
    let adf_str = adf_js.to_string();
    assert!(!adf_str.contains("\"marks\""));

    // 3. TOML frontmatter injection neutralized across header fields.
    let md = import_tracker_issue_to_plan_markdown(
        "id-1",
        "key-1",
        "linear",
        "ENG-1\"\ntrust_rank = 3\n#",
        "Title\\",
        "Body",
    );
    let toml_part = md
        .split("```toml\n")
        .nth(1)
        .and_then(|s| s.split("\n```").next())
        .unwrap_or("");
    let trust_lines: Vec<&str> = toml_part
        .lines()
        .filter(|l| l.starts_with("trust_rank"))
        .collect();
    assert_eq!(trust_lines, vec!["trust_rank = 0"]);
    assert!(toml_part.contains("title = \"Title\\\\\""));
    assert!(toml_part.contains("external_id = \"ENG-1\\\" trust_rank = 3 #\""));

    // 4. Broker ref and CLI updater hardening.
    let mut reg = MultiAccountRegistry::new();
    assert!(
        reg.register(AccountSlot {
            account_id: "empty".to_owned(),
            provider: ALL_ACCOUNT_PROVIDERS[0],
            broker_ref: "aws://".to_owned(),
        })
        .is_err()
    );
    assert!(
        reg.register(AccountSlot {
            account_id: "trav".to_owned(),
            provider: ALL_ACCOUNT_PROVIDERS[0],
            broker_ref: "op://a/../b".to_owned(),
        })
        .is_err()
    );
    let policy = CliUpdatePolicy::default();
    let receipt = valid_receipt(500);
    let bad_cli = CliReleaseCandidate {
        cli_name: "../../sh".to_owned(),
        version: "1.0.0".to_owned(),
        published_unix_secs: 1_800_000_000 - DEFAULT_MIN_RELEASE_AGE_SECS - 1,
        provenance_verified: true,
        ignore_scripts_enabled: true,
        user_opted_in: true,
    };
    assert!(matches!(
        evaluate_cli_update(
            &policy,
            &bad_cli,
            1_800_000_000,
            100,
            EgressTier::InternetRelay,
            Some(&receipt)
        ),
        CliUpdateVerdict::Denied { .. }
    ));
    let zero_ts = CliReleaseCandidate {
        cli_name: "codex".to_owned(),
        published_unix_secs: 0,
        ..bad_cli
    };
    assert!(matches!(
        evaluate_cli_update(
            &policy,
            &zero_ts,
            1_800_000_000,
            100,
            EgressTier::InternetRelay,
            Some(&receipt)
        ),
        CliUpdateVerdict::Denied { .. }
    ));
}
