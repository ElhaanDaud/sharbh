//! Disassembly formatter and secret-scrubbing ANSI debug console (`FF-056`).

use srx_policy::{LinearSecretMatcher, SecretMatcher};
use std::collections::VecDeque;

/// Maximum instructions formatted by one [`DisassemblyView`] render.
pub const MAX_DISASM_INSTRUCTIONS: usize = 4_096;
/// Maximum retained entries inside [`AnsiDebugConsole`].
pub const MAX_CONSOLE_ENTRIES: usize = 2_048;
/// Maximum bytes retained per single console output line.
pub const MAX_CONSOLE_LINE_BYTES: usize = 16_384;

const REDACTION_TOKEN: &str = "[REDACTED:SRX]";

/// One decoded disassembly instruction returned from a DAP `disassemble` response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisassemblyInstruction {
    pub address: u64,
    pub opcode_bytes: Vec<u8>,
    pub mnemonic: String,
    pub operands: String,
    pub symbol: Option<String>,
    pub source_file: Option<String>,
    pub source_line: Option<u32>,
    pub is_current_pc: bool,
    pub has_breakpoint: bool,
}

/// Deterministic, terminal-safe disassembly table view.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DisassemblyView {
    pub instructions: Vec<DisassemblyInstruction>,
}

impl DisassemblyView {
    pub fn new(mut instructions: Vec<DisassemblyInstruction>) -> Self {
        if instructions.len() > MAX_DISASM_INSTRUCTIONS {
            instructions.truncate(MAX_DISASM_INSTRUCTIONS);
        }
        Self { instructions }
    }

    /// Formats instructions into aligned, escape-stripped plain text lines.
    pub fn format_lines(&self) -> Vec<String> {
        self.instructions
            .iter()
            .take(MAX_DISASM_INSTRUCTIONS)
            .map(|ins| {
                let pc = if ins.is_current_pc { '>' } else { ' ' };
                let bp = if ins.has_breakpoint { '●' } else { ' ' };
                let mut bytes_hex = String::new();
                for (i, b) in ins.opcode_bytes.iter().take(8).enumerate() {
                    if i > 0 {
                        bytes_hex.push(' ');
                    }
                    bytes_hex.push_str(&format!("{b:02x}"));
                }
                let mnemonic = strip_all_escapes_and_controls(&ins.mnemonic);
                let operands = strip_all_escapes_and_controls(&ins.operands);
                let mut line = if operands.is_empty() {
                    format!(
                        "{pc}{bp} 0x{:016x}  {bytes_hex:<23}  {mnemonic}",
                        ins.address
                    )
                } else {
                    format!(
                        "{pc}{bp} 0x{:016x}  {bytes_hex:<23}  {mnemonic} {operands}",
                        ins.address
                    )
                };
                match (&ins.symbol, &ins.source_file, ins.source_line) {
                    (Some(sym), Some(file), Some(ln)) => {
                        line.push_str(&format!(
                            "  ; {} @ {}:{}",
                            strip_all_escapes_and_controls(sym),
                            strip_all_escapes_and_controls(file),
                            ln
                        ));
                    }
                    (Some(sym), _, _) => {
                        line.push_str(&format!("  ; {}", strip_all_escapes_and_controls(sym)));
                    }
                    (None, Some(file), Some(ln)) => {
                        line.push_str(&format!(
                            "  ; {}:{}",
                            strip_all_escapes_and_controls(file),
                            ln
                        ));
                    }
                    _ => {}
                }
                line
            })
            .collect()
    }
}

/// Source channel of a debug console output entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleCategory {
    Stdout,
    Stderr,
    Telemetry,
    Console,
}

/// Sanitized debug console entry with safe SGR display text and plain scrubbed text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsoleEntry {
    pub seq: u64,
    pub category: ConsoleCategory,
    pub display_text: String,
    pub plain_text: String,
    pub redacted_secrets: u32,
    pub timestamp_ns: i64,
}

/// Bounded ANSI debug console that redacts secrets before storing or exporting to prompts.
#[derive(Debug)]
pub struct AnsiDebugConsole {
    entries: VecDeque<ConsoleEntry>,
    next_seq: u64,
    matcher: LinearSecretMatcher,
}

impl Default for AnsiDebugConsole {
    fn default() -> Self {
        Self::new()
    }
}

impl AnsiDebugConsole {
    pub fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            next_seq: 1,
            matcher: LinearSecretMatcher::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn entries(&self) -> &VecDeque<ConsoleEntry> {
        &self.entries
    }

    /// Strips unsafe terminal escapes, redacts secrets, and appends one bounded entry.
    pub fn push(
        &mut self,
        category: ConsoleCategory,
        raw_output: &str,
        timestamp_ns: i64,
    ) -> ConsoleEntry {
        let bounded = if raw_output.len() > MAX_CONSOLE_LINE_BYTES {
            let mut end = MAX_CONSOLE_LINE_BYTES;
            while !raw_output.is_char_boundary(end) {
                end = end.saturating_sub(1);
            }
            &raw_output[..end]
        } else {
            raw_output
        };

        let sgr_only = sanitize_preserve_sgr(bounded);
        let plain_raw = strip_all_escapes_and_controls(bounded);
        let (display_text, disp_redacted) = scrub_debug_secrets(&self.matcher, &sgr_only);
        let (plain_text, plain_redacted) = scrub_debug_secrets(&self.matcher, &plain_raw);

        let entry = ConsoleEntry {
            seq: self.next_seq,
            category,
            display_text,
            plain_text,
            redacted_secrets: disp_redacted.max(plain_redacted),
            timestamp_ns,
        };
        self.next_seq = self.next_seq.saturating_add(1);
        if self.entries.len() >= MAX_CONSOLE_ENTRIES {
            let _ = self.entries.pop_front();
        }
        self.entries.push_back(entry.clone());
        entry
    }

    /// Exports the latest `max_entries` scrubbed plain-text lines for agent prompts.
    pub fn export_for_agent_prompt(&self, max_entries: usize) -> String {
        let skip = self.entries.len().saturating_sub(max_entries);
        let mut out = String::new();
        for entry in self.entries.iter().skip(skip) {
            out.push_str(&entry.plain_text);
            out.push('\n');
        }
        out
    }
}

fn is_bidi_override(ch: char) -> bool {
    matches!(
        ch,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
    )
}

/// Strips OSC, DCS, APC, C1, non-SGR CSI, Bidi overrides, and control characters,
/// preserving safe SGR color sequences (`\x1b[...m`).
fn sanitize_preserve_sgr(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    let mut seq = String::new();
                    let mut terminator = None;
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            terminator = Some(next);
                            break;
                        }
                        if seq.len() < 32 {
                            seq.push(next);
                        }
                    }
                    if terminator == Some('m')
                        && seq.bytes().all(|b| b.is_ascii_digit() || b == b';')
                    {
                        out.push_str("\x1b[");
                        out.push_str(&seq);
                        out.push('m');
                    }
                }
                Some(']') | Some('P') | Some('_') | Some('^') | Some('X') => {
                    let _ = chars.next();
                    let mut prev_esc = false;
                    for next in chars.by_ref() {
                        if next == '\x07' || (prev_esc && next == '\\') {
                            break;
                        }
                        prev_esc = next == '\x1b';
                    }
                }
                Some(_) => {
                    let _ = chars.next();
                }
                None => {}
            }
            continue;
        }
        if is_bidi_override(ch) || ('\u{0080}'..='\u{009F}').contains(&ch) {
            continue;
        }
        if ch.is_control() && !matches!(ch, '\t' | '\n') {
            continue;
        }
        out.push(ch);
    }
    out
}

/// Strips every ANSI escape sequence, Bidi override, and control character.
pub fn strip_all_escapes_and_controls(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']') | Some('P') | Some('_') | Some('^') | Some('X') => {
                    let _ = chars.next();
                    let mut prev_esc = false;
                    for next in chars.by_ref() {
                        if next == '\x07' || (prev_esc && next == '\\') {
                            break;
                        }
                        prev_esc = next == '\x1b';
                    }
                }
                Some(_) => {
                    let _ = chars.next();
                }
                None => {}
            }
            continue;
        }
        if is_bidi_override(ch) || ('\u{0080}'..='\u{009F}').contains(&ch) {
            continue;
        }
        if ch.is_control() {
            if matches!(ch, '\t' | '\n') {
                out.push(' ');
            }
            continue;
        }
        out.push(ch);
    }
    out
}

/// Redacts `LinearSecretMatcher` tokens plus `Bearer`/`Basic` and key=value credential fragments.
pub fn scrub_debug_secrets(matcher: &LinearSecretMatcher, input: &str) -> (String, u32) {
    let (mut text, mut count) = matcher.redact(input);
    for prefix in ["Bearer ", "bearer ", "Basic ", "basic "] {
        let mut cursor = 0usize;
        while let Some(rel) = text[cursor..].find(prefix) {
            let start = cursor + rel + prefix.len();
            let mut end = start;
            while end < text.len() {
                let b = text.as_bytes()[end];
                if b.is_ascii_whitespace() || matches!(b, b'"' | b'\'' | b',' | b';' | b')') {
                    break;
                }
                end += 1;
            }
            if end > start && &text[start..end] != REDACTION_TOKEN {
                text.replace_range(start..end, REDACTION_TOKEN);
                count = count.saturating_add(1);
                cursor = start + REDACTION_TOKEN.len();
            } else {
                cursor = start;
            }
        }
    }
    for key in ["password=", "cookie=", "token=", "secret=", "api_key="] {
        let lower = text.to_ascii_lowercase();
        let mut matches = Vec::new();
        let mut cursor = 0usize;
        while let Some(rel) = lower[cursor..].find(key) {
            let val_start = cursor + rel + key.len();
            let mut val_end = val_start;
            while val_end < lower.len() {
                let b = lower.as_bytes()[val_end];
                if b.is_ascii_whitespace() || matches!(b, b'&' | b';' | b'"' | b'\'' | b',' | b')')
                {
                    break;
                }
                val_end += 1;
            }
            if val_end > val_start && &text[val_start..val_end] != REDACTION_TOKEN {
                matches.push((val_start, val_end));
            }
            cursor = val_end.max(val_start + 1);
        }
        for (s, e) in matches.into_iter().rev() {
            text.replace_range(s..e, REDACTION_TOKEN);
            count = count.saturating_add(1);
        }
    }
    (text, count)
}
