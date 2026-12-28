//! Ableton Live state model and lightweight UDP wire protocol parser/formatter.

use crate::sl_protocol::Rgb;

pub const DEFAULT_RUST_LISTEN_PORT: u16 = 11088;
pub const DEFAULT_ABLETON_CMD_PORT: u16 = 11089;

#[derive(Debug, Clone, PartialEq)]
pub struct LiveState {
    pub track_name: String,
    pub track_badge: String,
    pub track_type: String,
    pub track_color: Rgb,
    pub can_mute_solo: bool,
    pub can_arm: bool,
    pub is_muted: bool,
    pub is_soloed: bool,
    pub is_armed: bool,

    pub volume_norm: f32,
    pub volume_str: String,
    pub pan_norm: f32,
    pub pan_str: String,

    pub device_name: String,
    pub device_count: u32,
    pub device_index: i32,

    pub clip_status: String, // "none" | "playing" | "recording" | "triggered"
    pub clip_name: String,

    pub tempo: f32,
    pub sig_num: u32,
    pub sig_den: u32,
    pub is_playing: bool,
    pub is_recording: bool,
    pub is_looping: bool,
    pub metronome: bool,
    pub song_pos_str: String,
    pub song_time: f64,

    pub scene_index: u32,
    pub scene_name: String,
}

impl Default for LiveState {
    fn default() -> Self {
        Self {
            track_name: "No Track".to_string(),
            track_badge: "TRK".to_string(),
            track_type: String::new(),
            track_color: (0, 188, 212),
            can_mute_solo: false,
            can_arm: false,
            is_muted: false,
            is_soloed: false,
            is_armed: false,
            volume_norm: 0.85,
            volume_str: "0.0 dB".to_string(),
            pan_norm: 0.0,
            pan_str: "C".to_string(),
            device_name: String::new(),
            device_count: 0,
            device_index: -1,
            clip_status: "none".to_string(),
            clip_name: String::new(),
            tempo: 120.0,
            sig_num: 4,
            sig_den: 4,
            is_playing: false,
            is_recording: false,
            is_looping: false,
            metronome: false,
            song_pos_str: "001.1".to_string(),
            song_time: 0.0,
            scene_index: 1,
            scene_name: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BridgePacket {
    State(LiveState),
    Meter { left: f32, right: f32 },
    Ping,
    Bye,
}

fn parse_bool(val: &str) -> bool {
    val == "1" || val.eq_ignore_ascii_case("true")
}

fn parse_rgb(val: &str) -> Option<Rgb> {
    let mut parts = val.split(',');
    let r = parts.next()?.trim().parse::<u8>().ok()?;
    let g = parts.next()?.trim().parse::<u8>().ok()?;
    let b = parts.next()?.trim().parse::<u8>().ok()?;
    Some((r, g, b))
}

/// Parse a newline-delimited `key=value` UTF-8 UDP datagram sent by the
/// Ableton Live Python bridge.
pub fn parse_bridge_packet(bytes: &[u8]) -> Option<BridgePacket> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut pkt_type = "";
    let mut state = LiveState::default();
    let mut meter_l: f32 = 0.0;
    let mut meter_r: f32 = 0.0;

    for line in text.lines() {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        match key {
            "type" => pkt_type = val,
            "l" => {
                if let Ok(v) = val.parse::<f32>() {
                    meter_l = v.clamp(0.0, 1.0);
                }
            }
            "r" => {
                if let Ok(v) = val.parse::<f32>() {
                    meter_r = v.clamp(0.0, 1.0);
                }
            }
            "track_name" => state.track_name = val.to_string(),
            "track_badge" => state.track_badge = val.to_string(),
            "track_type" => state.track_type = val.to_string(),
            "track_color" => {
                if let Some(rgb) = parse_rgb(val) {
                    state.track_color = rgb;
                }
            }
            "can_mute_solo" => state.can_mute_solo = parse_bool(val),
            "can_arm" => state.can_arm = parse_bool(val),
            "is_muted" => state.is_muted = parse_bool(val),
            "is_soloed" => state.is_soloed = parse_bool(val),
            "is_armed" => state.is_armed = parse_bool(val),
            "vol_norm" => {
                if let Ok(v) = val.parse::<f32>() {
                    state.volume_norm = v.clamp(0.0, 1.0);
                }
            }
            "vol_str" => state.volume_str = val.to_string(),
            "pan_norm" => {
                if let Ok(p) = val.parse::<f32>() {
                    state.pan_norm = p.clamp(-1.0, 1.0);
                }
            }
            "pan_str" => state.pan_str = val.to_string(),
            "device_name" => state.device_name = val.to_string(),
            "device_count" => {
                if let Ok(n) = val.parse::<u32>() {
                    state.device_count = n;
                }
            }
            "device_index" => {
                if let Ok(i) = val.parse::<i32>() {
                    state.device_index = i;
                }
            }
            "clip_status" => state.clip_status = val.to_string(),
            "clip_name" => state.clip_name = val.to_string(),
            "tempo" => {
                if let Ok(t) = val.parse::<f32>() {
                    state.tempo = t;
                }
            }
            "sig_num" => {
                if let Ok(n) = val.parse::<u32>() {
                    state.sig_num = n;
                }
            }
            "sig_den" => {
                if let Ok(d) = val.parse::<u32>() {
                    state.sig_den = d;
                }
            }
            "is_playing" => state.is_playing = parse_bool(val),
            "is_recording" => state.is_recording = parse_bool(val),
            "is_looping" => state.is_looping = parse_bool(val),
            "metronome" => state.metronome = parse_bool(val),
            "song_pos" => state.song_pos_str = val.to_string(),
            "song_time" => {
                if let Ok(t) = val.parse::<f64>() {
                    state.song_time = t;
                }
            }
            "scene_index" => {
                if let Ok(s) = val.parse::<u32>() {
                    state.scene_index = s;
                }
            }
            "scene_name" => state.scene_name = val.to_string(),
            _ => {}
        }
    }

    match pkt_type {
        "state" => Some(BridgePacket::State(state)),
        "meter" => Some(BridgePacket::Meter {
            left: meter_l,
            right: meter_r,
        }),
        "ping" => Some(BridgePacket::Ping),
        "bye" => Some(BridgePacket::Bye),
        _ => None,
    }
}

pub fn format_command(cmd: &str, value: Option<i32>) -> Vec<u8> {
    match value {
        Some(v) => format!("cmd={}\nval={}\n", cmd, v).into_bytes(),
        None => format!("cmd={}\n", cmd).into_bytes(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_state_packet() {
        let raw = b"type=state\ntrack_name=Grand Piano\ntrack_badge=TRK 2/8\ntrack_type=MIDI\ntrack_color=255,120,40\ncan_mute_solo=1\ncan_arm=1\nis_armed=1\nvol_norm=0.75\nvol_str=-3.0 dB\npan_norm=-0.5\npan_str=25L\ndevice_name=Analog\ndevice_count=2\ndevice_index=1\ntempo=124.5\nsig_num=3\nsig_den=4\nis_playing=1\nsong_pos=004.2\nscene_index=3\n";
        let pkt = parse_bridge_packet(raw).expect("valid state packet");
        match pkt {
            BridgePacket::State(s) => {
                assert_eq!(s.track_name, "Grand Piano");
                assert_eq!(s.track_color, (255, 120, 40));
                assert!(s.is_armed);
                assert!(s.is_playing);
                assert_eq!(s.sig_num, 3);
                assert_eq!(s.song_pos_str, "004.2");
                assert_eq!(s.scene_index, 3);
            }
            _ => panic!("expected State"),
        }
    }

    #[test]
    fn test_parse_bye_ping_and_meter() {
        assert_eq!(parse_bridge_packet(b"type=bye\n"), Some(BridgePacket::Bye));
        assert_eq!(parse_bridge_packet(b"type=ping\n"), Some(BridgePacket::Ping));
        assert_eq!(
            parse_bridge_packet(b"type=meter\nl=0.625\nr=0.500\n"),
            Some(BridgePacket::Meter {
                left: 0.625,
                right: 0.5
            })
        );
        assert_eq!(parse_bridge_packet(b"garbage"), None);
    }
}
