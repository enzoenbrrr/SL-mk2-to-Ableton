//! Ultra-fast differential 320x240 LCD & Hardware LED renderer for the SL mk2.
//!
//! Layout (320 x 240):
//!   Y =   0.. 37  Header bar (32x32 icon, "ABLETON LIVE", BPM, Time Signature)
//!   Y =  38.. 39  2px Accent divider (selected track color)
//!   Y =  40..123  Selected Track Hero Card (stripe, index/type, M/S/R, Name, Clip/Device)
//!   Y = 124..141  Real-time Stereo VU-Meter (L/R 3-zone Green->Amber->Red + peak-hold)
//!   Y = 142..143  2px Separator
//!   Y = 144..193  Mixer Cards (Volume & Pan side-by-side)
//!   Y = 194..195  2px Separator
//!   Y = 196..239  Bottom Transport Bar (Loop/Stop/Play/Rec, Bar.Beat, Scene Name)
//!
//! Middle band (Y = 40..193) seamlessly swaps to a crisp temporary Large Pop-up
//! Overlay while turning Volume/Pan/Tempo encoders or triggering Undo/Jump actions,
//! then restores cleanly with zero full-screen clear.

use crate::sl_protocol::{
    build_clear_screen, build_draw_rect, build_led_rgb, build_led_white, build_plot_bitmap,
    build_plot_device_icon, build_write_text, DeviceId, Rgb, ALIGN_CENTER, ALIGN_LEFT, ALIGN_RIGHT,
    BMP_DAW_C_LOOP, BMP_DAW_C_PLAY, BMP_DAW_C_REC, BMP_DAW_C_STOP, BMP_GROUP_DAW, LCD_WIDTH,
    LED_DAW, LED_ENC_B, LED_GLOBAL, LED_RGB_ZONE_1, LED_RGB_ZONE_2, LED_RGB_ZONE_3, LED_RGB_ZONE_4,
    LED_ZONE_1, LED_ZONE_2, LED_ZONE_3, LED_ZONE_4, TEXT_BIG, TEXT_SMALL,
};
use crate::state::LiveState;

// Theme palette (24-bit RGB, converted to 7-bit per channel by sl_protocol)
const BG: Rgb = (14, 16, 22);
const HEADER_BG: Rgb = (24, 28, 36);
const CARD_BG: Rgb = (22, 26, 34);
const TRACK_BG: Rgb = (18, 22, 28);
const POPUP_BG: Rgb = (20, 24, 34);
const VU_STRIP_BG: Rgb = (14, 17, 23);
const VU_TRACK_BG: Rgb = (34, 40, 52);
const SEPARATOR: Rgb = (42, 48, 60);
const BAR_BG: Rgb = (40, 46, 58);
const BAR_CENTER_TICK: Rgb = (130, 140, 158);
const TEXT_PRIMARY: Rgb = (255, 255, 255);
const TEXT_SECONDARY: Rgb = (196, 206, 220);
const TEXT_MUTED: Rgb = (128, 138, 156);
const TEXT_DEVICE: Rgb = (142, 198, 245);
pub const BPM_COLOR: Rgb = (255, 190, 82);
pub const TEMPO_LED_DOWNBEAT_COLOR: Rgb = (255, 48, 176); // Rose vif (temps fort)
pub const TEMPO_LED_BEAT_COLOR: Rgb = (255, 255, 255); // Blanc pur (autres temps)
const ACCENT_WAIT: Rgb = (0, 188, 212);

const PILL_OFF_BG: Rgb = (38, 44, 54);
const PILL_OFF_FG: Rgb = (110, 118, 134);
const MUTE_ON_BG: Rgb = (235, 154, 36);
const MUTE_ON_FG: Rgb = (16, 18, 22);
const SOLO_ON_BG: Rgb = (42, 182, 246);
const SOLO_ON_FG: Rgb = (16, 18, 22);
const ARM_ON_BG: Rgb = (232, 58, 58);
const ARM_ON_FG: Rgb = (255, 255, 255);

const PLAY_ON: Rgb = (46, 228, 110);
const STOP_ON: Rgb = (230, 236, 244);
const REC_ON: Rgb = (255, 62, 54);
const LOOP_ON: Rgb = (255, 196, 56);
const TRANSPORT_OFF: Rgb = (82, 90, 106);

// VU-Meter zone colors
const VU_GREEN: Rgb = (46, 228, 110);
const VU_AMBER: Rgb = (255, 196, 56);
const VU_RED: Rgb = (255, 62, 54);
const VU_PEAK: Rgb = (255, 255, 255);

/// Minimum (10%) and maximum (100%) 7-bit RGB LED brightness for the tempo pulse.
pub const TEMPO_LED_MIN_BR: u8 = 13;
pub const TEMPO_LED_MAX_BR: u8 = 127;

// Layout geometry (320 x 240)
const HEADER_H: u16 = 38;
const ICON_X: u16 = 8;
const ICON_Y: u16 = 3;

const DIV1_Y: u16 = 38;
const TRACK_Y: u16 = 40;
const TRACK_H: u16 = 84;
const STRIPE_W: u16 = 8;

const PILL_Y: u16 = 43;
const PILL_H: u16 = 22;
const PILL_W: u16 = 34;
const MUTE_X: u16 = 198;
const SOLO_X: u16 = 238;
const ARM_X: u16 = 278;

// Stereo VU-Meter band (Y = 124..141)
const VU_STRIP_Y: u16 = 124;
const VU_STRIP_H: u16 = 18;
const VU_X: u16 = 12;
const VU_W: u16 = 296;
const VU_L_Y: u16 = 126;
const VU_R_Y: u16 = 134;
const VU_BAR_H: u16 = 5;
const VU_GREEN_END: u16 = 207; // 70% of 296
const VU_AMBER_END: u16 = 260; // 88% of 296

// Mixer cards band (Y = 144..193)
const DIV2_Y: u16 = 142;
const MIXER_BAND_Y: u16 = 144;
const MIXER_BAND_H: u16 = 50;
const CARD_Y: u16 = 147;
const CARD_H: u16 = 44;
const VOL_CARD_X: u16 = 8;
const VOL_CARD_W: u16 = 148;
const PAN_CARD_X: u16 = 164;
const PAN_CARD_W: u16 = 148;

const BAR_Y: u16 = 174;
const BAR_H: u16 = 10;
const BAR_W: u16 = 136;
const VOL_BAR_X: u16 = 14;
const PAN_BAR_X: u16 = 170;
const PAN_CENTER_X: u16 = PAN_BAR_X + (BAR_W / 2);

// Pop-up Overlay band (replaces Y = 40..193 temporarily)
const POPUP_Y: u16 = 40;
const POPUP_H: u16 = 154;
const POPUP_BAR_X: u16 = 24;
const POPUP_BAR_Y: u16 = 130;
const POPUP_BAR_W: u16 = 272;
const POPUP_BAR_H: u16 = 18;
const POPUP_PAN_CENTER_X: u16 = POPUP_BAR_X + (POPUP_BAR_W / 2);

// Transport footer (Y = 196..239)
const DIV3_Y: u16 = 194;
const FOOTER_Y: u16 = 196;
const FOOTER_H: u16 = 44;
const TRANSPORT_Y: u16 = 208;

/// Compute smooth RGB LED brightness (10%..100%) for a beat phase in `[0.0, 1.0)`.
pub fn tempo_pulse_brightness(beat_phase: f64) -> u8 {
    let p = beat_phase.rem_euclid(1.0);
    let decay_window = 0.55;
    let env = if p < decay_window {
        let t = p / decay_window;
        0.5 * (1.0 + (std::f64::consts::PI * t).cos())
    } else {
        0.0
    };
    let min_f = TEMPO_LED_MIN_BR as f64;
    let max_f = TEMPO_LED_MAX_BR as f64;
    (min_f + (max_f - min_f) * env)
        .round()
        .clamp(min_f, max_f) as u8
}

/// Compute `(color, brightness)` for the Tempo RGB LED given Ableton's position
/// in quarter-note beats and time signature (`sig_num / sig_den`).
/// Beat 1 of every bar pulses in pink; all other beats pulse in white.
pub fn tempo_pulse_led(beats_qn: f64, sig_num: u32, sig_den: u32) -> (Rgb, u8) {
    let beat_unit_qn = 4.0 / (sig_den.max(1) as f64);
    let beat_ticks = beats_qn / beat_unit_qn;
    let beats_per_bar = sig_num.max(1) as i64;
    let beat_in_bar = (beat_ticks.floor() as i64).rem_euclid(beats_per_bar);
    let color = if beat_in_bar == 0 {
        TEMPO_LED_DOWNBEAT_COLOR
    } else {
        TEMPO_LED_BEAT_COLOR
    };
    let brightness = tempo_pulse_brightness(beat_ticks);
    (color, brightness)
}

#[derive(Debug, Clone)]
pub struct PacedFrame {
    pub bytes: Vec<u8>,
    pub delay_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PopupKind {
    Volume,
    Pan,
    Tempo,
    Toast {
        title: String,
        value: String,
        subtitle: String,
        accent: Rgb,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScreenMode {
    None,
    WaitingForAbleton,
    Live,
}

#[derive(Debug, Clone, Copy, Default)]
struct VuChannelState {
    fill_px: u16,
    peak_px: u16, // 0 = no peak pip shown
}

pub struct SlMk2Renderer {
    mode: ScreenMode,
    last_state: Option<LiveState>,
    icon_ready: bool,
    last_vol_px: i32,
    last_pan_px: i32,
    pace_ms: u64,

    // Stereo VU-meter pixel cache (enables 1-2 rect delta draws!)
    vu_left: VuChannelState,
    vu_right: VuChannelState,

    // Temporary large pop-up overlay state
    active_popup: Option<PopupKind>,
    last_popup_value: String,
    last_popup_bar_px: i32,
    last_popup_subtitle: String,
}

impl SlMk2Renderer {
    pub fn new(pace_ms: u64) -> Self {
        Self {
            mode: ScreenMode::None,
            last_state: None,
            icon_ready: false,
            last_vol_px: -1,
            last_pan_px: 999,
            pace_ms: pace_ms.max(1),
            vu_left: VuChannelState::default(),
            vu_right: VuChannelState::default(),
            active_popup: None,
            last_popup_value: String::new(),
            last_popup_bar_px: -999,
            last_popup_subtitle: String::new(),
        }
    }

    pub fn reset(&mut self) {
        self.mode = ScreenMode::None;
        self.last_state = None;
        self.last_vol_px = -1;
        self.last_pan_px = 999;
        self.vu_left = VuChannelState::default();
        self.vu_right = VuChannelState::default();
        self.active_popup = None;
        self.last_popup_value.clear();
        self.last_popup_bar_px = -999;
        self.last_popup_subtitle.clear();
    }

    pub fn set_icon_ready(&mut self, ready: bool) {
        self.icon_ready = ready;
    }

    pub fn is_popup_open(&self) -> bool {
        self.active_popup.is_some()
    }

    fn text_frame(&self, bytes: Vec<u8>) -> PacedFrame {
        PacedFrame {
            bytes,
            delay_ms: self.pace_ms,
        }
    }

    fn rect_frame(&self, bytes: Vec<u8>) -> PacedFrame {
        PacedFrame {
            bytes,
            delay_ms: (self.pace_ms / 2).max(1),
        }
    }

    fn vu_frame(&self, bytes: Vec<u8>) -> PacedFrame {
        PacedFrame { bytes, delay_ms: 2 }
    }

    fn led_frame(&self, bytes: Vec<u8>) -> PacedFrame {
        PacedFrame { bytes, delay_ms: 1 }
    }

    fn clear_frame(&self, bytes: Vec<u8>) -> PacedFrame {
        PacedFrame {
            bytes,
            delay_ms: (self.pace_ms * 6).clamp(10, 20),
        }
    }

    pub fn render_device_icon(&mut self, device_id: DeviceId) -> Vec<PacedFrame> {
        self.icon_ready = true;
        vec![self.text_frame(build_plot_device_icon(device_id, ICON_X, ICON_Y))]
    }

    pub fn render_waiting(&mut self, device_id: DeviceId, force_full: bool) -> Vec<PacedFrame> {
        if !force_full && self.mode == ScreenMode::WaitingForAbleton {
            return Vec::new();
        }
        self.mode = ScreenMode::WaitingForAbleton;
        self.last_state = None;
        self.last_vol_px = -1;
        self.last_pan_px = 999;
        self.vu_left = VuChannelState::default();
        self.vu_right = VuChannelState::default();
        self.active_popup = None;

        let mut out = Vec::new();
        out.push(self.clear_frame(build_clear_screen(device_id, BG)));
        out.push(self.rect_frame(build_draw_rect(device_id, 0, 0, LCD_WIDTH, HEADER_H, HEADER_BG)));
        self.push_header_icon(&mut out, device_id);
        out.push(self.text_frame(build_write_text(
            device_id,
            46,
            9,
            260,
            ALIGN_LEFT,
            TEXT_SMALL,
            TEXT_SECONDARY,
            HEADER_BG,
            "ABLETON LIVE",
        )));
        out.push(self.rect_frame(build_draw_rect(device_id, 0, DIV1_Y, LCD_WIDTH, 2, ACCENT_WAIT)));

        out.push(self.text_frame(build_write_text(
            device_id,
            16,
            92,
            288,
            ALIGN_CENTER,
            TEXT_BIG,
            TEXT_PRIMARY,
            BG,
            "Waiting...",
        )));
        out.push(self.text_frame(build_write_text(
            device_id,
            16,
            136,
            288,
            ALIGN_CENTER,
            TEXT_SMALL,
            TEXT_MUTED,
            BG,
            "Open Ableton Live 12",
        )));
        out.push(self.text_frame(build_write_text(
            device_id,
            16,
            162,
            288,
            ALIGN_CENTER,
            TEXT_SMALL,
            TEXT_MUTED,
            BG,
            "Surface: SL_mk2_Link",
        )));

        out.push(self.led_frame(build_led_white(device_id, LED_ZONE_1, false)));
        out.push(self.led_frame(build_led_white(device_id, LED_ZONE_2, false)));
        out.push(self.led_frame(build_led_white(device_id, LED_ZONE_3, false)));
        out.push(self.led_frame(build_led_white(device_id, LED_ZONE_4, false)));
        out.push(self.led_frame(build_led_white(device_id, LED_GLOBAL, false)));
        out.push(self.led_frame(build_led_white(device_id, LED_DAW, false)));
        out.push(self.led_frame(build_led_white(device_id, LED_ENC_B, false)));
        out.push(self.led_frame(build_led_rgb(device_id, LED_RGB_ZONE_1, (0, 0, 0), 0)));
        out.push(self.led_frame(build_led_rgb(device_id, LED_RGB_ZONE_2, (0, 0, 0), 0)));
        out.push(self.led_frame(build_led_rgb(device_id, LED_RGB_ZONE_3, (0, 0, 0), 0)));
        out.push(self.led_frame(build_led_rgb(device_id, LED_RGB_ZONE_4, (0, 0, 0), 0)));
        out
    }

    pub fn render_live(
        &mut self,
        device_id: DeviceId,
        state: &LiveState,
        force_full: bool,
    ) -> Vec<PacedFrame> {
        if force_full || self.mode != ScreenMode::Live || self.last_state.is_none() {
            self.active_popup = None;
            let frames = self.render_live_full(device_id, state);
            self.mode = ScreenMode::Live;
            self.last_state = Some(state.clone());
            return frames;
        }

        let prev = self.last_state.clone().unwrap();
        let frames = if let Some(popup) = self.active_popup.clone() {
            // While popup covers Y=40..193, update header, footer, LEDs, AND the live popup!
            let mut out = Vec::new();
            self.push_header_footer_and_led_diffs(&mut out, device_id, &prev, state);
            out.extend(self.render_popup(device_id, &popup, state));
            out
        } else {
            self.render_live_diff(device_id, &prev, state)
        };
        self.mode = ScreenMode::Live;
        self.last_state = Some(state.clone());
        frames
    }

    // ------------------------------------------------------------------
    // Temporary Large Pop-Up Overlay (Y = 40..193)
    // ------------------------------------------------------------------
    pub fn render_popup(
        &mut self,
        device_id: DeviceId,
        popup: &PopupKind,
        state: &LiveState,
    ) -> Vec<PacedFrame> {
        if self.mode != ScreenMode::Live {
            return Vec::new();
        }
        let is_new = self.active_popup.as_ref() != Some(popup);
        let (title, value, subtitle, accent, bar_mode) = match popup {
            PopupKind::Volume => (
                "VOLUME".to_string(),
                state.volume_str.clone(),
                state.track_name.clone(),
                if state.is_muted {
                    MUTE_ON_BG
                } else {
                    state.track_color
                },
                Some((false, state.volume_norm.clamp(0.0, 1.0))),
            ),
            PopupKind::Pan => (
                "PANORAMIQUE".to_string(),
                state.pan_str.clone(),
                state.track_name.clone(),
                TEXT_SECONDARY,
                Some((true, state.pan_norm.clamp(-1.0, 1.0))),
            ),
            PopupKind::Tempo => {
                let norm = ((state.tempo - 40.0) / 180.0).clamp(0.0, 1.0);
                (
                    "TEMPO".to_string(),
                    format!("{:.1} BPM", state.tempo),
                    format!("Signature {}/{}", state.sig_num, state.sig_den),
                    BPM_COLOR,
                    Some((false, norm)),
                )
            }
            PopupKind::Toast {
                title,
                value,
                subtitle,
                accent,
            } => (
                title.clone(),
                value.clone(),
                subtitle.clone(),
                *accent,
                None,
            ),
        };

        let mut out = Vec::new();
        if is_new {
            self.active_popup = Some(popup.clone());
            self.last_popup_value.clear();
            self.last_popup_bar_px = -999;
            self.last_popup_subtitle.clear();

            // Clean middle card with top accent line
            out.push(self.rect_frame(build_draw_rect(
                device_id, 0, POPUP_Y, LCD_WIDTH, POPUP_H, POPUP_BG,
            )));
            out.push(self.rect_frame(build_draw_rect(
                device_id, 0, POPUP_Y, LCD_WIDTH, 3, accent,
            )));
            out.push(self.text_frame(build_write_text(
                device_id,
                16,
                50,
                288,
                ALIGN_CENTER,
                TEXT_SMALL,
                accent,
                POPUP_BG,
                &title,
            )));
        }

        if is_new || value != self.last_popup_value {
            self.last_popup_value = value.clone();
            out.push(self.text_frame(build_write_text(
                device_id,
                16,
                82,
                288,
                ALIGN_CENTER,
                TEXT_BIG,
                TEXT_PRIMARY,
                POPUP_BG,
                &value,
            )));
        }

        if let Some((is_centered, norm)) = bar_mode {
            let px = if is_centered {
                (norm * ((POPUP_BAR_W / 2) as f32)).round() as i32
            } else {
                (norm * (POPUP_BAR_W as f32)).round() as i32
            };
            if is_new || px != self.last_popup_bar_px {
                self.last_popup_bar_px = px;
                if is_centered {
                    out.push(self.rect_frame(build_draw_rect(
                        device_id,
                        POPUP_BAR_X,
                        POPUP_BAR_Y,
                        POPUP_BAR_W,
                        POPUP_BAR_H,
                        BAR_BG,
                    )));
                    if px < 0 {
                        let span = (-px) as u16;
                        out.push(self.rect_frame(build_draw_rect(
                            device_id,
                            POPUP_PAN_CENTER_X - span,
                            POPUP_BAR_Y,
                            span,
                            POPUP_BAR_H,
                            accent,
                        )));
                    } else if px > 0 {
                        out.push(self.rect_frame(build_draw_rect(
                            device_id,
                            POPUP_PAN_CENTER_X,
                            POPUP_BAR_Y,
                            px as u16,
                            POPUP_BAR_H,
                            accent,
                        )));
                    }
                    out.push(self.rect_frame(build_draw_rect(
                        device_id,
                        POPUP_PAN_CENTER_X - 1,
                        POPUP_BAR_Y,
                        2,
                        POPUP_BAR_H,
                        BAR_CENTER_TICK,
                    )));
                } else {
                    let fill = px.max(0) as u16;
                    if fill > 0 {
                        out.push(self.rect_frame(build_draw_rect(
                            device_id,
                            POPUP_BAR_X,
                            POPUP_BAR_Y,
                            fill,
                            POPUP_BAR_H,
                            accent,
                        )));
                    }
                    let rem = POPUP_BAR_W.saturating_sub(fill);
                    if rem > 0 {
                        out.push(self.rect_frame(build_draw_rect(
                            device_id,
                            POPUP_BAR_X + fill,
                            POPUP_BAR_Y,
                            rem,
                            POPUP_BAR_H,
                            BAR_BG,
                        )));
                    }
                }
            }
        }

        if is_new || subtitle != self.last_popup_subtitle {
            self.last_popup_subtitle = subtitle.clone();
            out.push(self.text_frame(build_write_text(
                device_id,
                16,
                162,
                288,
                ALIGN_CENTER,
                TEXT_SMALL,
                TEXT_MUTED,
                POPUP_BG,
                &subtitle,
            )));
        }

        out
    }

    /// Close the temporary pop-up and smoothly repaint ONLY the middle section
    /// (Y = 40..193), leaving header and transport footer completely untouched.
    pub fn close_popup(&mut self, device_id: DeviceId, state: &LiveState) -> Vec<PacedFrame> {
        if self.active_popup.is_none() || self.mode != ScreenMode::Live {
            return Vec::new();
        }
        self.active_popup = None;
        self.last_vol_px = -1;
        self.last_pan_px = 999;
        self.vu_left = VuChannelState::default();
        self.vu_right = VuChannelState::default();

        let mut out = Vec::with_capacity(20);
        self.push_middle_band(&mut out, device_id, state);
        self.last_state = Some(state.clone());
        out
    }

    // ------------------------------------------------------------------
    // Incremental Real-Time Stereo VU-Meter (Y = 124..141)
    // ------------------------------------------------------------------
    pub fn render_vu_meter(
        &mut self,
        device_id: DeviceId,
        left_norm: f32,
        right_norm: f32,
        left_peak: f32,
        right_peak: f32,
    ) -> Vec<PacedFrame> {
        if self.mode != ScreenMode::Live || self.active_popup.is_some() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let new_l = Self::quantize_vu(left_norm, left_peak);
        let new_r = Self::quantize_vu(right_norm, right_peak);

        let old_l = self.vu_left;
        let old_r = self.vu_right;
        if new_l.fill_px != old_l.fill_px || new_l.peak_px != old_l.peak_px {
            self.push_vu_channel_delta(&mut out, device_id, VU_L_Y, old_l, new_l);
            self.vu_left = new_l;
        }
        if new_r.fill_px != old_r.fill_px || new_r.peak_px != old_r.peak_px {
            self.push_vu_channel_delta(&mut out, device_id, VU_R_Y, old_r, new_r);
            self.vu_right = new_r;
        }
        out
    }

    fn quantize_vu(level: f32, peak: f32) -> VuChannelState {
        // Quantize to 4px steps so subtle audio ripples don't flood the keyboard's USB SysEx FIFO
        let raw_fill = (level.clamp(0.0, 1.0) * (VU_W as f32)).round() as u16;
        let fill_px = (raw_fill / 4) * 4;
        let raw_peak = (peak.clamp(0.0, 1.0) * (VU_W as f32)).round() as u16;
        let peak_px = if raw_peak >= 4 {
            ((raw_peak / 4) * 4).min(VU_W - 2)
        } else {
            0
        };
        VuChannelState { fill_px, peak_px }
    }

    fn vu_color_at(px: u16) -> Rgb {
        if px < VU_GREEN_END {
            VU_GREEN
        } else if px < VU_AMBER_END {
            VU_AMBER
        } else {
            VU_RED
        }
    }

    /// Emit 1..3 minimal colored rectangles covering `[start_px, end_px)`.
    fn push_vu_colored_span(
        &self,
        out: &mut Vec<PacedFrame>,
        device_id: DeviceId,
        y: u16,
        start_px: u16,
        end_px: u16,
    ) {
        if end_px <= start_px {
            return;
        }
        let zones: [(u16, u16, Rgb); 3] = [
            (0, VU_GREEN_END, VU_GREEN),
            (VU_GREEN_END, VU_AMBER_END, VU_AMBER),
            (VU_AMBER_END, VU_W, VU_RED),
        ];
        for (z_start, z_end, color) in zones {
            let s = start_px.max(z_start);
            let e = end_px.min(z_end);
            if e > s {
                out.push(self.vu_frame(build_draw_rect(
                    device_id,
                    VU_X + s,
                    y,
                    e - s,
                    VU_BAR_H,
                    color,
                )));
            }
        }
    }

    fn push_vu_channel_delta(
        &self,
        out: &mut Vec<PacedFrame>,
        device_id: DeviceId,
        y: u16,
        old: VuChannelState,
        new: VuChannelState,
    ) {
        // 1. Erase old peak pip if it moved
        if old.peak_px > 0 && old.peak_px != new.peak_px {
            let pip_end = (old.peak_px + 2).min(VU_W);
            if old.peak_px < new.fill_px {
                self.push_vu_colored_span(out, device_id, y, old.peak_px, pip_end.min(new.fill_px));
                if pip_end > new.fill_px {
                    out.push(self.vu_frame(build_draw_rect(
                        device_id,
                        VU_X + new.fill_px,
                        y,
                        pip_end - new.fill_px,
                        VU_BAR_H,
                        VU_TRACK_BG,
                    )));
                }
            } else {
                out.push(self.vu_frame(build_draw_rect(
                    device_id,
                    VU_X + old.peak_px,
                    y,
                    pip_end - old.peak_px,
                    VU_BAR_H,
                    VU_TRACK_BG,
                )));
            }
        }

        // 2. Grow or shrink filled bar
        if new.fill_px > old.fill_px {
            self.push_vu_colored_span(out, device_id, y, old.fill_px, new.fill_px);
        } else if new.fill_px < old.fill_px {
            out.push(self.vu_frame(build_draw_rect(
                device_id,
                VU_X + new.fill_px,
                y,
                old.fill_px - new.fill_px,
                VU_BAR_H,
                VU_TRACK_BG,
            )));
        }

        // 3. Draw peak-hold pip if visible above or at the tip of the bar
        if new.peak_px > 0 && (new.peak_px != old.peak_px || new.fill_px >= new.peak_px) {
            let pip_color = if new.peak_px >= VU_AMBER_END {
                VU_RED
            } else if new.peak_px < new.fill_px {
                Self::vu_color_at(new.peak_px)
            } else {
                VU_PEAK
            };
            out.push(self.vu_frame(build_draw_rect(
                device_id,
                VU_X + new.peak_px,
                y,
                2,
                VU_BAR_H,
                pip_color,
            )));
        }
    }

    // ------------------------------------------------------------------
    // Full & Incremental Live Rendering
    // ------------------------------------------------------------------
    fn push_header_icon(&self, out: &mut Vec<PacedFrame>, device_id: DeviceId) {
        if self.icon_ready {
            out.push(self.text_frame(build_plot_device_icon(device_id, ICON_X, ICON_Y)));
        } else {
            out.push(self.rect_frame(build_draw_rect(
                device_id,
                ICON_X,
                ICON_Y,
                32,
                32,
                (38, 44, 56),
            )));
            out.push(self.text_frame(build_write_text(
                device_id,
                ICON_X,
                8,
                32,
                ALIGN_CENTER,
                TEXT_SMALL,
                TEXT_PRIMARY,
                (38, 44, 56),
                "LV",
            )));
        }
    }

    fn push_middle_band(
        &mut self,
        out: &mut Vec<PacedFrame>,
        device_id: DeviceId,
        state: &LiveState,
    ) {
        // Track hero card (Y = 40..123)
        out.push(self.rect_frame(build_draw_rect(
            device_id,
            0,
            TRACK_Y,
            STRIPE_W,
            TRACK_H,
            state.track_color,
        )));
        out.push(self.rect_frame(build_draw_rect(
            device_id,
            STRIPE_W,
            TRACK_Y,
            LCD_WIDTH - STRIPE_W,
            TRACK_H,
            TRACK_BG,
        )));
        self.push_track_meta(out, device_id, state);
        self.push_mute_pill(out, device_id, state);
        self.push_solo_pill(out, device_id, state);
        self.push_arm_pill(out, device_id, state);
        self.push_track_name(out, device_id, state);
        self.push_track_subline(out, device_id, state);

        // Stereo VU-Meter empty backdrop (Y = 124..141)
        out.push(self.rect_frame(build_draw_rect(
            device_id,
            0,
            VU_STRIP_Y,
            LCD_WIDTH,
            VU_STRIP_H,
            VU_STRIP_BG,
        )));
        out.push(self.rect_frame(build_draw_rect(
            device_id,
            VU_X,
            VU_L_Y,
            VU_W,
            VU_BAR_H,
            VU_TRACK_BG,
        )));
        out.push(self.rect_frame(build_draw_rect(
            device_id,
            VU_X,
            VU_R_Y,
            VU_W,
            VU_BAR_H,
            VU_TRACK_BG,
        )));
        self.vu_left = VuChannelState::default();
        self.vu_right = VuChannelState::default();

        // Separator & Mixer cards (Y = 142..193)
        out.push(self.rect_frame(build_draw_rect(device_id, 0, DIV2_Y, LCD_WIDTH, 2, SEPARATOR)));
        out.push(self.rect_frame(build_draw_rect(
            device_id,
            0,
            MIXER_BAND_Y,
            LCD_WIDTH,
            MIXER_BAND_H,
            BG,
        )));
        out.push(self.rect_frame(build_draw_rect(
            device_id,
            VOL_CARD_X,
            CARD_Y,
            VOL_CARD_W,
            CARD_H,
            CARD_BG,
        )));
        out.push(self.text_frame(build_write_text(
            device_id,
            14,
            149,
            48,
            ALIGN_LEFT,
            TEXT_SMALL,
            TEXT_MUTED,
            CARD_BG,
            "VOL",
        )));
        self.push_volume(out, device_id, state, true);

        out.push(self.rect_frame(build_draw_rect(
            device_id,
            PAN_CARD_X,
            CARD_Y,
            PAN_CARD_W,
            CARD_H,
            CARD_BG,
        )));
        out.push(self.text_frame(build_write_text(
            device_id,
            170,
            149,
            48,
            ALIGN_LEFT,
            TEXT_SMALL,
            TEXT_MUTED,
            CARD_BG,
            "PAN",
        )));
        self.push_pan(out, device_id, state, true);
    }

    fn render_live_full(&mut self, device_id: DeviceId, state: &LiveState) -> Vec<PacedFrame> {
        let mut out = Vec::with_capacity(40);
        out.push(self.clear_frame(build_clear_screen(device_id, BG)));

        // Header
        out.push(self.rect_frame(build_draw_rect(device_id, 0, 0, LCD_WIDTH, HEADER_H, HEADER_BG)));
        self.push_header_icon(&mut out, device_id);
        out.push(self.text_frame(build_write_text(
            device_id,
            46,
            9,
            122,
            ALIGN_LEFT,
            TEXT_SMALL,
            TEXT_SECONDARY,
            HEADER_BG,
            "ABLETON LIVE",
        )));
        self.push_tempo(&mut out, device_id, state);
        self.push_signature(&mut out, device_id, state);

        // Accent divider
        out.push(self.rect_frame(build_draw_rect(
            device_id,
            0,
            DIV1_Y,
            LCD_WIDTH,
            2,
            state.track_color,
        )));

        // Middle band (Track Hero + VU-Meter + Mixer Cards)
        self.push_middle_band(&mut out, device_id, state);

        // Transport footer
        out.push(self.rect_frame(build_draw_rect(device_id, 0, DIV3_Y, LCD_WIDTH, 2, SEPARATOR)));
        out.push(self.rect_frame(build_draw_rect(
            device_id,
            0,
            FOOTER_Y,
            LCD_WIDTH,
            FOOTER_H,
            HEADER_BG,
        )));
        out.push(self.icon_loop(device_id, state));
        out.push(self.icon_stop(device_id, state));
        out.push(self.icon_play(device_id, state));
        out.push(self.icon_rec(device_id, state));
        self.push_song_pos(&mut out, device_id, state);
        self.push_scene_label(&mut out, device_id, state);

        // Hardware LEDs
        self.push_all_leds(&mut out, device_id, state);
        out
    }

    fn push_header_footer_and_led_diffs(
        &self,
        out: &mut Vec<PacedFrame>,
        device_id: DeviceId,
        prev: &LiveState,
        curr: &LiveState,
    ) {
        let color_changed = curr.track_color != prev.track_color;
        if color_changed {
            out.push(self.rect_frame(build_draw_rect(
                device_id,
                0,
                DIV1_Y,
                LCD_WIDTH,
                2,
                curr.track_color,
            )));
        }
        if color_changed || curr.is_muted != prev.is_muted {
            out.push(self.vol_rgb_led(device_id, curr));
        }
        if (curr.tempo - prev.tempo).abs() >= 0.05 {
            self.push_tempo(out, device_id, curr);
        }
        if curr.sig_num != prev.sig_num || curr.sig_den != prev.sig_den {
            self.push_signature(out, device_id, curr);
        }
        if (curr.pan_norm.abs() < 0.02) != (prev.pan_norm.abs() < 0.02) {
            out.push(self.pan_rgb_led(device_id, curr));
        }
        if curr.is_soloed != prev.is_soloed || (curr.device_count > 0) != (prev.device_count > 0) {
            out.push(self.device_solo_rgb_led(device_id, curr));
        }
        if curr.is_looping != prev.is_looping {
            out.push(self.icon_loop(device_id, curr));
            out.push(self.led_frame(build_led_white(device_id, LED_ZONE_1, curr.is_looping)));
        }
        if curr.is_playing != prev.is_playing {
            out.push(self.icon_stop(device_id, curr));
            out.push(self.icon_play(device_id, curr));
            out.push(self.led_frame(build_led_white(device_id, LED_ZONE_2, !curr.is_playing)));
            out.push(self.led_frame(build_led_white(device_id, LED_ZONE_3, curr.is_playing)));
            self.push_song_pos(out, device_id, curr);
        } else if curr.song_pos_str != prev.song_pos_str {
            self.push_song_pos(out, device_id, curr);
        }
        if curr.is_recording != prev.is_recording {
            out.push(self.icon_rec(device_id, curr));
            out.push(self.led_frame(build_led_white(device_id, LED_ZONE_4, curr.is_recording)));
        }
        if curr.scene_index != prev.scene_index
            || curr.scene_name != prev.scene_name
            || curr.metronome != prev.metronome
        {
            self.push_scene_label(out, device_id, curr);
        }
        if curr.metronome != prev.metronome {
            out.push(self.led_frame(build_led_white(device_id, LED_GLOBAL, curr.metronome)));
        }
    }

    fn render_live_diff(
        &mut self,
        device_id: DeviceId,
        prev: &LiveState,
        curr: &LiveState,
    ) -> Vec<PacedFrame> {
        let mut out = Vec::new();

        // Track name & identity FIRST for instantaneous track switching
        if curr.track_name != prev.track_name {
            self.push_track_name(&mut out, device_id, curr);
        }
        if curr.track_badge != prev.track_badge || curr.track_type != prev.track_type {
            self.push_track_meta(&mut out, device_id, curr);
        }

        let color_changed = curr.track_color != prev.track_color;
        if color_changed {
            out.push(self.rect_frame(build_draw_rect(
                device_id,
                0,
                TRACK_Y,
                STRIPE_W,
                TRACK_H,
                curr.track_color,
            )));
        }

        if curr.device_name != prev.device_name
            || curr.device_index != prev.device_index
            || curr.device_count != prev.device_count
            || curr.clip_status != prev.clip_status
            || curr.clip_name != prev.clip_name
        {
            self.push_track_subline(&mut out, device_id, curr);
        }

        if curr.can_mute_solo != prev.can_mute_solo || curr.is_muted != prev.is_muted {
            self.push_mute_pill(&mut out, device_id, curr);
        }
        if curr.can_mute_solo != prev.can_mute_solo || curr.is_soloed != prev.is_soloed {
            self.push_solo_pill(&mut out, device_id, curr);
        }
        if curr.can_arm != prev.can_arm || curr.is_armed != prev.is_armed {
            self.push_arm_pill(&mut out, device_id, curr);
        }

        if curr.volume_str != prev.volume_str
            || (curr.volume_norm - prev.volume_norm).abs() >= 0.005
            || color_changed
            || curr.is_muted != prev.is_muted
        {
            self.push_volume(
                &mut out,
                device_id,
                curr,
                color_changed || curr.is_muted != prev.is_muted,
            );
        }

        if curr.pan_str != prev.pan_str || (curr.pan_norm - prev.pan_norm).abs() >= 0.01 {
            self.push_pan(&mut out, device_id, curr, false);
        }

        self.push_header_footer_and_led_diffs(&mut out, device_id, prev, curr);
        out
    }

    // ------------------------------------------------------------------
    // Region drawing helpers
    // ------------------------------------------------------------------
    fn push_tempo(&self, out: &mut Vec<PacedFrame>, device_id: DeviceId, state: &LiveState) {
        let txt = format!("{:.1} BPM", state.tempo);
        out.push(self.text_frame(build_write_text(
            device_id,
            168,
            9,
            96,
            ALIGN_RIGHT,
            TEXT_SMALL,
            BPM_COLOR,
            HEADER_BG,
            &txt,
        )));
    }

    fn push_signature(&self, out: &mut Vec<PacedFrame>, device_id: DeviceId, state: &LiveState) {
        let txt = format!("{}/{}", state.sig_num, state.sig_den);
        out.push(self.text_frame(build_write_text(
            device_id,
            268,
            9,
            44,
            ALIGN_RIGHT,
            TEXT_SMALL,
            TEXT_MUTED,
            HEADER_BG,
            &txt,
        )));
    }

    fn push_track_meta(&self, out: &mut Vec<PacedFrame>, device_id: DeviceId, state: &LiveState) {
        let txt = if !state.track_type.is_empty() && !state.track_badge.contains(&state.track_type)
        {
            format!("{}  {}", state.track_badge, state.track_type)
        } else {
            state.track_badge.clone()
        };
        out.push(self.text_frame(build_write_text(
            device_id,
            16,
            44,
            176,
            ALIGN_LEFT,
            TEXT_SMALL,
            TEXT_SECONDARY,
            TRACK_BG,
            &txt,
        )));
    }

    fn push_pill(
        &self,
        out: &mut Vec<PacedFrame>,
        device_id: DeviceId,
        x: u16,
        label: &str,
        fg: Rgb,
        bg: Rgb,
    ) {
        out.push(self.rect_frame(build_draw_rect(device_id, x, PILL_Y, PILL_W, PILL_H, bg)));
        out.push(self.text_frame(build_write_text(
            device_id,
            x,
            PILL_Y + 1,
            PILL_W,
            ALIGN_CENTER,
            TEXT_SMALL,
            fg,
            bg,
            label,
        )));
    }

    fn push_mute_pill(&self, out: &mut Vec<PacedFrame>, device_id: DeviceId, state: &LiveState) {
        if !state.can_mute_solo {
            self.push_pill(out, device_id, MUTE_X, "-", PILL_OFF_FG, PILL_OFF_BG);
        } else if state.is_muted {
            self.push_pill(out, device_id, MUTE_X, "M", MUTE_ON_FG, MUTE_ON_BG);
        } else {
            self.push_pill(out, device_id, MUTE_X, "M", PILL_OFF_FG, PILL_OFF_BG);
        }
    }

    fn push_solo_pill(&self, out: &mut Vec<PacedFrame>, device_id: DeviceId, state: &LiveState) {
        if !state.can_mute_solo {
            self.push_pill(out, device_id, SOLO_X, "-", PILL_OFF_FG, PILL_OFF_BG);
        } else if state.is_soloed {
            self.push_pill(out, device_id, SOLO_X, "S", SOLO_ON_FG, SOLO_ON_BG);
        } else {
            self.push_pill(out, device_id, SOLO_X, "S", PILL_OFF_FG, PILL_OFF_BG);
        }
    }

    fn push_arm_pill(&self, out: &mut Vec<PacedFrame>, device_id: DeviceId, state: &LiveState) {
        if !state.can_arm {
            self.push_pill(out, device_id, ARM_X, "-", PILL_OFF_FG, PILL_OFF_BG);
        } else if state.is_armed {
            self.push_pill(out, device_id, ARM_X, "R", ARM_ON_FG, ARM_ON_BG);
        } else {
            self.push_pill(out, device_id, ARM_X, "R", PILL_OFF_FG, PILL_OFF_BG);
        }
    }

    fn push_track_name(&self, out: &mut Vec<PacedFrame>, device_id: DeviceId, state: &LiveState) {
        let name = if state.track_name.is_empty() {
            "Track"
        } else {
            &state.track_name
        };
        out.push(self.text_frame(build_write_text(
            device_id,
            16,
            68,
            296,
            ALIGN_LEFT,
            TEXT_BIG,
            TEXT_PRIMARY,
            TRACK_BG,
            name,
        )));
    }

    /// Shows active/recording/queued Session Clip when one is active on the track,
    /// otherwise shows the selected Device name cleanly.
    fn push_track_subline(
        &self,
        out: &mut Vec<PacedFrame>,
        device_id: DeviceId,
        state: &LiveState,
    ) {
        let (txt, color) = match state.clip_status.as_str() {
            "recording" => (format!("[REC] {}", state.clip_name), REC_ON),
            "playing" => (format!("> {}", state.clip_name), PLAY_ON),
            "triggered" => (format!(".. {}", state.clip_name), LOOP_ON),
            _ => {
                if !state.device_name.is_empty() {
                    let label = if state.device_count > 1 && state.device_index > 0 {
                        format!(
                            "Dev ({}/{}): {}",
                            state.device_index, state.device_count, state.device_name
                        )
                    } else {
                        format!("Dev: {}", state.device_name)
                    };
                    (label, TEXT_DEVICE)
                } else {
                    ("No Device".to_string(), TEXT_MUTED)
                }
            }
        };
        out.push(self.text_frame(build_write_text(
            device_id,
            16,
            102,
            296,
            ALIGN_LEFT,
            TEXT_SMALL,
            color,
            TRACK_BG,
            &txt,
        )));
    }

    fn push_volume(
        &mut self,
        out: &mut Vec<PacedFrame>,
        device_id: DeviceId,
        state: &LiveState,
        force_bar: bool,
    ) {
        let txt_color = if state.is_muted {
            MUTE_ON_BG
        } else {
            TEXT_PRIMARY
        };
        out.push(self.text_frame(build_write_text(
            device_id,
            64,
            149,
            86,
            ALIGN_RIGHT,
            TEXT_SMALL,
            txt_color,
            CARD_BG,
            &state.volume_str,
        )));

        let fill_px = (state.volume_norm.clamp(0.0, 1.0) * (BAR_W as f32)).round() as i32;
        if force_bar || fill_px != self.last_vol_px {
            self.last_vol_px = fill_px;
            let fill_color = if state.is_muted {
                PILL_OFF_FG
            } else {
                state.track_color
            };
            if fill_px > 0 {
                out.push(self.rect_frame(build_draw_rect(
                    device_id,
                    VOL_BAR_X,
                    BAR_Y,
                    fill_px as u16,
                    BAR_H,
                    fill_color,
                )));
            }
            let rem = (BAR_W as i32) - fill_px;
            if rem > 0 {
                out.push(self.rect_frame(build_draw_rect(
                    device_id,
                    VOL_BAR_X + (fill_px as u16),
                    BAR_Y,
                    rem as u16,
                    BAR_H,
                    BAR_BG,
                )));
            }
        }
    }

    fn push_pan(
        &mut self,
        out: &mut Vec<PacedFrame>,
        device_id: DeviceId,
        state: &LiveState,
        force_bar: bool,
    ) {
        out.push(self.text_frame(build_write_text(
            device_id,
            220,
            149,
            86,
            ALIGN_RIGHT,
            TEXT_SMALL,
            TEXT_PRIMARY,
            CARD_BG,
            &state.pan_str,
        )));

        let half = (BAR_W / 2) as f32;
        let offset_px = (state.pan_norm.clamp(-1.0, 1.0) * half).round() as i32;
        if force_bar || offset_px != self.last_pan_px {
            self.last_pan_px = offset_px;
            out.push(self.rect_frame(build_draw_rect(
                device_id, PAN_BAR_X, BAR_Y, BAR_W, BAR_H, BAR_BG,
            )));
            if offset_px < 0 {
                let span = (-offset_px) as u16;
                out.push(self.rect_frame(build_draw_rect(
                    device_id,
                    PAN_CENTER_X - span,
                    BAR_Y,
                    span,
                    BAR_H,
                    TEXT_SECONDARY,
                )));
            } else if offset_px > 0 {
                out.push(self.rect_frame(build_draw_rect(
                    device_id,
                    PAN_CENTER_X,
                    BAR_Y,
                    offset_px as u16,
                    BAR_H,
                    TEXT_SECONDARY,
                )));
            }
            out.push(self.rect_frame(build_draw_rect(
                device_id,
                PAN_CENTER_X - 1,
                BAR_Y,
                2,
                BAR_H,
                BAR_CENTER_TICK,
            )));
        }
    }

    fn icon_loop(&self, device_id: DeviceId, state: &LiveState) -> PacedFrame {
        let fg = if state.is_looping {
            LOOP_ON
        } else {
            TRANSPORT_OFF
        };
        self.text_frame(build_plot_bitmap(
            device_id,
            12,
            TRANSPORT_Y,
            BMP_GROUP_DAW,
            BMP_DAW_C_LOOP,
            fg,
            HEADER_BG,
        ))
    }

    fn icon_stop(&self, device_id: DeviceId, state: &LiveState) -> PacedFrame {
        let fg = if !state.is_playing {
            STOP_ON
        } else {
            TRANSPORT_OFF
        };
        self.text_frame(build_plot_bitmap(
            device_id,
            40,
            TRANSPORT_Y,
            BMP_GROUP_DAW,
            BMP_DAW_C_STOP,
            fg,
            HEADER_BG,
        ))
    }

    fn icon_play(&self, device_id: DeviceId, state: &LiveState) -> PacedFrame {
        let fg = if state.is_playing {
            PLAY_ON
        } else {
            TRANSPORT_OFF
        };
        self.text_frame(build_plot_bitmap(
            device_id,
            68,
            TRANSPORT_Y,
            BMP_GROUP_DAW,
            BMP_DAW_C_PLAY,
            fg,
            HEADER_BG,
        ))
    }

    fn icon_rec(&self, device_id: DeviceId, state: &LiveState) -> PacedFrame {
        let fg = if state.is_recording {
            REC_ON
        } else {
            TRANSPORT_OFF
        };
        self.text_frame(build_plot_bitmap(
            device_id,
            96,
            TRANSPORT_Y,
            BMP_GROUP_DAW,
            BMP_DAW_C_REC,
            fg,
            HEADER_BG,
        ))
    }

    fn push_song_pos(&self, out: &mut Vec<PacedFrame>, device_id: DeviceId, state: &LiveState) {
        let fg = if state.is_playing {
            PLAY_ON
        } else {
            TEXT_PRIMARY
        };
        out.push(self.text_frame(build_write_text(
            device_id,
            122,
            TRANSPORT_Y,
            74,
            ALIGN_CENTER,
            TEXT_SMALL,
            fg,
            HEADER_BG,
            &state.song_pos_str,
        )));
    }

    /// Displays the actual scene name when set in Ableton (e.g. "Intro", "Refrain"),
    /// falling back to "Scn N", tinted amber when the metronome is active.
    fn push_scene_label(&self, out: &mut Vec<PacedFrame>, device_id: DeviceId, state: &LiveState) {
        let label = if !state.scene_name.is_empty() {
            state.scene_name.clone()
        } else {
            format!("Scn {}", state.scene_index)
        };
        let color = if state.metronome {
            BPM_COLOR
        } else {
            TEXT_SECONDARY
        };
        out.push(self.text_frame(build_write_text(
            device_id,
            198,
            TRANSPORT_Y,
            114,
            ALIGN_RIGHT,
            TEXT_SMALL,
            color,
            HEADER_BG,
            &label,
        )));
    }

    // ------------------------------------------------------------------
    // Meaningful Hardware LEDs
    // ------------------------------------------------------------------
    fn vol_rgb_led(&self, device_id: DeviceId, state: &LiveState) -> PacedFrame {
        let color = if state.is_muted {
            MUTE_ON_BG
        } else {
            state.track_color
        };
        self.led_frame(build_led_rgb(device_id, LED_RGB_ZONE_1, color, 115))
    }

    fn pan_rgb_led(&self, device_id: DeviceId, state: &LiveState) -> PacedFrame {
        let br = if state.pan_norm.abs() < 0.02 { 20 } else { 115 };
        self.led_frame(build_led_rgb(device_id, LED_RGB_ZONE_2, TEXT_PRIMARY, br))
    }

    fn device_solo_rgb_led(&self, device_id: DeviceId, state: &LiveState) -> PacedFrame {
        let (color, br) = if state.is_soloed {
            (SOLO_ON_BG, 127)
        } else if state.device_count > 0 {
            (TEXT_PRIMARY, 20)
        } else {
            ((0, 0, 0), 0)
        };
        self.led_frame(build_led_rgb(device_id, LED_RGB_ZONE_3, color, br))
    }

    fn tempo_rgb_led(&self, device_id: DeviceId, state: &LiveState) -> PacedFrame {
        if state.metronome {
            self.led_frame(build_led_rgb(
                device_id,
                LED_RGB_ZONE_4,
                TEMPO_LED_DOWNBEAT_COLOR,
                TEMPO_LED_MIN_BR,
            ))
        } else {
            self.led_frame(build_led_rgb(device_id, LED_RGB_ZONE_4, (0, 0, 0), 0))
        }
    }

    fn push_all_leds(&self, out: &mut Vec<PacedFrame>, device_id: DeviceId, state: &LiveState) {
        out.push(self.led_frame(build_led_white(device_id, LED_ZONE_1, state.is_looping)));
        out.push(self.led_frame(build_led_white(device_id, LED_ZONE_2, !state.is_playing)));
        out.push(self.led_frame(build_led_white(device_id, LED_ZONE_3, state.is_playing)));
        out.push(self.led_frame(build_led_white(device_id, LED_ZONE_4, state.is_recording)));
        out.push(self.led_frame(build_led_white(device_id, LED_GLOBAL, state.metronome)));
        out.push(self.led_frame(build_led_white(device_id, LED_DAW, true)));
        out.push(self.led_frame(build_led_white(device_id, LED_ENC_B, true)));
        out.push(self.vol_rgb_led(device_id, state));
        out.push(self.pan_rgb_led(device_id, state));
        out.push(self.device_solo_rgb_led(device_id, state));
        out.push(self.tempo_rgb_led(device_id, state));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sl_protocol::{
        DISP_FUNC_CLEAR_SCREEN, DISP_FUNC_DRAW_RECT, DISP_FUNC_WRITE_TEXT, ITEM_DISPLAY,
        ITEM_LED_RGB,
    };

    #[test]
    fn test_diff_track_name_first_and_zero_when_unchanged() {
        let mut r = SlMk2Renderer::new(2);
        let dev = (0x10, 0x20);
        let s1 = LiveState {
            track_name: "Piano".to_string(),
            ..LiveState::default()
        };
        let full = r.render_live(dev, &s1, true);
        assert_eq!(full[0].bytes[7], ITEM_DISPLAY);
        assert_eq!(full[0].bytes[8], DISP_FUNC_CLEAR_SCREEN);

        assert!(r.render_live(dev, &s1, false).is_empty());

        let s2 = LiveState {
            track_name: "Cordes".to_string(),
            track_color: (200, 80, 255),
            ..s1
        };
        let diff = r.render_live(dev, &s2, false);
        assert!(!diff.is_empty());
        assert_eq!(diff[0].bytes[7], ITEM_DISPLAY);
        assert_eq!(diff[0].bytes[8], DISP_FUNC_WRITE_TEXT);
        assert!(diff[0].bytes.windows(6).any(|w| w == b"Cordes"));
    }

    #[test]
    fn test_tempo_pulse_brightness_bounds() {
        assert_eq!(tempo_pulse_brightness(0.0), TEMPO_LED_MAX_BR);
        assert_eq!(tempo_pulse_brightness(1.0), TEMPO_LED_MAX_BR);
        assert_eq!(tempo_pulse_brightness(0.55), TEMPO_LED_MIN_BR);
        assert_eq!(tempo_pulse_brightness(0.95), TEMPO_LED_MIN_BR);
        let mid = tempo_pulse_brightness(0.275);
        assert!(mid > TEMPO_LED_MIN_BR && mid < TEMPO_LED_MAX_BR);
    }

    #[test]
    fn test_tempo_pulse_downbeat_pink_then_white() {
        assert_eq!(
            tempo_pulse_led(0.0, 4, 4),
            (TEMPO_LED_DOWNBEAT_COLOR, TEMPO_LED_MAX_BR)
        );
        assert_eq!(
            tempo_pulse_led(1.0, 4, 4),
            (TEMPO_LED_BEAT_COLOR, TEMPO_LED_MAX_BR)
        );
        assert_eq!(
            tempo_pulse_led(4.0, 4, 4),
            (TEMPO_LED_DOWNBEAT_COLOR, TEMPO_LED_MAX_BR)
        );
        assert_eq!(tempo_pulse_led(0.0, 3, 4).0, TEMPO_LED_DOWNBEAT_COLOR);
        assert_eq!(tempo_pulse_led(2.0, 3, 4).0, TEMPO_LED_BEAT_COLOR);
        assert_eq!(tempo_pulse_led(3.0, 3, 4).0, TEMPO_LED_DOWNBEAT_COLOR);
        assert_eq!(tempo_pulse_led(0.0, 6, 8).0, TEMPO_LED_DOWNBEAT_COLOR);
        assert_eq!(tempo_pulse_led(0.5, 6, 8).0, TEMPO_LED_BEAT_COLOR);
        assert_eq!(tempo_pulse_led(3.0, 6, 8).0, TEMPO_LED_DOWNBEAT_COLOR);
    }

    #[test]
    fn test_encoder_led_semantics_match_state() {
        let mut r = SlMk2Renderer::new(2);
        let dev = (0x10, 0x20);
        let s1 = LiveState {
            track_color: (20, 220, 100),
            pan_norm: 0.0,
            device_count: 0,
            is_muted: false,
            is_soloed: false,
            metronome: false,
            ..LiveState::default()
        };
        let full = r.render_live(dev, &s1, true);
        let led_frames: Vec<&[u8]> = full
            .iter()
            .map(|f| f.bytes.as_slice())
            .filter(|b| b[7] == ITEM_LED_RGB)
            .collect();
        assert_eq!(led_frames.len(), 4);
        assert_eq!(led_frames[0][8], LED_RGB_ZONE_1);
        assert_eq!((led_frames[0][9], led_frames[0][10], led_frames[0][11]), (10, 110, 50));
        assert_eq!(led_frames[1][8], LED_RGB_ZONE_2);
        assert_eq!(led_frames[1][12], 20);
        assert_eq!(led_frames[2][8], LED_RGB_ZONE_3);
        assert_eq!(led_frames[2][12], 0);
        assert_eq!(led_frames[3][8], LED_RGB_ZONE_4);
        assert_eq!(led_frames[3][12], 0);
    }

    #[test]
    fn test_vu_meter_delta_and_popup_lifecycle() {
        let mut r = SlMk2Renderer::new(2);
        let dev = (0x10, 0x20);
        let st = LiveState {
            track_name: "Piano".to_string(),
            volume_str: "-3.0 dB".to_string(),
            volume_norm: 0.75,
            scene_name: "Refrain".to_string(),
            clip_status: "playing".to_string(),
            clip_name: "Chords".to_string(),
            ..LiveState::default()
        };
        let full = r.render_live(dev, &st, true);
        // Scene name & playing clip rendered
        assert!(full.iter().any(|f| f.bytes.windows(7).any(|w| w == b"Refrain")));
        assert!(full.iter().any(|f| f.bytes.windows(8).any(|w| w == b"> Chords")));

        // Silence -> 0 VU frames
        assert!(r.render_vu_meter(dev, 0.0, 0.0, 0.0, 0.0).is_empty());

        // Signal spike -> minimal Draw Rect frames only (no Clear Screen!)
        let vu_frames = r.render_vu_meter(dev, 0.85, 0.60, 0.92, 0.65);
        assert!(!vu_frames.is_empty());
        assert!(vu_frames
            .iter()
            .all(|f| f.bytes[7] == ITEM_DISPLAY && f.bytes[8] == DISP_FUNC_DRAW_RECT));

        // Open Volume popup -> pauses VU meter & draws large overlay
        let pop = r.render_popup(dev, &PopupKind::Volume, &st);
        assert!(r.is_popup_open());
        assert!(pop.iter().any(|f| f.bytes.windows(6).any(|w| w == b"VOLUME")));
        assert!(r.render_vu_meter(dev, 0.9, 0.9, 0.9, 0.9).is_empty());

        // Close popup -> repaints middle band cleanly WITHOUT Clear Screen
        let restored = r.close_popup(dev, &st);
        assert!(!r.is_popup_open());
        assert!(!restored.is_empty());
        assert!(restored
            .iter()
            .all(|f| !(f.bytes[7] == ITEM_DISPLAY && f.bytes[8] == DISP_FUNC_CLEAR_SCREEN)));
    }
}
