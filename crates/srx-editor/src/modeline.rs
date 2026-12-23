//! TextMate/LSP snippet expansion and passive Vim/Emacs modeline parsing (`FF-150`).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, and `wasm32`-clean. Modelines parse only
//! passive display settings and never execute commands.

use std::collections::BTreeMap;
use std::ops::Range;

/// Maximum permitted `tab_size` accepted from a modeline.
pub const MAX_MODELINE_TAB_SIZE: usize = 16;
/// Maximum lines checked at top/bottom of a file for modelines.
pub const MAX_MODELINE_SCAN_LINES: usize = 5;

/// One expanded snippet tabstop placeholder or linked mirror occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZedSnippetTabstop {
    pub index: u32,
    pub ranges: Vec<Range<usize>>,
    pub choices: Vec<String>,
}

/// Interactive state produced by expanding a snippet template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZedExpandedSnippet {
    pub text: String,
    pub tabstops: Vec<ZedSnippetTabstop>,
    pub active_pos: usize,
}

impl ZedExpandedSnippet {
    /// Returns the active tabstop, or `None` when none exist.
    pub fn active_tabstop(&self) -> Option<&ZedSnippetTabstop> {
        self.tabstops.get(self.active_pos)
    }

    /// Advances to the next tabstop (`$0` last). Returns `None` at the end.
    pub fn next_tabstop(&mut self) -> Option<&ZedSnippetTabstop> {
        if self.active_pos + 1 < self.tabstops.len() {
            self.active_pos += 1;
            self.tabstops.get(self.active_pos)
        } else {
            None
        }
    }

    /// Moves back to the previous tabstop. Returns `None` at the first stop.
    pub fn prev_tabstop(&mut self) -> Option<&ZedSnippetTabstop> {
        if self.active_pos > 0 {
            self.active_pos -= 1;
            self.tabstops.get(self.active_pos)
        } else {
            None
        }
    }

    /// Replaces the active tabstop and all linked mirror occurrences with `replacement`.
    pub fn apply_active_edit(&mut self, replacement: &str) -> bool {
        let Some(stop) = self.tabstops.get(self.active_pos) else {
            return false;
        };
        let target_ranges = stop.ranges.clone();
        if target_ranges.is_empty() {
            return false;
        }
        let mut sorted = target_ranges.clone();
        sorted.sort_by_key(|r| r.start);

        // Apply edits back-to-front so earlier offsets stay valid.
        for r in sorted.iter().rev() {
            if r.end <= self.text.len() && r.start <= r.end {
                self.text.replace_range(r.clone(), replacement);
            }
        }

        // Shift all stored ranges to reflect cumulative byte deltas.
        let new_len = replacement.len();
        let active_idx = self.active_pos;
        let active_stop_num = self.tabstops[active_idx].index;

        let map_offset = |off: usize, is_end: bool| -> usize {
            let mut delta: isize = 0;
            for r in &sorted {
                if r.end < off || (is_end && r.end == off) {
                    delta += new_len as isize - (r.end - r.start) as isize;
                } else if r.start < off && off < r.end {
                    let pos = (off - r.start).min(new_len);
                    return (r.start as isize + delta + pos as isize).max(0) as usize;
                }
            }
            (off as isize + delta).max(0) as usize
        };

        for ts in &mut self.tabstops {
            if ts.index == active_stop_num {
                let mut updated = Vec::with_capacity(sorted.len());
                let mut delta: isize = 0;
                for r in &sorted {
                    let s = (r.start as isize + delta).max(0) as usize;
                    updated.push(s..s + new_len);
                    delta += new_len as isize - (r.end - r.start) as isize;
                }
                ts.ranges = updated;
            } else {
                ts.ranges = ts
                    .ranges
                    .iter()
                    .map(|r| map_offset(r.start, false)..map_offset(r.end, true))
                    .collect();
            }
        }
        true
    }
}

/// Parses and expands a TextMate/LSP snippet template (`$1`, `$0`, `${1:default}`, `${1|a,b|}`).
pub fn parse_and_expand_snippet(template: &str) -> ZedExpandedSnippet {
    let mut text = String::with_capacity(template.len());
    let mut stops: BTreeMap<u32, (Vec<Range<usize>>, Vec<String>)> = BTreeMap::new();
    let mut defaults: BTreeMap<u32, String> = BTreeMap::new();
    let chars: Vec<(usize, char)> = template.char_indices().collect();
    let mut i = 0usize;

    while i < chars.len() {
        let (_, ch) = chars[i];
        if ch == '\\' && i + 1 < chars.len() {
            let next = chars[i + 1].1;
            if matches!(next, '$' | '}' | '\\' | ',') {
                text.push(next);
                i += 2;
                continue;
            }
        }
        if ch == '$' && i + 1 < chars.len() {
            let next = chars[i + 1].1;
            if next.is_ascii_digit() {
                let mut j = i + 1;
                let mut num_str = String::new();
                while j < chars.len() && chars[j].1.is_ascii_digit() {
                    num_str.push(chars[j].1);
                    j += 1;
                }
                if let Ok(index) = num_str.parse::<u32>() {
                    let start = text.len();
                    if let Some(def) = defaults.get(&index) {
                        text.push_str(def);
                    }
                    let end = text.len();
                    stops.entry(index).or_default().0.push(start..end);
                    i = j;
                    continue;
                }
            } else if next == '{'
                && let Some(close_idx) = find_matching_brace(&chars, i + 1)
            {
                let inner_start = chars[i + 2].0;
                let inner_end = chars[close_idx].0;
                let inner = &template[inner_start..inner_end];
                if let Some((index, body, choices)) = parse_braced_placeholder(inner) {
                    let start = text.len();
                    let effective_body = if body.is_empty() {
                        defaults.get(&index).cloned().unwrap_or_default()
                    } else {
                        body
                    };
                    text.push_str(&effective_body);
                    let end = text.len();
                    if !effective_body.is_empty() {
                        defaults.entry(index).or_insert(effective_body);
                    }
                    let entry = stops.entry(index).or_default();
                    entry.0.push(start..end);
                    if entry.1.is_empty() && !choices.is_empty() {
                        entry.1 = choices;
                    }
                    i = close_idx + 1;
                    continue;
                }
            }
        }
        text.push(ch);
        i += 1;
    }

    let mut tabstops = Vec::with_capacity(stops.len());
    let mut final_stop = None;
    for (index, (ranges, choices)) in stops {
        let stop = ZedSnippetTabstop {
            index,
            ranges,
            choices,
        };
        if index == 0 {
            final_stop = Some(stop);
        } else {
            tabstops.push(stop);
        }
    }
    if let Some(s0) = final_stop {
        tabstops.push(s0);
    }

    ZedExpandedSnippet {
        text,
        tabstops,
        active_pos: 0,
    }
}

fn find_matching_brace(chars: &[(usize, char)], open_idx: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open_idx;
    while i < chars.len() {
        let (_, ch) = chars[i];
        if ch == '\\' {
            i += 2;
            continue;
        }
        if ch == '{' {
            depth += 1;
        } else if ch == '}' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn parse_braced_placeholder(inner: &str) -> Option<(u32, String, Vec<String>)> {
    let digits_end = inner.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits_end == 0 {
        return None;
    }
    let index = inner[..digits_end].parse::<u32>().ok()?;
    let rest = &inner[digits_end..];
    if rest.is_empty() {
        return Some((index, String::new(), Vec::new()));
    }
    if let Some(default_val) = rest.strip_prefix(':') {
        let unescaped = default_val
            .replace("\\$", "$")
            .replace("\\}", "}")
            .replace("\\\\", "\\");
        return Some((index, unescaped, Vec::new()));
    }
    if let Some(choice_inner) = rest.strip_prefix('|').and_then(|s| s.strip_suffix('|')) {
        let choices: Vec<String> = choice_inner
            .split(',')
            .map(|c| c.replace("\\,", ",").trim().to_owned())
            .filter(|c| !c.is_empty())
            .collect();
        let first = choices.first().cloned().unwrap_or_default();
        return Some((index, first, choices));
    }
    None
}

/// Passive display settings parsed from Vim or Emacs modelines.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelineSettings {
    pub tab_size: Option<usize>,
    pub hard_tabs: Option<bool>,
    pub language: Option<String>,
    pub soft_wrap: Option<bool>,
}

/// Parses Vim and Emacs modelines from the top and bottom lines of a file.
///
/// Only accepts passive display properties (`tab_size`, `hard_tabs`, `language`, `soft_wrap`).
/// Ignores all executable or security-sensitive options.
pub fn parse_modeline(head_lines: &[&str], tail_lines: &[&str]) -> ModelineSettings {
    let mut out = ModelineSettings::default();
    for line in head_lines
        .iter()
        .take(MAX_MODELINE_SCAN_LINES)
        .chain(tail_lines.iter().rev().take(MAX_MODELINE_SCAN_LINES))
    {
        if !parse_emacs_modeline(line, &mut out) {
            parse_vim_modeline(line, &mut out);
        }
    }
    out
}

fn parse_emacs_modeline(line: &str, out: &mut ModelineSettings) -> bool {
    let Some(start) = line.find("-*-") else {
        return false;
    };
    let rest = &line[start + 3..];
    let Some(end) = rest.find("-*-") else {
        return false;
    };
    let body = rest[..end].trim();
    if body.is_empty() {
        return true;
    }
    if !body.contains(':') {
        let lang = sanitize_lang_token(body);
        if let Some(l) = lang {
            out.language = Some(l);
        }
        return true;
    }
    for pair in body.split(';') {
        let Some((raw_k, raw_v)) = pair.split_once(':') else {
            continue;
        };
        let key = raw_k.trim().to_ascii_lowercase();
        let val = raw_v.trim();
        match key.as_str() {
            "mode" => {
                if let Some(l) = sanitize_lang_token(val) {
                    out.language = Some(l);
                }
            }
            "tab-width" => {
                if let Ok(n) = val.parse::<usize>()
                    && (1..=MAX_MODELINE_TAB_SIZE).contains(&n)
                {
                    out.tab_size = Some(n);
                }
            }
            "indent-tabs-mode" => match val.to_ascii_lowercase().as_str() {
                "nil" | "false" => out.hard_tabs = Some(false),
                "t" | "true" => out.hard_tabs = Some(true),
                _ => {}
            },
            "word-wrap" => {
                if val.eq_ignore_ascii_case("t") {
                    out.soft_wrap = Some(true);
                } else if val.eq_ignore_ascii_case("nil") {
                    out.soft_wrap = Some(false);
                }
            }
            _ => {}
        }
    }
    true
}

fn parse_vim_modeline(line: &str, out: &mut ModelineSettings) {
    let markers = ["vim:", "vi:", "ex:"];
    let Some(pos) = markers.iter().filter_map(|m| line.find(m)).min() else {
        return;
    };
    let after_colon = match line[pos..].split_once(':') {
        Some((_, rest)) => rest,
        None => return,
    };
    // Support both `vim: set ts=4 et:` and `vim: ts=4 et`.
    let trimmed = after_colon.trim();
    let body = if let Some(rest) = trimmed
        .strip_prefix("set ")
        .or_else(|| trimmed.strip_prefix("se "))
    {
        rest.split(':').next().unwrap_or(rest)
    } else {
        trimmed.split(':').next().unwrap_or(trimmed)
    };
    for token in body.split_whitespace() {
        let lower = token.to_ascii_lowercase();
        match lower.as_str() {
            "et" | "expandtab" => out.hard_tabs = Some(false),
            "noet" | "noexpandtab" => out.hard_tabs = Some(true),
            "wrap" => out.soft_wrap = Some(true),
            "nowrap" => out.soft_wrap = Some(false),
            _ => {
                if let Some((k, v)) = token.split_once('=') {
                    let key = k.trim().to_ascii_lowercase();
                    let val = v.trim();
                    match key.as_str() {
                        "ts" | "tabstop" | "sw" | "shiftwidth" | "sts" | "softtabstop" => {
                            if let Ok(n) = val.parse::<usize>()
                                && (1..=MAX_MODELINE_TAB_SIZE).contains(&n)
                            {
                                out.tab_size = Some(n);
                            }
                        }
                        "ft" | "filetype" | "syntax" => {
                            if let Some(l) = sanitize_lang_token(val) {
                                out.language = Some(l);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

fn sanitize_lang_token(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 32 {
        return None;
    }
    if trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'+' | b'#'))
    {
        Some(trimmed.to_ascii_lowercase())
    } else {
        None
    }
}
