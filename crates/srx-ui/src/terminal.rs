//! Pure-Rust, zero-dependency VT100/ANSI screen emulator and keystroke encoder.
//!
//! Parses incremental PTY UTF-8 streams into bounded screen grids with SGR 16/256/24-bit
//! color spans, alternate-screen switching, and sanitized OSC window titles.

use srx_icons::theme::Rgba8;
use std::collections::VecDeque;

/// Default terminal width in columns.
pub const DEFAULT_TERM_COLS: usize = 120;
/// Default terminal height in rows.
pub const DEFAULT_TERM_ROWS: usize = 24;
/// Maximum allowed terminal width in columns.
pub const MAX_TERM_COLS: usize = 240;
/// Maximum allowed terminal height in rows.
pub const MAX_TERM_ROWS: usize = 80;
/// Maximum scrollback history lines kept in memory.
pub const MAX_TERM_SCROLLBACK_LINES: usize = 1_000;
/// Maximum UTF-8 bytes retained for OSC window titles.
pub const MAX_OSC_TITLE_BYTES: usize = 128;
/// Maximum bytes buffered for a single CSI or OSC control sequence.
pub const MAX_CSI_PARAM_BYTES: usize = 64;
/// Maximum UTF-8 byte length accepted for a single encoded keystroke.
pub const MAX_KEYSTROKE_BYTES: usize = 256;

fn is_bidi_or_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{061C}'
            | '\u{FEFF}'
    )
}

/// Logical ANSI/VT100 terminal color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TerminalColor {
    #[default]
    Default,
    Ansi16(u8),
    Indexed256(u8),
    Rgb(u8, u8, u8),
}

impl TerminalColor {
    /// Converts this logical terminal color into an [`Rgba8`] color value.
    pub fn to_rgba8(self, default_fg: Rgba8, _default_bg: Rgba8, dark_surface: bool) -> Rgba8 {
        match self {
            Self::Default => default_fg,
            Self::Ansi16(idx) => ansi16_to_rgba8(idx, dark_surface),
            Self::Indexed256(idx) => indexed256_to_rgba8(idx, dark_surface),
            Self::Rgb(r, g, b) => Rgba8 { r, g, b, a: 255 },
        }
    }

    /// Converts this color as a cell background into an [`Rgba8`] color value.
    pub fn to_bg_rgba8(self, default_bg: Rgba8, dark_surface: bool) -> Rgba8 {
        match self {
            Self::Default => default_bg,
            Self::Ansi16(idx) => ansi16_to_rgba8(idx, dark_surface),
            Self::Indexed256(idx) => indexed256_to_rgba8(idx, dark_surface),
            Self::Rgb(r, g, b) => Rgba8 { r, g, b, a: 255 },
        }
    }
}

fn ansi16_to_rgba8(idx: u8, dark_surface: bool) -> Rgba8 {
    let dark: [(u8, u8, u8); 16] = [
        (30, 34, 44),    // 0 black
        (248, 113, 113), // 1 red
        (74, 222, 128),  // 2 green
        (250, 204, 21),  // 3 yellow
        (96, 165, 250),  // 4 blue
        (192, 132, 252), // 5 magenta
        (56, 189, 248),  // 6 cyan
        (226, 232, 240), // 7 white
        (100, 116, 139), // 8 bright black
        (252, 165, 165), // 9 bright red
        (134, 239, 172), // 10 bright green
        (253, 224, 71),  // 11 bright yellow
        (147, 197, 253), // 12 bright blue
        (216, 180, 254), // 13 bright magenta
        (125, 211, 252), // 14 bright cyan
        (248, 250, 252), // 15 bright white
    ];
    let light: [(u8, u8, u8); 16] = [
        (24, 24, 27),    // 0 black
        (185, 28, 28),   // 1 red
        (21, 128, 61),   // 2 green
        (161, 98, 7),    // 3 yellow
        (29, 78, 216),   // 4 blue
        (126, 34, 206),  // 5 magenta
        (14, 116, 144),  // 6 cyan
        (113, 113, 122), // 7 white
        (82, 82, 91),    // 8 bright black
        (220, 38, 38),   // 9 bright red
        (22, 163, 74),   // 10 bright green
        (202, 138, 4),   // 11 bright yellow
        (37, 99, 235),   // 12 bright blue
        (147, 51, 234),  // 13 bright magenta
        (8, 145, 178),   // 14 bright cyan
        (39, 39, 42),    // 15 bright white
    ];
    let table = if dark_surface { &dark } else { &light };
    let (r, g, b) = table[usize::from(idx & 0x0f)];
    Rgba8 { r, g, b, a: 255 }
}

fn indexed256_to_rgba8(idx: u8, dark_surface: bool) -> Rgba8 {
    if idx < 16 {
        return ansi16_to_rgba8(idx, dark_surface);
    }
    if idx >= 232 {
        let level = 8u8.saturating_add((idx - 232).saturating_mul(10));
        return Rgba8 {
            r: level,
            g: level,
            b: level,
            a: 255,
        };
    }
    let c = idx - 16;
    let r_idx = c / 36;
    let g_idx = (c / 6) % 6;
    let b_idx = c % 6;
    let step = |v: u8| if v == 0 { 0u8 } else { 55u8 + v * 40u8 };
    Rgba8 {
        r: step(r_idx),
        g: step(g_idx),
        b: step(b_idx),
        a: 255,
    }
}

/// Text attributes applied to a single terminal cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CellStyle {
    pub fg: TerminalColor,
    pub bg: TerminalColor,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub inverse: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cell {
    ch: char,
    style: CellStyle,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            style: CellStyle::default(),
        }
    }
}

/// Coalesced style run for one rendered terminal line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalSpan {
    pub text: String,
    pub fg: TerminalColor,
    pub bg: TerminalColor,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub inverse: bool,
    pub is_cursor: bool,
}

/// Single rendered row containing adjacent style spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalRenderRow {
    pub spans: Vec<TerminalSpan>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParserState {
    Ground,
    Esc,
    CharsetDesignate,
    Csi,
    Osc,
    IgnoreString,
    IgnoreStringEsc,
}

/// Stateful VT100/ANSI screen buffer and parser.
#[derive(Debug, Clone)]
pub struct TerminalScreen {
    cols: usize,
    rows: usize,
    grid: Vec<Vec<Cell>>,
    scrollback: VecDeque<Vec<Cell>>,
    alt_grid: Option<Vec<Vec<Cell>>>,
    alt_saved_cursor: Option<(usize, usize)>,
    cursor_row: usize,
    cursor_col: usize,
    saved_cursor: (usize, usize),
    cursor_visible: bool,
    pending_wrap: bool,
    style: CellStyle,
    title: String,
    scroll_offset: usize,
    state: ParserState,
    param_buf: String,
    csi_overflow: bool,
    osc_buf: String,
    osc_overflow: bool,
    osc_esc_pending: bool,
}

impl TerminalScreen {
    /// Creates a blank terminal screen with bounded dimensions.
    pub fn new(cols: usize, rows: usize) -> Self {
        let cols = cols.clamp(1, MAX_TERM_COLS);
        let rows = rows.clamp(1, MAX_TERM_ROWS);
        Self {
            cols,
            rows,
            grid: make_grid(cols, rows),
            scrollback: VecDeque::new(),
            alt_grid: None,
            alt_saved_cursor: None,
            cursor_row: 0,
            cursor_col: 0,
            saved_cursor: (0, 0),
            cursor_visible: true,
            pending_wrap: false,
            style: CellStyle::default(),
            title: String::new(),
            scroll_offset: 0,
            state: ParserState::Ground,
            param_buf: String::new(),
            csi_overflow: false,
            osc_buf: String::new(),
            osc_overflow: false,
            osc_esc_pending: false,
        }
    }

    /// Returns the sanitized OSC window title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns the current 0-based cursor `(row, col)`.
    pub fn cursor_position(&self) -> (usize, usize) {
        (self.cursor_row, self.cursor_col)
    }

    /// Returns `true` when the alternate screen buffer is active.
    pub fn is_alt_screen(&self) -> bool {
        self.alt_grid.is_some()
    }

    /// Returns the number of retained scrollback lines.
    pub fn scrollback_len(&self) -> usize {
        self.scrollback.len()
    }

    /// Returns the active scroll offset from the bottom (`0` is live).
    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    /// Scrolls the viewport up into history.
    pub fn scroll_up(&mut self, lines: usize) {
        let max_off = self.scrollback.len();
        self.scroll_offset = self.scroll_offset.saturating_add(lines).min(max_off);
    }

    /// Scrolls the viewport down toward live output.
    pub fn scroll_down(&mut self, lines: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(lines);
    }

    /// Returns the viewport to the live bottom row.
    pub fn snap_to_bottom(&mut self) {
        self.scroll_offset = 0;
    }

    /// Clears the active grid and scrollback buffer and resets parser state.
    pub fn clear(&mut self) {
        self.grid = make_grid(self.cols, self.rows);
        self.scrollback.clear();
        self.cursor_row = 0;
        self.cursor_col = 0;
        self.pending_wrap = false;
        self.scroll_offset = 0;
        self.style = CellStyle::default();
        self.state = ParserState::Ground;
        self.param_buf.clear();
        self.csi_overflow = false;
        self.osc_buf.clear();
        self.osc_overflow = false;
        self.osc_esc_pending = false;
    }

    /// Resizes the screen grid while keeping existing top-left content bounded.
    pub fn resize(&mut self, cols: usize, rows: usize) {
        let new_cols = cols.clamp(1, MAX_TERM_COLS);
        let new_rows = rows.clamp(1, MAX_TERM_ROWS);
        if new_cols == self.cols && new_rows == self.rows {
            return;
        }
        self.grid = resize_grid(&self.grid, new_cols, new_rows);
        if let Some(ref alt) = self.alt_grid {
            self.alt_grid = Some(resize_grid(alt, new_cols, new_rows));
        }
        self.cols = new_cols;
        self.rows = new_rows;
        self.cursor_row = self.cursor_row.min(new_rows - 1);
        self.cursor_col = self.cursor_col.min(new_cols - 1);
        self.saved_cursor = (
            self.saved_cursor.0.min(new_rows - 1),
            self.saved_cursor.1.min(new_cols - 1),
        );
        if let Some((r, c)) = self.alt_saved_cursor {
            self.alt_saved_cursor = Some((r.min(new_rows - 1), c.min(new_cols - 1)));
        }
        self.pending_wrap = false;
    }

    /// Feeds incremental UTF-8 PTY output into the VT100/ANSI state machine.
    pub fn feed(&mut self, data: &str) {
        for ch in data.chars() {
            match self.state {
                ParserState::Ground => self.handle_ground_char(ch),
                ParserState::Esc => self.handle_esc_char(ch),
                ParserState::CharsetDesignate => {
                    if ch == '\x1b' {
                        self.state = ParserState::Esc;
                    } else {
                        self.state = ParserState::Ground;
                    }
                }
                ParserState::Csi => self.handle_csi_char(ch),
                ParserState::Osc => self.handle_osc_char(ch),
                ParserState::IgnoreString => {
                    if matches!(ch, '\x07' | '\u{009c}' | '\x18' | '\x1a') {
                        self.state = ParserState::Ground;
                    } else if ch == '\x1b' {
                        self.state = ParserState::IgnoreStringEsc;
                    }
                }
                ParserState::IgnoreStringEsc => {
                    if matches!(ch, '\\' | '\x07' | '\u{009c}' | '\x18' | '\x1a') {
                        self.state = ParserState::Ground;
                    } else if ch != '\x1b' {
                        self.state = ParserState::IgnoreString;
                    }
                }
            }
        }
    }

    /// Returns visible screen rows coalesced into minimal style spans.
    pub fn visible_rows(&self, max_rows: usize) -> Vec<TerminalRenderRow> {
        let take_rows = max_rows.min(self.rows);
        let total = self.scrollback.len().saturating_add(self.rows);
        let view_end = total.saturating_sub(self.scroll_offset);
        let view_start = view_end.saturating_sub(take_rows);
        let show_cursor = self.scroll_offset == 0 && self.cursor_visible;
        let abs_cursor_row = self.scrollback.len().saturating_add(self.cursor_row);

        let mut out = Vec::with_capacity(take_rows);
        for abs_idx in view_start..view_end {
            let row_slice = if abs_idx < self.scrollback.len() {
                self.scrollback.get(abs_idx).map(Vec::as_slice)
            } else {
                self.grid
                    .get(abs_idx - self.scrollback.len())
                    .map(Vec::as_slice)
            };
            let Some(cells) = row_slice else {
                continue;
            };
            let cursor_col = if show_cursor && abs_idx == abs_cursor_row {
                Some(self.cursor_col.min(self.cols.saturating_sub(1)))
            } else {
                None
            };
            out.push(coalesce_row(cells, cursor_col));
        }
        out
    }

    fn handle_ground_char(&mut self, ch: char) {
        match ch {
            '\x1b' => self.state = ParserState::Esc,
            '\u{009b}' => {
                self.param_buf.clear();
                self.csi_overflow = false;
                self.state = ParserState::Csi;
            }
            '\u{009d}' => {
                self.osc_buf.clear();
                self.osc_overflow = false;
                self.osc_esc_pending = false;
                self.state = ParserState::Osc;
            }
            '\u{0090}' | '\u{0098}' | '\u{009e}' | '\u{009f}' => {
                self.state = ParserState::IgnoreString;
            }
            '\r' => {
                self.cursor_col = 0;
                self.pending_wrap = false;
            }
            '\n' | '\x0b' | '\x0c' => self.line_feed(),
            '\x08' => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                }
                self.pending_wrap = false;
            }
            '\t' => {
                let next_tab = ((self.cursor_col / 8) + 1) * 8;
                self.cursor_col = next_tab.min(self.cols.saturating_sub(1));
                self.pending_wrap = false;
            }
            '\x07' => {}
            c if c.is_control() || is_bidi_or_invisible(c) => {}
            c => self.put_char(c),
        }
    }

    fn handle_esc_char(&mut self, ch: char) {
        match ch {
            '[' => {
                self.param_buf.clear();
                self.csi_overflow = false;
                self.state = ParserState::Csi;
            }
            ']' => {
                self.osc_buf.clear();
                self.osc_overflow = false;
                self.osc_esc_pending = false;
                self.state = ParserState::Osc;
            }
            'P' | '_' | '^' | 'X' => self.state = ParserState::IgnoreString,
            '7' => {
                self.saved_cursor = (self.cursor_row, self.cursor_col);
                self.state = ParserState::Ground;
            }
            '8' => {
                let (r, c) = self.saved_cursor;
                self.cursor_row = r.min(self.rows - 1);
                self.cursor_col = c.min(self.cols - 1);
                self.pending_wrap = false;
                self.state = ParserState::Ground;
            }
            'M' => {
                self.reverse_index();
                self.state = ParserState::Ground;
            }
            'c' => {
                self.alt_grid = None;
                self.alt_saved_cursor = None;
                self.clear();
            }
            '(' | ')' | '*' | '+' => {
                // Consume the following charset designator byte cleanly.
                self.state = ParserState::CharsetDesignate;
            }
            '\x18' | '\x1a' => self.state = ParserState::Ground,
            _ => self.state = ParserState::Ground,
        }
    }

    fn handle_csi_char(&mut self, ch: char) {
        if ch == '\x1b' {
            self.state = ParserState::Esc;
            self.param_buf.clear();
            self.csi_overflow = false;
            return;
        }
        if matches!(ch, '\x18' | '\x1a') {
            self.state = ParserState::Ground;
            self.param_buf.clear();
            self.csi_overflow = false;
            return;
        }
        if ('@'..='~').contains(&ch) {
            let params = std::mem::take(&mut self.param_buf);
            let overflow = std::mem::take(&mut self.csi_overflow);
            self.state = ParserState::Ground;
            if !overflow {
                self.dispatch_csi(&params, ch);
            }
            return;
        }
        if self.param_buf.len() < MAX_CSI_PARAM_BYTES && (ch.is_ascii_graphic() || ch == ' ') {
            self.param_buf.push(ch);
        } else {
            self.csi_overflow = true;
        }
    }

    fn handle_osc_char(&mut self, ch: char) {
        if matches!(ch, '\x18' | '\x1a') {
            self.osc_buf.clear();
            self.osc_overflow = false;
            self.osc_esc_pending = false;
            self.state = ParserState::Ground;
            return;
        }
        if self.osc_esc_pending {
            if ch == '\\' || ch == '\x07' {
                self.osc_esc_pending = false;
                self.finish_osc();
                return;
            }
            if ch == '\x1b' {
                self.osc_esc_pending = true;
                self.osc_overflow = true;
                return;
            }
            self.osc_esc_pending = false;
            self.osc_overflow = true;
            return;
        }
        if ch == '\x07' || ch == '\u{009c}' {
            self.finish_osc();
            return;
        }
        if ch == '\x1b' {
            self.osc_esc_pending = true;
            return;
        }
        if !self.osc_overflow && self.osc_buf.len() < MAX_OSC_TITLE_BYTES + 8 {
            self.osc_buf.push(ch);
        } else {
            self.osc_overflow = true;
        }
    }

    fn finish_osc(&mut self) {
        self.state = ParserState::Ground;
        let payload = std::mem::take(&mut self.osc_buf);
        let overflow = self.osc_overflow;
        self.osc_overflow = false;
        self.osc_esc_pending = false;
        if overflow {
            return;
        }
        let Some((code, value)) = payload.split_once(';') else {
            return;
        };
        // Strictly drop OSC 52 (clipboard injection) and unknown commands.
        if code == "0" || code == "2" {
            let clean: String = value
                .chars()
                .filter(|c| !c.is_control() && !is_bidi_or_invisible(*c))
                .collect();
            self.title = truncate_utf8(&clean, MAX_OSC_TITLE_BYTES).to_owned();
        }
    }

    fn dispatch_csi(&mut self, raw_params: &str, final_ch: char) {
        let (is_private, body) = if let Some(rest) = raw_params.strip_prefix('?') {
            (true, rest)
        } else {
            (false, raw_params)
        };
        if is_private {
            self.dispatch_dec_private(body, final_ch);
            return;
        }
        let params: Vec<usize> = if body.is_empty() {
            Vec::new()
        } else {
            body.split(';')
                .map(|part| part.trim().parse::<usize>().unwrap_or(0))
                .collect()
        };
        let p0_default_1 = params.first().copied().unwrap_or(0).max(1);
        match final_ch {
            'H' | 'f' => {
                let row = params.first().copied().unwrap_or(1).max(1) - 1;
                let col = params.get(1).copied().unwrap_or(1).max(1) - 1;
                self.cursor_row = row.min(self.rows - 1);
                self.cursor_col = col.min(self.cols - 1);
                self.pending_wrap = false;
            }
            'A' => {
                self.cursor_row = self.cursor_row.saturating_sub(p0_default_1);
                self.pending_wrap = false;
            }
            'B' => {
                self.cursor_row = self
                    .cursor_row
                    .saturating_add(p0_default_1)
                    .min(self.rows - 1);
                self.pending_wrap = false;
            }
            'C' => {
                self.cursor_col = self
                    .cursor_col
                    .saturating_add(p0_default_1)
                    .min(self.cols - 1);
                self.pending_wrap = false;
            }
            'D' => {
                self.cursor_col = self.cursor_col.saturating_sub(p0_default_1);
                self.pending_wrap = false;
            }
            'E' => {
                self.cursor_row = self
                    .cursor_row
                    .saturating_add(p0_default_1)
                    .min(self.rows - 1);
                self.cursor_col = 0;
                self.pending_wrap = false;
            }
            'F' => {
                self.cursor_row = self.cursor_row.saturating_sub(p0_default_1);
                self.cursor_col = 0;
                self.pending_wrap = false;
            }
            'G' => {
                self.cursor_col = (p0_default_1 - 1).min(self.cols - 1);
                self.pending_wrap = false;
            }
            'd' => {
                self.cursor_row = (p0_default_1 - 1).min(self.rows - 1);
                self.pending_wrap = false;
            }
            'J' => self.erase_display(params.first().copied().unwrap_or(0)),
            'K' => self.erase_line(params.first().copied().unwrap_or(0)),
            'L' => self.insert_lines(p0_default_1),
            'M' => self.delete_lines(p0_default_1),
            '@' => self.insert_chars(p0_default_1),
            'P' => self.delete_chars(p0_default_1),
            'X' => self.erase_chars(p0_default_1),
            'S' => {
                for _ in 0..p0_default_1.min(self.rows) {
                    self.scroll_up_one();
                }
            }
            'T' => {
                for _ in 0..p0_default_1.min(self.rows) {
                    self.scroll_down_one();
                }
            }
            's' => self.saved_cursor = (self.cursor_row, self.cursor_col),
            'u' => {
                let (r, c) = self.saved_cursor;
                self.cursor_row = r.min(self.rows - 1);
                self.cursor_col = c.min(self.cols - 1);
                self.pending_wrap = false;
            }
            'm' => self.apply_sgr(&params),
            _ => {}
        }
    }

    fn dispatch_dec_private(&mut self, body: &str, final_ch: char) {
        if final_ch != 'h' && final_ch != 'l' {
            return;
        }
        let enable = final_ch == 'h';
        for part in body.split(';') {
            let Ok(mode) = part.trim().parse::<usize>() else {
                continue;
            };
            match mode {
                25 => self.cursor_visible = enable,
                47 | 1047 | 1049 => {
                    if enable {
                        self.enter_alt_screen();
                    } else {
                        self.exit_alt_screen();
                    }
                }
                _ => {}
            }
        }
    }

    fn enter_alt_screen(&mut self) {
        if self.alt_grid.is_some() {
            return;
        }
        let prev = std::mem::replace(&mut self.grid, make_grid(self.cols, self.rows));
        self.alt_grid = Some(prev);
        self.alt_saved_cursor = Some((self.cursor_row, self.cursor_col));
        self.cursor_row = 0;
        self.cursor_col = 0;
        self.pending_wrap = false;
        self.scroll_offset = 0;
    }

    fn exit_alt_screen(&mut self) {
        let Some(primary) = self.alt_grid.take() else {
            return;
        };
        self.grid = primary;
        if let Some((r, c)) = self.alt_saved_cursor.take() {
            self.cursor_row = r.min(self.rows - 1);
            self.cursor_col = c.min(self.cols - 1);
        }
        self.pending_wrap = false;
        self.scroll_offset = 0;
    }

    fn apply_sgr(&mut self, params: &[usize]) {
        if params.is_empty() {
            self.style = CellStyle::default();
            return;
        }
        let mut i = 0;
        while i < params.len() {
            match params[i] {
                0 => self.style = CellStyle::default(),
                1 => self.style.bold = true,
                2 => self.style.dim = true,
                3 => self.style.italic = true,
                4 => self.style.underline = true,
                7 => self.style.inverse = true,
                22 => {
                    self.style.bold = false;
                    self.style.dim = false;
                }
                23 => self.style.italic = false,
                24 => self.style.underline = false,
                27 => self.style.inverse = false,
                n @ 30..=37 => self.style.fg = TerminalColor::Ansi16((n - 30) as u8),
                39 => self.style.fg = TerminalColor::Default,
                n @ 40..=47 => self.style.bg = TerminalColor::Ansi16((n - 40) as u8),
                49 => self.style.bg = TerminalColor::Default,
                n @ 90..=97 => self.style.fg = TerminalColor::Ansi16((n - 90 + 8) as u8),
                n @ 100..=107 => self.style.bg = TerminalColor::Ansi16((n - 100 + 8) as u8),
                38 | 48 => {
                    let is_fg = params[i] == 38;
                    if let Some(color) = parse_extended_sgr_color(params, &mut i) {
                        if is_fg {
                            self.style.fg = color;
                        } else {
                            self.style.bg = color;
                        }
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn put_char(&mut self, ch: char) {
        if self.pending_wrap {
            self.cursor_col = 0;
            self.line_feed();
            self.pending_wrap = false;
        }
        if let Some(row) = self.grid.get_mut(self.cursor_row)
            && let Some(cell) = row.get_mut(self.cursor_col)
        {
            cell.ch = ch;
            cell.style = self.style;
        }
        if self.cursor_col + 1 >= self.cols {
            self.pending_wrap = true;
        } else {
            self.cursor_col += 1;
        }
    }

    fn line_feed(&mut self) {
        self.pending_wrap = false;
        if self.cursor_row + 1 < self.rows {
            self.cursor_row += 1;
        } else {
            self.scroll_up_one();
        }
    }

    fn reverse_index(&mut self) {
        self.pending_wrap = false;
        if self.cursor_row > 0 {
            self.cursor_row -= 1;
        } else {
            self.scroll_down_one();
        }
    }

    fn scroll_up_one(&mut self) {
        if self.grid.is_empty() {
            return;
        }
        let top = self.grid.remove(0);
        if self.alt_grid.is_none() {
            self.scrollback.push_back(top);
            while self.scrollback.len() > MAX_TERM_SCROLLBACK_LINES {
                self.scrollback.pop_front();
            }
            if self.scroll_offset > 0 {
                self.scroll_offset = (self.scroll_offset + 1).min(self.scrollback.len());
            }
        }
        self.grid.push(vec![Cell::default(); self.cols]);
    }

    fn scroll_down_one(&mut self) {
        if self.grid.is_empty() {
            return;
        }
        self.grid.pop();
        self.grid.insert(0, vec![Cell::default(); self.cols]);
    }

    fn erase_display(&mut self, mode: usize) {
        let blank = Cell {
            ch: ' ',
            style: CellStyle {
                bg: self.style.bg,
                ..CellStyle::default()
            },
        };
        match mode {
            0 => {
                if let Some(row) = self.grid.get_mut(self.cursor_row) {
                    for cell in row.iter_mut().skip(self.cursor_col) {
                        *cell = blank;
                    }
                }
                for row in self.grid.iter_mut().skip(self.cursor_row + 1) {
                    row.fill(blank);
                }
            }
            1 => {
                for row in self.grid.iter_mut().take(self.cursor_row) {
                    row.fill(blank);
                }
                if let Some(row) = self.grid.get_mut(self.cursor_row) {
                    for cell in row.iter_mut().take(self.cursor_col + 1) {
                        *cell = blank;
                    }
                }
            }
            2 => {
                for row in &mut self.grid {
                    row.fill(blank);
                }
            }
            3 => {
                for row in &mut self.grid {
                    row.fill(blank);
                }
                self.scrollback.clear();
                self.scroll_offset = 0;
            }
            _ => {}
        }
    }

    fn erase_line(&mut self, mode: usize) {
        let blank = Cell {
            ch: ' ',
            style: CellStyle {
                bg: self.style.bg,
                ..CellStyle::default()
            },
        };
        let Some(row) = self.grid.get_mut(self.cursor_row) else {
            return;
        };
        match mode {
            0 => {
                for cell in row.iter_mut().skip(self.cursor_col) {
                    *cell = blank;
                }
            }
            1 => {
                for cell in row.iter_mut().take(self.cursor_col + 1) {
                    *cell = blank;
                }
            }
            2 => row.fill(blank),
            _ => {}
        }
    }

    fn insert_lines(&mut self, count: usize) {
        let n = count.min(self.rows.saturating_sub(self.cursor_row));
        for _ in 0..n {
            self.grid.pop();
            self.grid
                .insert(self.cursor_row, vec![Cell::default(); self.cols]);
        }
    }

    fn delete_lines(&mut self, count: usize) {
        let n = count.min(self.rows.saturating_sub(self.cursor_row));
        for _ in 0..n {
            if self.cursor_row < self.grid.len() {
                self.grid.remove(self.cursor_row);
                self.grid.push(vec![Cell::default(); self.cols]);
            }
        }
    }

    fn insert_chars(&mut self, count: usize) {
        let Some(row) = self.grid.get_mut(self.cursor_row) else {
            return;
        };
        let n = count.min(self.cols.saturating_sub(self.cursor_col));
        for _ in 0..n {
            row.pop();
            row.insert(self.cursor_col, Cell::default());
        }
    }

    fn delete_chars(&mut self, count: usize) {
        let Some(row) = self.grid.get_mut(self.cursor_row) else {
            return;
        };
        let n = count.min(self.cols.saturating_sub(self.cursor_col));
        for _ in 0..n {
            if self.cursor_col < row.len() {
                row.remove(self.cursor_col);
                row.push(Cell::default());
            }
        }
    }

    fn erase_chars(&mut self, count: usize) {
        let Some(row) = self.grid.get_mut(self.cursor_row) else {
            return;
        };
        let end = self.cursor_col.saturating_add(count).min(self.cols);
        for cell in row.iter_mut().take(end).skip(self.cursor_col) {
            *cell = Cell::default();
        }
    }
}

fn parse_extended_sgr_color(params: &[usize], idx: &mut usize) -> Option<TerminalColor> {
    let mode = *params.get(*idx + 1)?;
    match mode {
        5 => {
            let color_idx = *params.get(*idx + 2)?;
            *idx += 2;
            Some(TerminalColor::Indexed256((color_idx & 0xff) as u8))
        }
        2 => {
            let r = *params.get(*idx + 2)?;
            let g = *params.get(*idx + 3)?;
            let b = *params.get(*idx + 4)?;
            *idx += 4;
            Some(TerminalColor::Rgb(
                (r & 0xff) as u8,
                (g & 0xff) as u8,
                (b & 0xff) as u8,
            ))
        }
        _ => None,
    }
}

fn make_grid(cols: usize, rows: usize) -> Vec<Vec<Cell>> {
    vec![vec![Cell::default(); cols]; rows]
}

fn resize_grid(grid: &[Vec<Cell>], new_cols: usize, new_rows: usize) -> Vec<Vec<Cell>> {
    let mut next = make_grid(new_cols, new_rows);
    let copy_rows = grid.len().min(new_rows);
    for (r, dst_row) in next.iter_mut().enumerate().take(copy_rows) {
        if let Some(src_row) = grid.get(r) {
            let copy_cols = src_row.len().min(new_cols);
            dst_row[..copy_cols].copy_from_slice(&src_row[..copy_cols]);
        }
    }
    next
}

fn truncate_utf8(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn coalesce_row(cells: &[Cell], cursor_col: Option<usize>) -> TerminalRenderRow {
    let mut last_used = cells
        .iter()
        .rposition(|c| c.ch != ' ' || c.style != CellStyle::default())
        .map(|i| i + 1)
        .unwrap_or(0);
    if let Some(col) = cursor_col {
        last_used = last_used.max(col.saturating_add(1).min(cells.len()));
    }
    if last_used == 0 {
        return TerminalRenderRow { spans: Vec::new() };
    }

    let mut spans: Vec<TerminalSpan> = Vec::new();
    for (col, cell) in cells.iter().enumerate().take(last_used) {
        let is_cursor = cursor_col == Some(col);
        if let Some(prev) = spans.last_mut()
            && !is_cursor
            && !prev.is_cursor
            && prev.fg == cell.style.fg
            && prev.bg == cell.style.bg
            && prev.bold == cell.style.bold
            && prev.dim == cell.style.dim
            && prev.italic == cell.style.italic
            && prev.underline == cell.style.underline
            && prev.inverse == cell.style.inverse
        {
            prev.text.push(cell.ch);
            continue;
        }
        spans.push(TerminalSpan {
            text: cell.ch.to_string(),
            fg: cell.style.fg,
            bg: cell.style.bg,
            bold: cell.style.bold,
            dim: cell.style.dim,
            italic: cell.style.italic,
            underline: cell.style.underline,
            inverse: cell.style.inverse,
            is_cursor,
        });
    }
    TerminalRenderRow { spans }
}

/// Encodes a GPUI keystroke event into raw VT100/PTY bytes.
pub fn encode_keystroke(
    key: &str,
    key_char: Option<&str>,
    ctrl: bool,
    shift: bool,
) -> Option<String> {
    let lower = key.to_ascii_lowercase();
    if ctrl {
        if lower.len() == 1 {
            let b = lower.as_bytes()[0];
            if b.is_ascii_lowercase() {
                return Some(((b - b'a') + 1) as char).map(|c| c.to_string());
            }
            match b {
                b'[' => return Some("\x1b".to_owned()),
                b'\\' => return Some("\x1c".to_owned()),
                b']' => return Some("\x1d".to_owned()),
                b' ' => return Some("\x00".to_owned()),
                _ => {}
            }
        }
        if lower == "space" {
            return Some("\x00".to_owned());
        }
    }

    match lower.as_str() {
        "enter" | "return" => Some("\r".to_owned()),
        "backspace" => Some("\x7f".to_owned()),
        "tab" => Some(if shift { "\x1b[Z" } else { "\t" }.to_owned()),
        "escape" => Some("\x1b".to_owned()),
        "up" => Some("\x1b[A".to_owned()),
        "down" => Some("\x1b[B".to_owned()),
        "right" => Some("\x1b[C".to_owned()),
        "left" => Some("\x1b[D".to_owned()),
        "home" => Some("\x1b[H".to_owned()),
        "end" => Some("\x1b[F".to_owned()),
        "pageup" => Some("\x1b[5~".to_owned()),
        "pagedown" => Some("\x1b[6~".to_owned()),
        "delete" => Some("\x1b[3~".to_owned()),
        "space" => Some(" ".to_owned()),
        _ => match key_char {
            Some(ch) if !ch.is_empty() => {
                if ch.len() <= MAX_KEYSTROKE_BYTES
                    && !ch
                        .chars()
                        .any(|c| c.is_control() || is_bidi_or_invisible(c))
                {
                    Some(ch.to_owned())
                } else {
                    None
                }
            }
            _ if key.chars().count() == 1
                && key.len() <= MAX_KEYSTROKE_BYTES
                && !key
                    .chars()
                    .any(|c| c.is_control() || is_bidi_or_invisible(c)) =>
            {
                Some(key.to_owned())
            }
            _ => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row_text(row: &TerminalRenderRow) -> String {
        row.spans.iter().map(|s| s.text.as_str()).collect()
    }

    #[test]
    fn parses_sgr_colors_attributes_and_reset() {
        let mut term = TerminalScreen::new(40, 6);
        term.feed("\x1b[1;31mERR\x1b[0m \x1b[38;5;208m256\x1b[0m \x1b[38;2;12;34;56;7mRGB\x1b[0m");
        let rows = term.visible_rows(6);
        let spans = &rows[0].spans;
        assert_eq!(spans[0].text, "ERR");
        assert!(spans[0].bold);
        assert_eq!(spans[0].fg, TerminalColor::Ansi16(1));

        let s256 = spans
            .iter()
            .find(|s| s.text == "256")
            .unwrap_or_else(|| panic!("expected 256 span"));
        assert_eq!(s256.fg, TerminalColor::Indexed256(208));

        let srgb = spans
            .iter()
            .find(|s| s.text == "RGB")
            .unwrap_or_else(|| panic!("expected RGB span"));
        assert_eq!(srgb.fg, TerminalColor::Rgb(12, 34, 56));
        assert!(srgb.inverse);
    }

    #[test]
    fn parses_split_csi_sequence_across_chunks() {
        let mut term = TerminalScreen::new(40, 6);
        term.feed("\x1b[38;2;");
        term.feed("10;20;30mHi");
        let rows = term.visible_rows(6);
        assert_eq!(rows[0].spans[0].text, "Hi");
        assert_eq!(rows[0].spans[0].fg, TerminalColor::Rgb(10, 20, 30));
    }

    #[test]
    fn handles_cursor_overwrite_and_erase_sequences() {
        let mut term = TerminalScreen::new(40, 6);
        term.feed("hello world\rYES  ");
        assert_eq!(row_text(&term.visible_rows(6)[0]), "YES   world");

        term.feed("\r\x1b[5C\x1b[K");
        assert_eq!(row_text(&term.visible_rows(6)[0]), "YES   ");

        term.feed("\x1b[2J\x1b[Hfresh");
        let rows = term.visible_rows(6);
        assert_eq!(row_text(&rows[0]), "fresh ");
        assert_eq!(term.cursor_position(), (0, 5));
    }

    #[test]
    fn switches_alternate_screen_and_restores_primary() {
        let mut term = TerminalScreen::new(40, 6);
        term.feed("primary");
        assert!(!term.is_alt_screen());
        term.feed("\x1b[?1049hALT");
        assert!(term.is_alt_screen());
        assert_eq!(row_text(&term.visible_rows(6)[0]), "ALT ");

        term.feed("\x1b[?1049l");
        assert!(!term.is_alt_screen());
        assert_eq!(row_text(&term.visible_rows(6)[0]), "primary ");
        assert_eq!(term.cursor_position(), (0, 7));
    }

    #[test]
    fn sanitizes_osc_title_and_drops_osc52() {
        let mut term = TerminalScreen::new(40, 6);
        term.feed("\x1b]2;zsh\tdev\x07");
        assert_eq!(term.title(), "zshdev");
        term.feed("\x1b]52;c;c2VjcmV0\x07");
        assert_eq!(term.title(), "zshdev");
    }

    #[test]
    fn caps_scrollback_at_max_lines() {
        let mut term = TerminalScreen::new(20, 4);
        for i in 0..1_250 {
            term.feed(&format!("line-{i}\r\n"));
        }
        assert_eq!(term.scrollback_len(), MAX_TERM_SCROLLBACK_LINES);
        term.scroll_up(9_999);
        assert_eq!(term.scroll_offset(), MAX_TERM_SCROLLBACK_LINES);
        term.snap_to_bottom();
        assert_eq!(term.scroll_offset(), 0);
    }

    #[test]
    fn encodes_live_keystrokes_for_pty() {
        assert_eq!(
            encode_keystroke("enter", None, false, false),
            Some("\r".to_owned())
        );
        assert_eq!(
            encode_keystroke("backspace", None, false, false),
            Some("\x7f".to_owned())
        );
        assert_eq!(
            encode_keystroke("tab", None, false, false),
            Some("\t".to_owned())
        );
        assert_eq!(
            encode_keystroke("tab", None, false, true),
            Some("\x1b[Z".to_owned())
        );
        assert_eq!(
            encode_keystroke("up", None, false, false),
            Some("\x1b[A".to_owned())
        );
        assert_eq!(
            encode_keystroke("down", None, false, false),
            Some("\x1b[B".to_owned())
        );
        assert_eq!(
            encode_keystroke("right", None, false, false),
            Some("\x1b[C".to_owned())
        );
        assert_eq!(
            encode_keystroke("left", None, false, false),
            Some("\x1b[D".to_owned())
        );
        assert_eq!(
            encode_keystroke("c", Some("c"), true, false),
            Some("\x03".to_owned())
        );
        assert_eq!(
            encode_keystroke("d", Some("d"), true, false),
            Some("\x04".to_owned())
        );
        assert_eq!(
            encode_keystroke("l", Some("l"), true, false),
            Some("\x0c".to_owned())
        );
        assert_eq!(
            encode_keystroke("a", Some("é"), false, false),
            Some("é".to_owned())
        );
    }
}
