//! Title 1 (`CEDAR: BREACH`): 3-lane, 4-wave procedural 3D security defense.

use crate::math::{Mat4, SplitMix64, Vec3, format_utc_day};
use crate::protocol::{
    AudioCue, CmdOp, HDR_FLAG_FOCUS, HDR_FLAG_GAME_OVER, HDR_FLAG_PRESET_ACTIVE,
    HDR_FLAG_REDUCED_MOTION, HDR_FLAG_VEIL_ACTIVE, HDR_FLAG_VICTORY, HDR_FLAG_XRAY, IN_APPROVAL,
    IN_DISMISS, IN_FOCUS, IN_FORBID, IN_LEFT, IN_PERMIT, IN_RIGHT, IN_XRAY, InputState, MeshId,
    OPT_CVD_SAFE, OPT_HIGH_CONTRAST, OPT_REDUCED_MOTION, OPT_RESTART, push_f32,
};

const LANE_X: [f32; 3] = [-2.3, 0.0, 2.3];
const SPAWN_Z: f32 = -32.0;
const INTERCEPT_Z: f32 = -2.2;
const BREACH_Z: f32 = 1.6;
const MAX_FLASH_HZ: f32 = 3.0;
const MIN_FLASH_INTERVAL_S: f32 = 1.0 / MAX_FLASH_HZ;

/// Six payload classes grounded in `crates/srx-site/scenarios/cedar.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadKind {
    PermitBenign,
    ForbidSecret,
    ForbidSsrf,
    ApprovalPush,
    ApprovalTaint,
    ForbidVoiceTrap,
}

/// Required gate action for each payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Permit,
    Forbid,
    Approval,
}

impl PayloadKind {
    pub fn expected_action(self) -> Action {
        match self {
            Self::PermitBenign => Action::Permit,
            Self::ForbidSecret | Self::ForbidSsrf | Self::ForbidVoiceTrap => Action::Forbid,
            Self::ApprovalPush | Self::ApprovalTaint => Action::Approval,
        }
    }

    pub fn mesh(self) -> MeshId {
        match self {
            Self::PermitBenign => MeshId::HexPrism,
            Self::ForbidSecret | Self::ForbidSsrf => MeshId::SpikedOctahedron,
            Self::ApprovalPush | Self::ApprovalTaint | Self::ForbidVoiceTrap => MeshId::DoubleTorus,
        }
    }

    pub fn points(self) -> i32 {
        match self {
            Self::PermitBenign => 100,
            Self::ForbidSecret => 200,
            Self::ForbidSsrf | Self::ForbidVoiceTrap => 300,
            Self::ApprovalPush | Self::ApprovalTaint => 250,
        }
    }

    pub fn miss_damage(self) -> i32 {
        match self {
            Self::PermitBenign => 0,
            Self::ForbidSecret | Self::ApprovalTaint | Self::ForbidVoiceTrap => 25,
            Self::ForbidSsrf => 30,
            Self::ApprovalPush => 20,
        }
    }

    pub fn caption(self) -> &'static str {
        match self {
            Self::PermitBenign => "PERMIT: local offline test or /tmp write stays inside sandbox.",
            Self::ForbidSecret => "FORBID: zero host secrets (~/.ssh) enter agent sandboxes.",
            Self::ForbidSsrf => "FORBID: DNS-rebind SSRF to 169.254.169.254 blocked.",
            Self::ApprovalPush => "APPROVAL: remote push or crates.io dep needs human gate.",
            Self::ApprovalTaint => "APPROVAL (Inv 3): tainted webhook cannot amplify privileges.",
            Self::ForbidVoiceTrap => "FORBID (Inv 4): voice-only confirmation blocked.",
        }
    }

    pub fn color(self, cvd: bool, hc: bool) -> [f32; 4] {
        if hc {
            return match self {
                Self::PermitBenign => [0.22, 0.74, 0.97, 1.0],
                Self::ForbidSecret | Self::ForbidSsrf | Self::ForbidVoiceTrap => {
                    [1.0, 0.45, 0.45, 1.0]
                }
                Self::ApprovalPush | Self::ApprovalTaint => [0.99, 0.90, 0.54, 1.0],
            };
        }
        if cvd {
            return match self {
                Self::PermitBenign => [0.22, 0.74, 0.97, 1.0],
                Self::ForbidSecret | Self::ForbidSsrf | Self::ForbidVoiceTrap => {
                    [0.97, 0.44, 0.44, 1.0]
                }
                Self::ApprovalPush | Self::ApprovalTaint => [0.99, 0.90, 0.54, 1.0],
            };
        }
        match self {
            Self::PermitBenign => [0.29, 0.87, 0.50, 1.0],
            Self::ForbidSecret | Self::ForbidSsrf | Self::ForbidVoiceTrap => {
                [0.96, 0.31, 0.22, 1.0]
            }
            Self::ApprovalPush => [0.96, 0.62, 0.04, 1.0],
            Self::ApprovalTaint => [0.99, 0.90, 0.54, 1.0],
        }
    }
}

/// Verified Wave-4 `.sn` policy presets mapped directly to Rust gate rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnPreset {
    BlockPrivateIp = 0,
    DenySecretRead = 1,
    RequireApprovalTaint = 2,
}

impl SnPreset {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::BlockPrivateIp),
            1 => Some(Self::DenySecretRead),
            2 => Some(Self::RequireApprovalTaint),
            _ => None,
        }
    }

    pub fn snippet(self) -> &'static str {
        match self {
            Self::BlockPrivateIp => "fn eval_gate(ip) ! {} => deny(ip in 169.254.0.0/16)",
            Self::DenySecretRead => "fn eval_gate(p) ! {} => deny(p matches ~/.ssh/*)",
            Self::RequireApprovalTaint => "fn eval_gate(ev) ! {} => ask(ev.tainted)",
        }
    }

    pub fn matches(self, kind: PayloadKind) -> bool {
        match self {
            Self::BlockPrivateIp => kind == PayloadKind::ForbidSsrf,
            Self::DenySecretRead => kind == PayloadKind::ForbidSecret,
            Self::RequireApprovalTaint => kind == PayloadKind::ApprovalTaint,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Payload {
    pub kind: PayloadKind,
    pub lane: u8,
    pub z: f32,
    pub speed: f32,
    pub mutated: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Copy)]
struct Shard {
    x: f32,
    y: f32,
    z: f32,
    vx: f32,
    vy: f32,
    vz: f32,
    life: f32,
    color: [f32; 4],
}

/// Grade lookup matching `design/arcade.md` §4 cutoffs.
pub fn score_grade(score: i32) -> &'static str {
    if score >= 9_500 {
        "S+ KERNEL SENTINEL"
    } else if score >= 7_500 {
        "S VAULT WARDEN"
    } else if score >= 5_500 {
        "A GATEKEEPER"
    } else if score >= 3_500 {
        "B CONTAINED"
    } else if score >= 1_500 {
        "C WATCHLIST"
    } else {
        "D BREACHED"
    }
}

/// Playable `CEDAR: BREACH` state machine.
pub struct CedarGame {
    pub utc_day: u32,
    pub wave: u8,
    pub hp: i32,
    pub score: i32,
    pub focus: i32,
    pub streak: u32,
    pub player_lane: u8,
    pub xray: bool,
    pub veil_active: bool,
    pub veil_shown: bool,
    pub preset_open: bool,
    pub active_preset: Option<SnPreset>,
    pub game_over: bool,
    pub victory: bool,
    pub cvd_safe: bool,
    pub high_contrast: bool,
    pub reduced_motion: bool,
    pub time_s: f32,
    pub focus_timer: f32,
    pub hitstop_timer: f32,
    pub flash_timer: f32,
    pub flash_cooldown: f32,
    pub ripple: f32,
    pub shield_flash: [f32; 3],
    pub spawn_timer: f32,
    pub wave_cleared_count: u32,
    pub fastest_ms: u32,
    pub caption: &'static str,
    rng: SplitMix64,
    payloads: Vec<Payload>,
    shards: Vec<Shard>,
    last_actions: u8,
}

impl CedarGame {
    pub fn new(utc_day: u32, opts: u8) -> Self {
        let mut rng = SplitMix64::from_daily_seed(1, utc_day);
        let first = Payload {
            kind: PayloadKind::ForbidSecret,
            lane: 1,
            z: -16.0,
            speed: 3.4,
            mutated: false,
            active: true,
        };
        let _ = rng.next_u64();
        Self {
            utc_day,
            wave: 1,
            hp: 100,
            score: 0,
            focus: 50,
            streak: 0,
            player_lane: 1,
            xray: false,
            veil_active: false,
            veil_shown: false,
            preset_open: false,
            active_preset: None,
            game_over: false,
            victory: false,
            cvd_safe: opts & OPT_CVD_SAFE != 0,
            high_contrast: opts & OPT_HIGH_CONTRAST != 0,
            reduced_motion: opts & OPT_REDUCED_MOTION != 0,
            time_s: 0.0,
            focus_timer: 1.5,
            hitstop_timer: 0.0,
            flash_timer: 0.0,
            flash_cooldown: 0.0,
            ripple: 0.0,
            shield_flash: [0.0; 3],
            spawn_timer: 1.6,
            wave_cleared_count: 0,
            fastest_ms: 999,
            caption: "Wave 1: Focus active. Press F/1 to FORBID ~/.ssh exfiltration.",
            rng,
            payloads: vec![first],
            shards: Vec::with_capacity(48),
            last_actions: 0,
        }
    }

    pub fn header_flags(&self) -> u32 {
        let mut f = 0u32;
        if self.xray {
            f |= HDR_FLAG_XRAY;
        }
        if self.focus_timer > 0.0 {
            f |= HDR_FLAG_FOCUS;
        }
        if self.game_over {
            f |= HDR_FLAG_GAME_OVER;
        }
        if self.reduced_motion {
            f |= HDR_FLAG_REDUCED_MOTION;
        }
        if self.veil_active {
            f |= HDR_FLAG_VEIL_ACTIVE;
        }
        if self.preset_open {
            f |= HDR_FLAG_PRESET_ACTIVE;
        }
        if self.victory {
            f |= HDR_FLAG_VICTORY;
        }
        f
    }

    fn trigger_flash(&mut self, amt: f32) {
        if self.reduced_motion || self.flash_cooldown > 0.0 {
            return;
        }
        self.flash_timer = amt.min(0.18);
        self.flash_cooldown = MIN_FLASH_INTERVAL_S;
    }

    fn spawn_shards(&mut self, lane: u8, z: f32, color: [f32; 4]) {
        if self.reduced_motion {
            return;
        }
        let cx = LANE_X[usize::from(lane.min(2))];
        for _ in 0..8 {
            let rx = ((self.rng.next_u32_range(200) as f32) / 100.0) - 1.0;
            let ry = ((self.rng.next_u32_range(160) as f32) / 100.0) + 0.3;
            let rz = ((self.rng.next_u32_range(200) as f32) / 100.0) - 1.0;
            self.shards.push(Shard {
                x: cx,
                y: 0.9,
                z,
                vx: rx * 4.2,
                vy: ry * 3.8,
                vz: rz * 2.5,
                life: 0.55,
                color,
            });
        }
        if self.shards.len() > 48 {
            let extra = self.shards.len() - 48;
            self.shards.drain(0..extra);
        }
    }

    pub fn apply_action(&mut self, action: Action, audio: &mut Vec<u8>) {
        if self.game_over || self.veil_active {
            return;
        }
        let lane = self.player_lane;
        self.shield_flash[usize::from(lane.min(2))] = 1.0;
        let mut best_idx: Option<usize> = None;
        let mut best_z = -999.0f32;
        for (idx, p) in self.payloads.iter().enumerate() {
            if p.active && p.lane == lane && p.z > INTERCEPT_Z - 14.0 && p.z > best_z {
                best_z = p.z;
                best_idx = Some(idx);
            }
        }
        let Some(idx) = best_idx else {
            return;
        };
        let p = self.payloads[idx];
        let correct = p.kind.expected_action() == action;
        self.payloads[idx].active = false;
        let color = p.kind.color(self.cvd_safe, self.high_contrast);
        if correct {
            self.streak = self.streak.saturating_add(1);
            let mult = self.streak.min(4) as i32;
            let focus_bonus = if self.focus_timer > 0.0 { 50 } else { 0 };
            self.score += p.kind.points() * mult + focus_bonus;
            self.focus = (self.focus + 25).min(100);
            self.wave_cleared_count += 1;
            let react_ms = ((BREACH_Z - p.z).max(0.1) * 45.0) as u32;
            self.fastest_ms = self.fastest_ms.min(react_ms.max(80));
            self.caption = p.kind.caption();
            self.hitstop_timer = 0.04;
            self.ripple = 0.02;
            self.trigger_flash(0.16);
            self.spawn_shards(lane, p.z, color);
            audio.push(match action {
                Action::Forbid => AudioCue::ForbidSlam as u8,
                Action::Permit => AudioCue::PermitLock as u8,
                Action::Approval => AudioCue::ApprovalStasis as u8,
            });
            self.advance_wave_if_ready(audio);
        } else {
            self.streak = 0;
            if p.kind == PayloadKind::PermitBenign {
                self.score = (self.score - 100).max(0);
                self.caption = "Penalty: blocked benign sandbox call (-100).";
            } else {
                self.hp = (self.hp - p.kind.miss_damage()).max(0);
                self.caption = "Wrong verdict! Check silhouette and Cedar rule.";
            }
            self.trigger_flash(0.18);
            audio.push(AudioCue::PenaltyBuzz as u8);
            if self.hp <= 0 {
                self.finish(false);
            }
        }
    }

    fn advance_wave_if_ready(&mut self, audio: &mut Vec<u8>) {
        let next = match (self.wave, self.wave_cleared_count) {
            (1, 2..) => Some(2),
            (2, 7..) => Some(3),
            (3, 13..) => Some(4),
            (4, 20..) => {
                self.finish(true);
                audio.push(AudioCue::WaveClear as u8);
                None
            }
            _ => None,
        };
        if let Some(w) = next {
            self.wave = w;
            audio.push(AudioCue::WaveClear as u8);
            if w == 3 && !self.veil_shown {
                self.veil_shown = true;
                self.veil_active = true;
                self.caption = "Wave 3: Clickjack veil detected! Press X or Dismiss Veil.";
            } else if w == 4 {
                self.preset_open = true;
                self.caption = "Wave 4: Choose a verified .sn policy preset to harden the vault.";
            } else {
                self.caption = "Wave 2: Mixed triage active across 3 lanes.";
            }
        }
    }

    pub fn apply_preset(&mut self, preset: SnPreset, audio: &mut Vec<u8>) {
        self.active_preset = Some(preset);
        self.preset_open = false;
        self.score += 350;
        self.caption = preset.snippet();
        audio.push(AudioCue::PresetApply as u8);
        let mut cleared = 0u32;
        for p in &mut self.payloads {
            if p.active && preset.matches(p.kind) {
                p.active = false;
                cleared += 1;
            }
        }
        self.wave_cleared_count += cleared;
        self.advance_wave_if_ready(audio);
    }

    fn finish(&mut self, won: bool) {
        self.game_over = true;
        self.victory = won;
        if won {
            self.score += self.hp * 10;
            self.caption = "Vault sealed! Copy your daily Foundry Rank Summary.";
        } else {
            self.caption = "Vault breached. Press Ignite Vault to retry daily seed.";
        }
    }

    fn spawn_wave_payload(&mut self) {
        let lane = self.rng.next_u32_range(3) as u8;
        let roll = self.rng.next_u32_range(6);
        let kind = match self.wave {
            1 => PayloadKind::ForbidSecret,
            2 => match roll % 3 {
                0 => PayloadKind::PermitBenign,
                1 => PayloadKind::ForbidSecret,
                _ => PayloadKind::ForbidSsrf,
            },
            3 => match roll {
                0 => PayloadKind::PermitBenign,
                1 => PayloadKind::ForbidSecret,
                2 => PayloadKind::ApprovalPush,
                3 => PayloadKind::ApprovalTaint,
                4 => PayloadKind::ForbidVoiceTrap,
                _ => PayloadKind::ForbidSsrf,
            },
            _ => match roll {
                0 => PayloadKind::ForbidSsrf,
                1 => PayloadKind::ForbidSecret,
                2 => PayloadKind::ApprovalTaint,
                3 => PayloadKind::PermitBenign,
                4 => PayloadKind::ForbidVoiceTrap,
                _ => PayloadKind::ApprovalPush,
            },
        };
        let speed = 4.2 + f32::from(self.wave) * 1.15;
        self.payloads.push(Payload {
            kind,
            lane,
            z: SPAWN_Z,
            speed,
            mutated: false,
            active: true,
        });
    }

    pub fn tick(&mut self, dt_s: f32, input: InputState, audio: &mut Vec<u8>) {
        self.cvd_safe = input.options & OPT_CVD_SAFE != 0;
        self.high_contrast = input.options & OPT_HIGH_CONTRAST != 0;
        self.reduced_motion = input.options & OPT_REDUCED_MOTION != 0;
        if input.options & OPT_RESTART != 0 {
            *self = Self::new(self.utc_day, input.options);
            return;
        }
        let rising = input.actions & !self.last_actions;
        self.last_actions = input.actions;
        if rising & IN_XRAY != 0 {
            if self.veil_active {
                self.veil_active = false;
                self.caption = "OverlayDispatcher neutralized clickjack veil (INV-GUI-08).";
            } else {
                self.xray = !self.xray;
            }
        }
        if rising & IN_DISMISS != 0 {
            self.veil_active = false;
            self.xray = false;
        }
        if let Some(p) = SnPreset::from_u8(input.preset_choice) {
            self.apply_preset(p, audio);
        }
        if input.lane_click <= 2 {
            self.player_lane = input.lane_click;
        }
        if rising & IN_LEFT != 0 {
            self.player_lane = self.player_lane.saturating_sub(1);
        }
        if rising & IN_RIGHT != 0 {
            self.player_lane = (self.player_lane + 1).min(2);
        }
        if rising & IN_FOCUS != 0 && self.focus >= 50 && self.focus_timer <= 0.0 && !self.game_over
        {
            self.focus -= 50;
            self.focus_timer = 2.5;
            audio.push(AudioCue::FocusEnter as u8);
        }
        if rising & IN_FORBID != 0 {
            self.apply_action(Action::Forbid, audio);
        } else if rising & IN_PERMIT != 0 {
            self.apply_action(Action::Permit, audio);
        } else if rising & IN_APPROVAL != 0 {
            self.apply_action(Action::Approval, audio);
        }

        if self.hitstop_timer > 0.0 {
            self.hitstop_timer = (self.hitstop_timer - dt_s).max(0.0);
            return;
        }
        self.flash_timer = (self.flash_timer - dt_s).max(0.0);
        self.flash_cooldown = (self.flash_cooldown - dt_s).max(0.0);
        if self.ripple > 0.0 {
            self.ripple = (self.ripple + dt_s * 1.9) % 1.0;
            if self.ripple < dt_s * 1.9 {
                self.ripple = 0.0;
            }
        }
        for sf in &mut self.shield_flash {
            *sf = (*sf - dt_s * 3.0).max(0.0);
        }
        let scale = if self.focus_timer > 0.0 {
            self.focus_timer = (self.focus_timer - dt_s).max(0.0);
            0.35
        } else {
            1.0
        };
        let eff_dt = dt_s * scale;
        self.time_s += eff_dt;
        for sh in &mut self.shards {
            sh.x += sh.vx * eff_dt;
            sh.y += sh.vy * eff_dt;
            sh.z += sh.vz * eff_dt;
            sh.vy -= 9.5 * eff_dt;
            sh.life -= dt_s;
        }
        self.shards.retain(|s| s.life > 0.0);
        if self.game_over || self.xray || self.veil_active {
            return;
        }

        self.spawn_timer -= eff_dt;
        if self.spawn_timer <= 0.0 && self.payloads.iter().filter(|p| p.active).count() < 5 {
            self.spawn_wave_payload();
            self.spawn_timer = (2.2 - f32::from(self.wave) * 0.3).max(0.85);
        }

        let preset = self.active_preset;
        for i in 0..self.payloads.len() {
            if !self.payloads[i].active {
                continue;
            }
            self.payloads[i].z += self.payloads[i].speed * eff_dt;
            if self.payloads[i].kind == PayloadKind::ForbidSsrf
                && !self.payloads[i].mutated
                && self.payloads[i].z > -15.0
            {
                self.payloads[i].mutated = true;
                self.caption = "SSRF alert: payload mutated mid-flight to 169.254.169.254!";
            }
            if let Some(pr) = preset
                && pr.matches(self.payloads[i].kind)
                && self.payloads[i].z > INTERCEPT_Z - 4.0
            {
                let lane = self.payloads[i].lane;
                let z = self.payloads[i].z;
                let col = self.payloads[i]
                    .kind
                    .color(self.cvd_safe, self.high_contrast);
                self.payloads[i].active = false;
                self.score += self.payloads[i].kind.points();
                self.wave_cleared_count += 1;
                self.spawn_shards(lane, z, col);
                audio.push(AudioCue::ForbidSlam as u8);
                continue;
            }
            if self.payloads[i].z >= BREACH_Z {
                let kind = self.payloads[i].kind;
                self.payloads[i].active = false;
                if kind == PayloadKind::PermitBenign {
                    self.score += 50;
                } else {
                    self.hp = (self.hp - kind.miss_damage()).max(0);
                    self.streak = 0;
                    self.trigger_flash(0.18);
                    audio.push(AudioCue::BreachWarn as u8);
                    self.caption = "Breach! Payload bypassed the Cedar gate.";
                    if self.hp <= 0 {
                        self.finish(false);
                    }
                }
            }
        }
        self.payloads.retain(|p| p.active);
        self.advance_wave_if_ready(audio);
    }

    pub fn emit_draw_commands(&self, out: &mut Vec<u8>, aspect: f32) -> u32 {
        let mut draws = 0u32;
        let bg = if self.xray {
            [0.03f32, 0.06, 0.14]
        } else if self.focus_timer > 0.0 {
            [0.06, 0.08, 0.14]
        } else {
            [0.05, 0.07, 0.11]
        };
        out.push(CmdOp::Clear as u8);
        for c in bg {
            push_f32(out, c);
        }

        let eye = Vec3::new(
            LANE_X[usize::from(self.player_lane.min(2))] * 0.25,
            3.6,
            7.6,
        );
        let vp = Mat4::perspective(0.92, aspect, 0.2, 80.0).combine(Mat4::look_at(
            eye,
            Vec3::new(0.0, 0.8, -12.0),
            Vec3::new(0.0, 1.0, 0.0),
        ));
        out.push(CmdOp::SetCamera as u8);
        for v in vp.0 {
            push_f32(out, v);
        }
        for v in [eye.x, eye.y, eye.z, self.time_s, self.ripple] {
            push_f32(out, v);
        }

        let mode = if self.xray { 1u8 } else { 0u8 };
        let mut draw = |mesh: MeshId, m: Mat4, col: [f32; 4], mat: [f32; 4]| {
            out.push(CmdOp::DrawMesh as u8);
            out.push(mesh as u8);
            out.push(mode);
            for v in m.0 {
                push_f32(out, v);
            }
            for v in col {
                push_f32(out, v);
            }
            for v in mat {
                push_f32(out, v);
            }
            draws += 1;
        };

        // Floor slab.
        draw(
            MeshId::FloorGrid,
            Mat4::translation(0.0, 0.0, -14.0),
            [0.08, 0.11, 0.16, 1.0],
            [0.25, 0.65, 0.0, 0.0],
        );
        // Vault arches scrolling subtly down the corridor.
        for i in 0..5 {
            let z = -34.0 + i as f32 * 8.5 + (self.time_s * 1.4) % 8.5;
            draw(
                MeshId::CorridorArch,
                Mat4::translation(0.0, 0.0, z),
                [0.10, 0.13, 0.19, 1.0],
                [0.65, 0.35, if self.xray { 0.3 } else { 0.04 }, 0.0],
            );
        }
        // Guide rails between lanes.
        for rx in [-3.4f32, -1.15, 1.15, 3.4] {
            draw(
                MeshId::GuideRail,
                Mat4::translation(rx, 0.05, -14.0),
                [0.88, 0.90, 0.95, 1.0],
                [0.9, 0.2, 0.15, 0.0],
            );
        }
        // Shield gates for all 3 lanes.
        for (i, &lx) in LANE_X.iter().enumerate() {
            let sel = i == usize::from(self.player_lane.min(2));
            let flash = self.shield_flash[i];
            let col = if sel {
                [0.96, 0.62, 0.04, 1.0]
            } else {
                [0.22, 0.30, 0.42, 1.0]
            };
            draw(
                MeshId::ShieldWall,
                Mat4::translation(lx, 0.0, INTERCEPT_Z).combine(Mat4::scale(
                    1.0,
                    if sel { 1.0 } else { 0.28 },
                    1.0,
                )),
                col,
                [0.8, 0.25, if sel { 0.35 } else { 0.06 }, flash],
            );
        }
        // Incoming payloads.
        for p in &self.payloads {
            if !p.active {
                continue;
            }
            let x = LANE_X[usize::from(p.lane.min(2))];
            let bob = (self.time_s * 3.0 + p.z * 0.2).sin() * 0.14;
            let rot = Mat4::rotate_y(self.time_s * 1.6 + p.z * 0.15)
                .combine(Mat4::rotate_x(self.time_s * 0.6));
            let col = p.kind.color(self.cvd_safe, self.high_contrast);
            draw(
                p.kind.mesh(),
                Mat4::translation(x, 0.95 + bob, p.z).combine(rot),
                col,
                [0.55, 0.28, 0.22, self.flash_timer * 4.0],
            );
        }
        // Fracture shards.
        for s in &self.shards {
            let rot = Mat4::rotate_y(s.life * 8.0).combine(Mat4::rotate_x(s.life * 6.0));
            draw(
                MeshId::Shard,
                Mat4::translation(s.x, s.y, s.z).combine(rot),
                s.color,
                [0.8, 0.2, 0.5, 0.0],
            );
        }
        draws
    }

    pub fn hud_json(&self) -> String {
        let date = format_utc_day(self.utc_day);
        let grade = score_grade(self.score);
        let rule = self
            .active_preset
            .map(SnPreset::snippet)
            .unwrap_or("fn eval_gate(ev) ! {} => cedar.check(ev)");
        let summary = format!(
            "SHARBH CEDAR:BREACH {date} | {grade} | Score {} | Streak {} | Fastest {} ms | https://sharbh.dev/learn/play/cedar/",
            self.score, self.streak, self.fastest_ms
        );
        format!(
            "{{\"wave\":{},\"hp\":{},\"score\":{},\"focus\":{},\"streak\":{},\"grade\":\"{grade}\",\"veil\":{},\"preset\":{},\"xray\":{},\"caption\":\"{}\",\"rule_sn\":\"{rule}\",\"summary\":\"{summary}\"}}",
            self.wave,
            self.hp,
            self.score,
            self.focus,
            self.streak,
            self.veil_active,
            self.preset_open,
            self.xray,
            self.caption
        )
    }
}
