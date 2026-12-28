//! Studiologic SL Link - Extended Controller API (SysEx protocol encoder/decoder).
//!
//! Strictly implements the official Fatar / Studiologic SL mk2 specification
//! (<https://github.com/fatarsrl/sl-link>) for SL88 GT, SL88, and SL73 mk2.

use std::time::{SystemTime, UNIX_EPOCH};

pub const SYSEX_START: u8 = 0xF0;
pub const SYSEX_END: u8 = 0xF7;
pub const FATAR_MFR_ID: [u8; 3] = [0x00, 0x20, 0x1A];
pub const SLMK2_PRODUCT_ID: u8 = 0x16;

pub const LCD_WIDTH: u16 = 320;
#[allow(dead_code)]
pub const LCD_HEIGHT: u16 = 240;
pub const ICON_WIDTH: usize = 32;
pub const ICON_HEIGHT: usize = 32;
pub const ICON_PACKET_COUNT: u8 = 16;
pub const ICON_PIXELS_PER_PACKET: usize = 64;

// ItemType bytes
pub const ITEM_SYSTEM: u8 = 0x00;
pub const ITEM_BUTTON: u8 = 0x01;
pub const ITEM_LED_WHITE: u8 = 0x02;
pub const ITEM_ENCODER: u8 = 0x03;
pub const ITEM_DISPLAY: u8 = 0x04;
pub const ITEM_LED_RGB: u8 = 0x05;
pub const ITEM_HARDWARE_SETTINGS: u8 = 0x06;
pub const ITEM_MASTER_VOLUME: u8 = 0x07;
pub const ITEM_IDENTIFICATION: u8 = 0x7F;

// Identification Functions (0x7F)
pub const ID_FUNC_REQUEST: u8 = 0x00;
pub const ID_FUNC_APPROVED: u8 = 0x01;
pub const ID_FUNC_REJECTED: u8 = 0x02;
pub const ID_FUNC_QUERY: u8 = 0x03;

pub const ID_REJECT_TAKEN_OR_RESERVED: u8 = 0x00;
pub const ID_REJECT_LIST_FULL: u8 = 0x01;

// System Functions (0x00)
pub const SYS_FUNC_DEVICE_NOTIFICATION: u8 = 0x00;
pub const SYS_FUNC_LOGIN_CONFIRMATION: u8 = 0x01;
pub const SYS_FUNC_LOGOUT_REQUEST: u8 = 0x02;
pub const SYS_FUNC_LOGOUT_CONFIRMATION: u8 = 0x03;
pub const SYS_FUNC_STANDBY: u8 = 0x04;
pub const SYS_FUNC_RESTART: u8 = 0x05;
pub const SYS_FUNC_LOGIN_RECALL: u8 = 0x06;
pub const SYS_FUNC_SEND_ICON: u8 = 0x07;
pub const SYS_FUNC_ICON_ACK: u8 = 0x08;
pub const SYS_FUNC_ICON_NACK: u8 = 0x09;

// Display Functions (0x04)
pub const DISP_FUNC_WRITE_TEXT: u8 = 0x00;
pub const DISP_FUNC_CLEAR_SCREEN: u8 = 0x01;
pub const DISP_FUNC_DRAW_RECT: u8 = 0x02;
pub const DISP_FUNC_PLOT_BITMAP: u8 = 0x03;

// Text Alignment & Size
pub const ALIGN_LEFT: u8 = 0x00;
pub const ALIGN_CENTER: u8 = 0x01;
pub const ALIGN_RIGHT: u8 = 0x02;

pub const TEXT_SMALL: u8 = 0x00;
#[allow(dead_code)]
pub const TEXT_MEDIUM: u8 = 0x01;
pub const TEXT_BIG: u8 = 0x02;

// Bitmap Groups (Appendix A)
pub const BMP_GROUP_DAW: u8 = 0x06;
pub const BMP_GROUP_DEVICE_ICON: u8 = 0x7F;

// DAW Icons (Group 0x06)
pub const BMP_DAW_C_PLAY: u8 = 0x00;
pub const BMP_DAW_C_STOP: u8 = 0x02;
pub const BMP_DAW_C_REC: u8 = 0x03;
pub const BMP_DAW_C_LOOP: u8 = 0x04;

// White LED IDs (ItemType = 0x02)
pub const LED_ZONE_1: u8 = 0x00;
pub const LED_ZONE_2: u8 = 0x01;
pub const LED_ZONE_3: u8 = 0x02;
pub const LED_ZONE_4: u8 = 0x03;
pub const LED_GLOBAL: u8 = 0x08;
pub const LED_DAW: u8 = 0x09;
pub const LED_ENC_B: u8 = 0x0B;

// RGB LED IDs (ItemType = 0x05)
pub const LED_RGB_ZONE_1: u8 = 0x00;
pub const LED_RGB_ZONE_2: u8 = 0x01;
pub const LED_RGB_ZONE_3: u8 = 0x02;
pub const LED_RGB_ZONE_4: u8 = 0x03;

// Encoder IDs (ItemType = 0x03)
pub const ENC_ZONE_1: u8 = 0x00;
pub const ENC_ZONE_2: u8 = 0x01;
pub const ENC_ZONE_3: u8 = 0x02;
pub const ENC_ZONE_4: u8 = 0x03;
pub const ENC_JOYSTICK: u8 = 0x04;
pub const ENC_B: u8 = 0x06;
pub const ENCODER_TICK_CENTER: i32 = 0x40;

// Button IDs (ItemType = 0x01)
pub const BTN_ENC_1: u8 = 0x00;
pub const BTN_ENC_2: u8 = 0x01;
pub const BTN_ENC_3: u8 = 0x02;
pub const BTN_ENC_4: u8 = 0x03;
pub const BTN_ZONE_1: u8 = 0x04;
pub const BTN_ZONE_2: u8 = 0x05;
pub const BTN_ZONE_3: u8 = 0x06;
pub const BTN_ZONE_4: u8 = 0x07;
pub const BTN_GLOBAL: u8 = 0x09;
#[allow(dead_code)]
pub const BTN_DAW: u8 = 0x0A;
pub const BTN_ENC_B: u8 = 0x0C;
pub const BTN_APPLY: u8 = 0x0E;
pub const BTN_CANCEL: u8 = 0x0F;
pub const BTN_HOME: u8 = 0x10;
pub const BTN_JOY_UP: u8 = 0x11;
pub const BTN_JOY_LEFT: u8 = 0x12;
pub const BTN_JOY_DOWN: u8 = 0x13;
pub const BTN_JOY_RIGHT: u8 = 0x14;
pub const BTN_JOY_MAIN: u8 = 0x15;

pub const BTN_EVENT_SHORT: u8 = 0x01;
pub const BTN_EVENT_LONG: u8 = 0x02;

pub type Rgb = (u8, u8, u8);
pub type DeviceId = (u8, u8);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlEvent {
    IdentificationApproved,
    IdentificationRejected {
        reason: u8,
    },
    IdentificationQueryResponse {
        is_identified: bool,
    },
    SystemLogin {
        is_recall: bool,
        fw_major: u8,
        fw_minor: u8,
        fw_rev: u8,
        model_id: u8,
    },
    SystemLogoutRequest,
    SystemLogoutConfirmation,
    SystemStandby,
    SystemRestart,
    SystemIconAck {
        packet_num: u8,
    },
    SystemIconNack {
        expected_packet_num: u8,
    },
    Button {
        button_id: u8,
        event_type: u8,
    },
    Encoder {
        encoder_id: u8,
        delta: i32,
    },
    HardwareSettings {
        status_byte: u8,
    },
    MasterVolume {
        rw: u8,
        volume: u8,
        mute: u8,
    },
}

pub fn model_name(model_id: u8) -> &'static str {
    match model_id {
        0x00 => "SL88 GT",
        0x01 => "SL88",
        0x02 => "SL73",
        _ => "SL MK2",
    }
}

/// Generate a non-reserved 14-bit DeviceID (avoids 00 00, 01 00, and 7E xx).
pub fn generate_device_id(salt: u64) -> DeviceId {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x1234_5678);
    let mut x = nanos ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (std::process::id() as u64);
    // SplitMix64 avalanche
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;

    let id1 = 0x02 + ((x as u8) % (0x7D - 0x02 + 1)); // 0x02..=0x7D
    let id2 = 0x01 + (((x >> 8) as u8) % 0x7F); // 0x01..=0x7F
    (id1, id2)
}

#[inline]
pub fn encode_14bit(val: u16) -> (u8, u8) {
    let clamped = val.min(0x3FFF);
    (((clamped >> 7) & 0x7F) as u8, (clamped & 0x7F) as u8)
}

#[inline]
pub fn rgb8_to_7(color: Rgb) -> (u8, u8, u8) {
    (color.0 >> 1, color.1 >> 1, color.2 >> 1)
}

#[inline]
pub const fn rgb8_to_565(r: u8, g: u8, b: u8) -> u16 {
    (((r as u16) & 0xF8) << 8) | (((g as u16) & 0xFC) << 3) | ((b as u16) >> 3)
}

/// Sanitize arbitrary UTF-8 (including French accents & ligatures) into
/// printable 7-bit ASCII (0x20..=0x7E) supported by the SL mk2 font.
pub fn sanitize_ascii(input: &str, max_len: Option<usize>) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    for ch in input.chars() {
        let mapped: &str = match ch {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => "a",
            'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => "A",
            'ç' => "c",
            'Ç' => "C",
            'è' | 'é' | 'ê' | 'ë' => "e",
            'È' | 'É' | 'Ê' | 'Ë' => "E",
            'ì' | 'í' | 'î' | 'ï' => "i",
            'Ì' | 'Í' | 'Î' | 'Ï' => "I",
            'ñ' => "n",
            'Ñ' => "N",
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => "o",
            'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' => "O",
            'ù' | 'ú' | 'û' | 'ü' => "u",
            'Ù' | 'Ú' | 'Û' | 'Ü' => "U",
            'ý' | 'ÿ' => "y",
            'Ý' | 'Ÿ' => "Y",
            'œ' => "oe",
            'Œ' => "OE",
            'æ' => "ae",
            'Æ' => "AE",
            '–' | '—' => "-",
            '‘' | '’' => "'",
            '“' | '”' => "\"",
            '…' => "...",
            '€' => "EUR",
            '♯' => "#",
            '♭' => "b",
            '°' | '\u{00A0}' => " ",
            c if (' '..='~').contains(&c) => {
                out.push(c as u8);
                continue;
            }
            _ => " ",
        };
        out.extend_from_slice(mapped.as_bytes());
    }
    if let Some(limit) = max_len {
        if out.len() > limit {
            out.truncate(limit);
        }
    }
    out
}

fn build_frame(device_id: DeviceId, payload: &[u8]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(8 + payload.len());
    frame.push(SYSEX_START);
    frame.extend_from_slice(&FATAR_MFR_ID);
    frame.push(SLMK2_PRODUCT_ID);
    frame.push(device_id.0 & 0x7F);
    frame.push(device_id.1 & 0x7F);
    for &b in payload {
        frame.push(b & 0x7F);
    }
    frame.push(SYSEX_END);
    frame
}

pub fn build_identification_request(device_id: DeviceId, app_name: &str) -> Vec<u8> {
    let mut name = sanitize_ascii(app_name, Some(31));
    if name.is_empty() {
        name.extend_from_slice(b"Ableton Live");
    }
    let mut payload = Vec::with_capacity(3 + name.len());
    payload.push(ITEM_IDENTIFICATION);
    payload.push(ID_FUNC_REQUEST);
    payload.extend_from_slice(&name);
    payload.push(0x00);
    build_frame(device_id, &payload)
}

pub fn build_identification_query(device_id: DeviceId) -> Vec<u8> {
    build_frame(device_id, &[ITEM_IDENTIFICATION, ID_FUNC_QUERY])
}

pub fn build_device_notification(device_id: DeviceId) -> Vec<u8> {
    build_frame(device_id, &[ITEM_SYSTEM, SYS_FUNC_DEVICE_NOTIFICATION])
}

pub fn build_logout_request(device_id: DeviceId) -> Vec<u8> {
    build_frame(device_id, &[ITEM_SYSTEM, SYS_FUNC_LOGOUT_REQUEST])
}

pub fn build_logout_confirmation(device_id: DeviceId) -> Vec<u8> {
    build_frame(device_id, &[ITEM_SYSTEM, SYS_FUNC_LOGOUT_CONFIRMATION])
}

pub fn build_send_icon_packet(
    device_id: DeviceId,
    packet_num: u8,
    pixels_565: &[u16; ICON_WIDTH * ICON_HEIGHT],
) -> Vec<u8> {
    assert!(packet_num < ICON_PACKET_COUNT);
    let start = (packet_num as usize) * ICON_PIXELS_PER_PACKET;
    let slice = &pixels_565[start..start + ICON_PIXELS_PER_PACKET];
    let mut payload = Vec::with_capacity(3 + ICON_PIXELS_PER_PACKET * 3);
    payload.push(ITEM_SYSTEM);
    payload.push(SYS_FUNC_SEND_ICON);
    payload.push(packet_num);
    for &px in slice {
        payload.push(((px >> 14) & 0x03) as u8);
        payload.push(((px >> 7) & 0x7F) as u8);
        payload.push((px & 0x7F) as u8);
    }
    build_frame(device_id, &payload)
}

pub fn build_clear_screen(device_id: DeviceId, color: Rgb) -> Vec<u8> {
    let (r, g, b) = rgb8_to_7(color);
    build_frame(device_id, &[ITEM_DISPLAY, DISP_FUNC_CLEAR_SCREEN, r, g, b])
}

pub fn build_draw_rect(
    device_id: DeviceId,
    x: u16,
    y: u16,
    w: u16,
    h: u16,
    color: Rgb,
) -> Vec<u8> {
    let (xm, xl) = encode_14bit(x);
    let (ym, yl) = encode_14bit(y);
    let (wm, wl) = encode_14bit(w);
    let (hm, hl) = encode_14bit(h);
    let (r, g, b) = rgb8_to_7(color);
    build_frame(
        device_id,
        &[
            ITEM_DISPLAY,
            DISP_FUNC_DRAW_RECT,
            xm,
            xl,
            ym,
            yl,
            wm,
            wl,
            hm,
            hl,
            r,
            g,
            b,
        ],
    )
}

pub fn build_plot_bitmap(
    device_id: DeviceId,
    x: u16,
    y: u16,
    group_idx: u8,
    icon_idx: u8,
    fg: Rgb,
    bg: Rgb,
) -> Vec<u8> {
    let (xm, xl) = encode_14bit(x);
    let (ym, yl) = encode_14bit(y);
    let (fr, fg_c, fb) = rgb8_to_7(fg);
    let (br, bg_c, bb) = rgb8_to_7(bg);
    build_frame(
        device_id,
        &[
            ITEM_DISPLAY,
            DISP_FUNC_PLOT_BITMAP,
            xm,
            xl,
            ym,
            yl,
            group_idx,
            icon_idx,
            fr,
            fg_c,
            fb,
            br,
            bg_c,
            bb,
        ],
    )
}

pub fn build_plot_device_icon(device_id: DeviceId, x: u16, y: u16) -> Vec<u8> {
    build_plot_bitmap(
        device_id,
        x,
        y,
        BMP_GROUP_DEVICE_ICON,
        0x00,
        (0, 0, 0),
        (0, 0, 0),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn build_write_text(
    device_id: DeviceId,
    x: u16,
    y: u16,
    max_width: u16,
    align: u8,
    size: u8,
    fg: Rgb,
    bg: Rgb,
    text: &str,
) -> Vec<u8> {
    let (xm, xl) = encode_14bit(x);
    let (ym, yl) = encode_14bit(y);
    let (wm, wl) = encode_14bit(max_width);
    let (fr, fg_c, fb) = rgb8_to_7(fg);
    let (br, bg_c, bb) = rgb8_to_7(bg);
    let ascii = sanitize_ascii(text, None);
    let mut payload = Vec::with_capacity(17 + ascii.len());
    payload.extend_from_slice(&[
        ITEM_DISPLAY,
        DISP_FUNC_WRITE_TEXT,
        xm,
        xl,
        ym,
        yl,
        wm,
        wl,
        align,
        size,
        fr,
        fg_c,
        fb,
        br,
        bg_c,
        bb,
    ]);
    payload.extend_from_slice(&ascii);
    payload.push(0x00);
    build_frame(device_id, &payload)
}

pub fn build_led_white(device_id: DeviceId, led_id: u8, is_on: bool) -> Vec<u8> {
    build_frame(
        device_id,
        &[ITEM_LED_WHITE, led_id, if is_on { 1 } else { 0 }],
    )
}

pub fn build_led_rgb(device_id: DeviceId, led_id: u8, color: Rgb, brightness: u8) -> Vec<u8> {
    let (r, g, b) = rgb8_to_7(color);
    build_frame(
        device_id,
        &[ITEM_LED_RGB, led_id, r, g, b, brightness.min(0x7F)],
    )
}

pub fn parse_sysex(data: &[u8], expected_device_id: Option<DeviceId>) -> Option<SlEvent> {
    if data.len() < 10 {
        return None;
    }
    if data[0] != SYSEX_START || data[data.len() - 1] != SYSEX_END {
        return None;
    }
    if data[1..4] != FATAR_MFR_ID || data[4] != SLMK2_PRODUCT_ID {
        return None;
    }
    let dev_id = (data[5], data[6]);
    if let Some(expected) = expected_device_id {
        if dev_id != expected {
            return None;
        }
    }

    let item_type = data[7];
    let body = &data[8..data.len() - 1];
    if body.is_empty() {
        return None;
    }

    match item_type {
        ITEM_IDENTIFICATION => match body[0] {
            ID_FUNC_APPROVED => Some(SlEvent::IdentificationApproved),
            ID_FUNC_REJECTED if body.len() >= 2 => {
                Some(SlEvent::IdentificationRejected { reason: body[1] })
            }
            ID_FUNC_QUERY if body.len() >= 2 => Some(SlEvent::IdentificationQueryResponse {
                is_identified: body[1] == 0x01,
            }),
            _ => None,
        },
        ITEM_SYSTEM => match body[0] {
            SYS_FUNC_LOGIN_CONFIRMATION | SYS_FUNC_LOGIN_RECALL => Some(SlEvent::SystemLogin {
                is_recall: body[0] == SYS_FUNC_LOGIN_RECALL,
                fw_major: *body.get(1).unwrap_or(&0),
                fw_minor: *body.get(2).unwrap_or(&0),
                fw_rev: *body.get(3).unwrap_or(&0),
                model_id: *body.get(4).unwrap_or(&0),
            }),
            SYS_FUNC_LOGOUT_REQUEST => Some(SlEvent::SystemLogoutRequest),
            SYS_FUNC_LOGOUT_CONFIRMATION => Some(SlEvent::SystemLogoutConfirmation),
            SYS_FUNC_STANDBY => Some(SlEvent::SystemStandby),
            SYS_FUNC_RESTART => Some(SlEvent::SystemRestart),
            SYS_FUNC_ICON_ACK if body.len() >= 2 => {
                Some(SlEvent::SystemIconAck { packet_num: body[1] })
            }
            SYS_FUNC_ICON_NACK if body.len() >= 2 => Some(SlEvent::SystemIconNack {
                expected_packet_num: body[1],
            }),
            _ => None,
        },
        ITEM_BUTTON if body.len() >= 2 => Some(SlEvent::Button {
            button_id: body[0],
            event_type: body[1],
        }),
        ITEM_ENCODER if body.len() >= 2 => Some(SlEvent::Encoder {
            encoder_id: body[0],
            delta: (body[1] as i32) - ENCODER_TICK_CENTER,
        }),
        ITEM_HARDWARE_SETTINGS => Some(SlEvent::HardwareSettings {
            status_byte: body[0],
        }),
        ITEM_MASTER_VOLUME if body.len() >= 2 => Some(SlEvent::MasterVolume {
            rw: body[0],
            volume: body[1],
            mute: *body.get(2).unwrap_or(&0),
        }),
        _ => None,
    }
}

pub fn format_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ableton_icon::ABLETON_ICON_565;

    fn assert_valid_sysex(frame: &[u8]) {
        assert!(frame.len() >= 10);
        assert_eq!(frame[0], SYSEX_START);
        assert_eq!(frame[frame.len() - 1], SYSEX_END);
        assert_eq!(&frame[1..4], &FATAR_MFR_ID);
        assert_eq!(frame[4], SLMK2_PRODUCT_ID);
        for &b in &frame[1..frame.len() - 1] {
            assert!(b <= 0x7F, "Byte 0x{:02X} has MSB set", b);
        }
    }

    #[test]
    fn test_14bit_coordinates() {
        assert_eq!(encode_14bit(84), (0, 84));
        assert_eq!(encode_14bit(156), (1, 28));
        assert_eq!(encode_14bit(293), (2, 37));
        assert_eq!(encode_14bit(31), (0, 31));
        for v in 0..=320u16 {
            let (m, l) = encode_14bit(v);
            assert_eq!(((m as u16) << 7) | (l as u16), v);
        }
    }

    #[test]
    fn test_french_ascii_sanitization() {
        let out = sanitize_ascii("Synthé Cœur Électro — N°1 €", None);
        assert_eq!(out, b"Synthe Coeur Electro - N 1 EUR");
    }

    #[test]
    fn test_icon_roundtrip_all_1024_pixels() {
        let dev = (0x12, 0x34);
        let mut rebuilt = Vec::with_capacity(1024);
        for pkt in 0..ICON_PACKET_COUNT {
            let frame = build_send_icon_packet(dev, pkt, &ABLETON_ICON_565);
            assert_valid_sysex(&frame);
            assert_eq!(frame.len(), 203);
            let data = &frame[10..frame.len() - 1];
            for chunk in data.chunks_exact(3) {
                let px = ((chunk[0] as u16) << 14) | ((chunk[1] as u16) << 7) | (chunk[2] as u16);
                rebuilt.push(px);
            }
        }
        assert_eq!(rebuilt.as_slice(), &ABLETON_ICON_565[..]);
    }

    #[test]
    fn test_parse_events() {
        let dev = (0x22, 0x55);
        let login = [0xF0, 0x00, 0x20, 0x1A, 0x16, 0x22, 0x55, 0x00, 0x01, 1, 1, 2, 0, 0xF7];
        assert_eq!(
            parse_sysex(&login, Some(dev)),
            Some(SlEvent::SystemLogin {
                is_recall: false,
                fw_major: 1,
                fw_minor: 1,
                fw_rev: 2,
                model_id: 0,
            })
        );
        let enc = [0xF0, 0x00, 0x20, 0x1A, 0x16, 0x22, 0x55, 0x03, 0x04, 0x3E, 0xF7];
        assert_eq!(
            parse_sysex(&enc, Some(dev)),
            Some(SlEvent::Encoder {
                encoder_id: ENC_JOYSTICK,
                delta: -2,
            })
        );
        // Wrong DeviceID ignored
        assert_eq!(parse_sysex(&enc, Some((0x11, 0x11))), None);
    }
}
