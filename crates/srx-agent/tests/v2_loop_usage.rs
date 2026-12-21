#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `50`-generation unified `/loop` and redacted local usage parsers.

use srx_agent::{
    MAX_USAGE_LOG_BYTES, UnifiedLoopDriver, UnifiedLoopStepOutcome, UsageSourceTool,
    V02_LOOP_MAX_GENERATIONS, parse_usage_log_file, parse_usage_log_str,
};
use srx_proto::{LoopConfigDto, SessionId};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir =
        std::env::temp_dir().join(format!("srx-agent-v2-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn unified_loop_runs_beyond_v01_cap_up_to_50_generations_and_survives_snapshot()
-> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(V02_LOOP_MAX_GENERATIONS, 50);
    let cfg = LoopConfigDto {
        verify_cmd: "cargo test".to_owned(),
        max_generations: 50,
        max_attempts_per_generation: 1,
        max_stalls: 3,
        task_usd_cap_micros: 100_000_000,
    };
    let mut driver = UnifiedLoopDriver::new("t-loop-50", cfg, SessionId([1u8; 16]))?;

    // Run 15 distinct progressing generations (exceeds v0.1.0 cap of 10).
    for step in 1..=15u32 {
        let out = driver.record_verify_result(
            1,
            true,
            &format!("unique failure message #{step}"),
            vec!["src/lib.rs".to_owned()],
            100,
        )?;
        assert!(
            matches!(out, UnifiedLoopStepOutcome::NextGeneration { .. }),
            "step {step} failed: {out:?}"
        );
    }

    let snap = driver.snapshot();
    let mut restored = UnifiedLoopDriver::from_snapshot(snap)?;
    assert_eq!(restored.snapshot().generation, 16);

    // Advance from generation 16 through 49 -> 50, then verify generation 50 halts cleanly.
    for step in 16..50u32 {
        let out = restored.record_verify_result(
            1,
            true,
            &format!("unique failure message #{step}"),
            vec!["src/lib.rs".to_owned()],
            100,
        )?;
        assert!(
            matches!(out, UnifiedLoopStepOutcome::NextGeneration { .. }),
            "step {step} failed: {out:?}"
        );
    }
    let final_out = restored.record_verify_result(
        1,
        true,
        "unique failure message #50",
        vec!["src/lib.rs".to_owned()],
        100,
    )?;
    assert!(matches!(final_out, UnifiedLoopStepOutcome::Halted { .. }));
    Ok(())
}

#[test]
fn usage_parsers_parse_all_four_tools_redact_secrets_and_enforce_bounds()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (
            UsageSourceTool::Claude,
            "{\"session_id\":\"s-c\",\"model\":\"claude-sonnet\",\"usage\":{\"input_tokens\":100,\"output_tokens\":40,\"cache_read_input_tokens\":12},\"cost_usd\":0.01,\"summary\":\"key=ghp_1234567890abcdefghij\",\"recorded_ns\":100}\nnot-json\n[]\n",
            "claude",
            "claude-sonnet",
            100u64,
            40u64,
            12u64,
            10_000u64,
        ),
        (
            UsageSourceTool::Codex,
            "{\"thread_id\":\"s-x\",\"model\":\"gpt-5\",\"usage\":{\"prompt_tokens\":200,\"completion_tokens\":80,\"cached_tokens\":20},\"cost_micro_usd\":5000,\"note\":\"tok=sk-proj-secret12345678\",\"recorded_ns\":200}\n",
            "codex",
            "gpt-5",
            200,
            80,
            20,
            5_000,
        ),
        (
            UsageSourceTool::OpenCode,
            "{\"session_key\":\"s-o\",\"model_id\":\"local-qwen\",\"tokens\":{\"input\":50,\"output\":25,\"cache_read\":5},\"cost_micro_usd\":0,\"summary\":\"aws=AKIAIOSFODNN7EXAMPLE\",\"recorded_ns\":300}\n",
            "opencode",
            "local-qwen",
            50,
            25,
            5,
            0,
        ),
        (
            UsageSourceTool::Muse,
            "{\"conversation_id\":\"s-m\",\"model\":\"muse-1\",\"metrics\":{\"input_tokens\":30,\"output_tokens\":15,\"cache_read_tokens\":0},\"cost_usd\":0.002,\"summary\":\"clean note\",\"recorded_ns\":400}\n",
            "muse",
            "muse-1",
            30,
            15,
            0,
            2_000,
        ),
    ];

    for (tool, body, expected_tool, expected_model, in_t, out_t, cache_t, usd) in cases {
        let rep = parse_usage_log_str(tool, body);
        assert_eq!(rep.events.len(), 1);
        let ev = &rep.events[0];
        assert_eq!(ev.source_tool.as_str(), expected_tool);
        assert_eq!(ev.model_id, expected_model);
        assert_eq!(ev.input_tokens, in_t);
        assert_eq!(ev.output_tokens, out_t);
        assert_eq!(ev.cache_read_tokens, cache_t);
        assert_eq!(ev.estimated_usd_micros, usd);
        assert!(!ev.redacted_summary.contains("ghp_"));
        assert!(!ev.redacted_summary.contains("sk-proj-"));
        assert!(!ev.redacted_summary.contains("AKIA"));
        if tool != UsageSourceTool::Muse {
            assert!(ev.redacted_summary.contains("[REDACTED:SRX]"));
            assert!(rep.secrets_redacted >= 1);
        }
        let totals = rep
            .totals
            .get(&(expected_tool.to_owned(), expected_model.to_owned()))
            .ok_or("missing totals")?;
        assert_eq!(totals.event_count, 1);
        assert_eq!(totals.input_tokens, in_t);
    }

    // File safety checks: reject oversized file and Unix symlink.
    let dir = temp_dir("usage-files")?;
    let big = dir.join("big.ndjson");
    let big_file = std::fs::File::create(&big)?;
    big_file.set_len(MAX_USAGE_LOG_BYTES + 1)?;
    assert!(parse_usage_log_file(UsageSourceTool::Claude, &big).is_err());

    let clean = dir.join("clean.ndjson");
    std::fs::write(
        &clean,
        "{\"session_id\":\"s1\",\"model\":\"m1\",\"usage\":{\"input_tokens\":7,\"output_tokens\":3}}\n",
    )?;
    let parsed = parse_usage_log_file(UsageSourceTool::Claude, &clean)?;
    assert_eq!(parsed.events.len(), 1);

    #[cfg(unix)]
    {
        let link = dir.join("link.ndjson");
        std::os::unix::fs::symlink(&clean, &link)?;
        assert!(parse_usage_log_file(UsageSourceTool::Claude, &link).is_err());
    }

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
