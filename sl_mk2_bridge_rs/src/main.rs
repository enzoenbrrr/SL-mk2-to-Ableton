//! Native high-speed Studiologic SL mk2 <-> Ableton Live 12 bridge.
//!
//! Runs as a lightweight Windows executable with true 1 ms timer resolution
//! (`timeBeginPeriod(1)`), pacing SL Link LCD SysEx commands at 1-2 ms instead
//! of Ableton's 100 ms `update_display()` tick (~20x faster screen refresh!).

mod ableton_icon;
mod sl_protocol;
mod state;
mod ui_renderer;
mod winmm_midi;

use std::collections::VecDeque;
use std::env;
use std::io::ErrorKind;
use std::net::{SocketAddr, UdpSocket};
use std::thread;
use std::time::{Duration, Instant};

use ableton_icon::ABLETON_ICON_565;
use sl_protocol::{
    build_device_notification, build_identification_query, build_identification_request,
    build_led_rgb, build_logout_confirmation, build_logout_request, build_send_icon_packet,
    format_hex, generate_device_id, model_name, parse_sysex, DeviceId, Rgb, SlEvent, BTN_APPLY,
    BTN_CANCEL, BTN_ENC_1, BTN_ENC_2, BTN_ENC_3, BTN_ENC_4, BTN_ENC_B, BTN_EVENT_LONG,
    BTN_EVENT_SHORT, BTN_GLOBAL, BTN_HOME, BTN_JOY_DOWN, BTN_JOY_LEFT, BTN_JOY_MAIN,
    BTN_JOY_RIGHT, BTN_JOY_UP, BTN_ZONE_1, BTN_ZONE_2, BTN_ZONE_3, BTN_ZONE_4, ENC_B,
    ENC_JOYSTICK, ENC_ZONE_1, ENC_ZONE_2, ENC_ZONE_3, ENC_ZONE_4, ICON_PACKET_COUNT,
    ID_REJECT_LIST_FULL, ID_REJECT_TAKEN_OR_RESERVED, LED_RGB_ZONE_4,
};
use state::{
    format_command, parse_bridge_packet, BridgePacket, LiveState, DEFAULT_ABLETON_CMD_PORT,
    DEFAULT_RUST_LISTEN_PORT,
};
use ui_renderer::{
    tempo_pulse_led, PacedFrame, PopupKind, SlMk2Renderer, BPM_COLOR, TEMPO_LED_MAX_BR,
    TEMPO_LED_MIN_BR,
};
use winmm_midi::{
    find_sl_link_ports, install_ctrl_c_handler, is_stop_requested, list_midi_ports,
    HighResTimerGuard, ParentProcessWatcher, WinMidiLink, MMSYSERR_ALLOCATED,
    MMSYSERR_INVALHANDLE, MMSYSERR_NODRIVER,
};

const APP_DISPLAY_NAME: &str = "Ableton Live";
const IDENTIFY_RETRY: Duration = Duration::from_secs(2);
const IDENTIFY_FULL_RETRY: Duration = Duration::from_secs(5);
const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(2);
const PRESENCE_QUERY_INTERVAL: Duration = Duration::from_secs(10);
const ABLETON_TIMEOUT: Duration = Duration::from_secs(7);
const ABLETON_HELLO_INTERVAL: Duration = Duration::from_secs(2);
const PORT_RETRY_INTERVAL: Duration = Duration::from_millis(1500);
const POPUP_DURATION: Duration = Duration::from_millis(1100);
const TOAST_DURATION: Duration = Duration::from_millis(900);
const VU_FRAME_INTERVAL: Duration = Duration::from_millis(75); // ~13 fps smooth & USB-safe
const VU_PEAK_HOLD: Duration = Duration::from_millis(550);
const TEMPO_LED_INTERVAL: Duration = Duration::from_millis(50); // ~20 Hz smooth envelope
const CONTROL_FRAME_DELAY_MS: u64 = 4;
const MAX_CONSECUTIVE_TX_ERRORS: u8 = 5;
const MAX_ICON_RETRIES: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SessionState {
    Identifying,
    Registered,
    Active,
    Standby,
}

struct CliArgs {
    list_only: bool,
    in_filter: Option<String>,
    out_filter: Option<String>,
    pace_ms: u64,
    verbose: bool,
    listen_port: u16,
    ableton_port: u16,
    parent_pid: Option<u32>,
    bye_grace_secs: Option<u64>,
}

fn parse_args() -> CliArgs {
    let mut cfg = CliArgs {
        list_only: false,
        in_filter: None,
        out_filter: None,
        pace_ms: 2,
        verbose: false,
        listen_port: DEFAULT_RUST_LISTEN_PORT,
        ableton_port: DEFAULT_ABLETON_CMD_PORT,
        parent_pid: None,
        bye_grace_secs: None,
    };

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--list" | "-l" => cfg.list_only = true,
            "--verbose" | "-v" => cfg.verbose = true,
            "--in-port" => cfg.in_filter = args.next(),
            "--out-port" => cfg.out_filter = args.next(),
            "--pace-ms" => {
                if let Some(v) = args.next().and_then(|s| s.parse::<u64>().ok()) {
                    cfg.pace_ms = v.clamp(1, 30);
                }
            }
            "--listen-port" => {
                if let Some(v) = args.next().and_then(|s| s.parse::<u16>().ok()) {
                    cfg.listen_port = v;
                }
            }
            "--ableton-port" => {
                if let Some(v) = args.next().and_then(|s| s.parse::<u16>().ok()) {
                    cfg.ableton_port = v;
                }
            }
            "--parent-pid" => {
                cfg.parent_pid = args.next().and_then(|s| s.parse::<u32>().ok());
            }
            "--bye-grace-secs" => {
                cfg.bye_grace_secs = args.next().and_then(|s| s.parse::<u64>().ok());
            }
            "--help" | "-h" => {
                println!("sl-mk2-ableton - Native high-speed Studiologic SL mk2 <-> Ableton Live 12 bridge");
                println!();
                println!("Options :");
                println!("  --list, -l            Liste tous les ports MIDI Windows et quitte");
                println!("  --in-port <filtre>    Filtre de nom pour le port MIDI IN (defaut: MIDIIN3 + SL)");
                println!("  --out-port <filtre>   Filtre de nom pour le port MIDI OUT (defaut: MIDIOUT3 + SL)");
                println!("  --pace-ms <ms>        Delai entre trames LCD en ms (defaut: 2, plage: 1..30)");
                println!("  --verbose, -v         Affiche les trames SysEx brutes");
                println!("  --listen-port <p>     Port UDP ecoute depuis Ableton (defaut: 11088)");
                println!("  --ableton-port <p>    Port UDP commandes vers Ableton (defaut: 11089)");
                println!("  --parent-pid <pid>    Quitte automatiquement quand le processus parent se ferme");
                println!("  --bye-grace-secs <s>  Quitte apres <s> secondes sans reconnexion apres un 'bye'");
                std::process::exit(0);
            }
            _ => {}
        }
    }
    cfg
}

fn print_midi_ports() {
    let (inputs, outputs) = list_midi_ports();
    println!("=== Ports MIDI IN (Windows) ===");
    if inputs.is_empty() {
        println!("  (aucun port detecte)");
    } else {
        for p in &inputs {
            println!("  [{}] {}", p.id, p.name);
        }
    }
    println!();
    println!("=== Ports MIDI OUT (Windows) ===");
    if outputs.is_empty() {
        println!("  (aucun port detecte)");
    } else {
        for p in &outputs {
            println!("  [{}] {}", p.id, p.name);
        }
    }
}

struct BridgeApp {
    cfg: CliArgs,
    udp: UdpSocket,
    ableton_addr: SocketAddr,
    midi: Option<WinMidiLink>,
    last_port_try: Instant,
    warned_port_missing: bool,
    warned_port_busy: bool,

    device_id: DeviceId,
    id_salt: u64,
    session: SessionState,
    next_identify_at: Instant,
    next_keepalive_at: Instant,
    next_query_at: Instant,

    icon_transfer_active: bool,
    icon_retries: u8,

    renderer: SlMk2Renderer,
    control_queue: VecDeque<PacedFrame>,
    display_queue: VecDeque<PacedFrame>,
    next_sysex_at: Instant,
    consecutive_tx_errors: u8,
    force_full_redraw: bool,

    ableton_connected: bool,
    last_ableton_rx: Instant,
    next_ableton_hello: Instant,
    latest_state: Option<LiveState>,
    state_dirty: bool,

    parent_watcher: Option<ParentProcessWatcher>,
    next_parent_check: Instant,
    bye_exit_deadline: Option<Instant>,

    // Tempo RGB LED pulse (Encoder Zone 4: pink on beat 1, white on other beats
    // when metronome is ON; completely OFF when metronome is OFF)
    beat_anchor_beats: f64,
    beat_anchor_at: Instant,
    was_playing: bool,
    last_tempo_led: Option<(Rgb, u8)>,
    next_tempo_led_at: Instant,

    // Real-time stereo VU-meter ballistics (fast attack, smooth release + peak hold)
    vu_target_l: f32,
    vu_target_r: f32,
    vu_disp_l: f32,
    vu_disp_r: f32,
    vu_peak_l: f32,
    vu_peak_r: f32,
    vu_peak_l_at: Instant,
    vu_peak_r_at: Instant,
    last_vu_tick: Instant,
    next_vu_at: Instant,

    // Temporary large pop-up overlay auto-close timer
    popup_expires_at: Option<Instant>,
}

enum InitResult {
    Ready(BridgeApp),
    AlreadyRunning,
    Error(String),
}

impl BridgeApp {
    fn new(cfg: CliArgs) -> InitResult {
        let bind_addr = format!("127.0.0.1:{}", cfg.listen_port);
        let udp = match UdpSocket::bind(&bind_addr) {
            Ok(sock) => sock,
            Err(e) if e.kind() == ErrorKind::AddrInUse && cfg.parent_pid.is_some() => {
                // Another sl-mk2-ableton instance is already running and owning the port;
                // exit silently so Ableton reloads/new sets reuse the live instance.
                return InitResult::AlreadyRunning;
            }
            Err(e) => {
                return InitResult::Error(format!(
                    "Impossible d'ouvrir le port UDP {} : {}",
                    bind_addr, e
                ));
            }
        };
        if let Err(e) = udp.set_nonblocking(true) {
            return InitResult::Error(format!("set_nonblocking UDP echoue : {}", e));
        }

        let ableton_addr: SocketAddr = match format!("127.0.0.1:{}", cfg.ableton_port).parse() {
            Ok(a) => a,
            Err(e) => return InitResult::Error(format!("Adresse Ableton invalide : {}", e)),
        };

        let parent_watcher = match cfg.parent_pid {
            Some(pid) => match ParentProcessWatcher::open(pid) {
                Some(w) => Some(w),
                None => {
                    return InitResult::Error(format!(
                        "Processus parent (PID {}) introuvable ou deja ferme.",
                        pid
                    ));
                }
            },
            None => None,
        };

        let now = Instant::now();
        let pace = cfg.pace_ms;
        InitResult::Ready(Self {
            cfg,
            udp,
            ableton_addr,
            midi: None,
            last_port_try: now - PORT_RETRY_INTERVAL,
            warned_port_missing: false,
            warned_port_busy: false,
            device_id: generate_device_id(1),
            id_salt: 1,
            session: SessionState::Identifying,
            next_identify_at: now,
            next_keepalive_at: now,
            next_query_at: now + PRESENCE_QUERY_INTERVAL,
            icon_transfer_active: false,
            icon_retries: 0,
            renderer: SlMk2Renderer::new(pace),
            control_queue: VecDeque::new(),
            display_queue: VecDeque::new(),
            next_sysex_at: now,
            consecutive_tx_errors: 0,
            force_full_redraw: false,
            ableton_connected: false,
            last_ableton_rx: now - ABLETON_TIMEOUT,
            next_ableton_hello: now,
            latest_state: None,
            state_dirty: false,
            parent_watcher,
            next_parent_check: now + Duration::from_millis(250),
            bye_exit_deadline: None,
            beat_anchor_beats: 0.0,
            beat_anchor_at: now,
            was_playing: false,
            last_tempo_led: None,
            next_tempo_led_at: now,
            vu_target_l: 0.0,
            vu_target_r: 0.0,
            vu_disp_l: 0.0,
            vu_disp_r: 0.0,
            vu_peak_l: 0.0,
            vu_peak_r: 0.0,
            vu_peak_l_at: now,
            vu_peak_r_at: now,
            last_vu_tick: now,
            next_vu_at: now,
            popup_expires_at: None,
        })
    }

    fn send_ableton_cmd(&self, cmd: &str, val: Option<i32>) {
        let pkt = format_command(cmd, val);
        let _ = self.udp.send_to(&pkt, self.ableton_addr);
    }

    fn enqueue_control(&mut self, bytes: Vec<u8>) {
        self.control_queue.push_back(PacedFrame {
            bytes,
            delay_ms: CONTROL_FRAME_DELAY_MS,
        });
    }

    fn send_midi_now(&mut self, bytes: &[u8]) {
        if self.cfg.verbose {
            println!("[TX] {}", format_hex(bytes));
        }
        let err_code = match &self.midi {
            Some(link) => link.send_sysex(bytes).err(),
            None => None,
        };
        match err_code {
            None => {
                self.consecutive_tx_errors = 0;
            }
            Some(code) => {
                self.consecutive_tx_errors = self.consecutive_tx_errors.saturating_add(1);
                let fatal = code == MMSYSERR_INVALHANDLE || code == MMSYSERR_NODRIVER;
                if fatal || self.consecutive_tx_errors >= MAX_CONSECUTIVE_TX_ERRORS {
                    println!(
                        "[WARN] Liaison USB MIDI perdue avec le SL mk2 (code {}) -> reconnexion...",
                        code
                    );
                    self.drop_midi_connection();
                } else if self.cfg.verbose {
                    println!(
                        "[WARN] Erreur TX MIDI transitoire (code {}, #{}) — ignoree",
                        code, self.consecutive_tx_errors
                    );
                }
            }
        }
    }

    fn drop_midi_connection(&mut self) {
        self.midi = None;
        self.session = SessionState::Identifying;
        self.icon_transfer_active = false;
        self.control_queue.clear();
        self.display_queue.clear();
        self.consecutive_tx_errors = 0;
        self.renderer.reset();
        self.renderer.set_icon_ready(false);
        self.warned_port_missing = false;
        self.warned_port_busy = false;
    }

    fn try_connect_midi(&mut self, now: Instant) {
        if self.midi.is_some() || now.duration_since(self.last_port_try) < PORT_RETRY_INTERVAL {
            return;
        }
        self.last_port_try = now;

        let (in_opt, out_opt) = find_sl_link_ports(
            self.cfg.in_filter.as_deref(),
            self.cfg.out_filter.as_deref(),
        );

        let (Some(in_port), Some(out_port)) = (in_opt, out_opt) else {
            if !self.warned_port_missing {
                println!(
                    "[ATTENTE] SL mk2 (MIDIIN3 / MIDIOUT3) non detecte. Branchez le clavier en USB..."
                );
                self.warned_port_missing = true;
            }
            return;
        };

        match WinMidiLink::open(in_port.id, out_port.id) {
            Ok(link) => {
                println!(
                    "[MIDI OK] Connecte au SL mk2 : IN='{}' | OUT='{}' (DeviceID={:02X} {:02X}, pace={}ms)",
                    in_port.name, out_port.name, self.device_id.0, self.device_id.1, self.cfg.pace_ms
                );
                self.midi = Some(link);
                self.warned_port_missing = false;
                self.warned_port_busy = false;
                self.session = SessionState::Identifying;
                self.next_identify_at = now;
                self.renderer.reset();
                self.renderer.set_icon_ready(false);
                self.control_queue.clear();
                self.display_queue.clear();
                self.consecutive_tx_errors = 0;
            }
            Err(err) => {
                if err.code == MMSYSERR_ALLOCATED {
                    if !self.warned_port_busy {
                        println!(
                            "[PORT OCCUPE] Impossible d'ouvrir '{}' / '{}' (deja utilise par un autre logiciel).",
                            in_port.name, out_port.name
                        );
                        println!(
                            "  -> Dans Ableton Live : Parametres MIDI -> mettez Entree/Sortie sur 'Aucun' pour SL_mk2_Link."
                        );
                        println!(
                            "  -> Et fermez Numa Player / SL Editor s'ils sont ouverts. Nouvelle tentative automatique..."
                        );
                        self.warned_port_busy = true;
                    }
                } else if !self.warned_port_busy {
                    println!("[WARN] Ouverture MIDI echouee : {}", err.message);
                    self.warned_port_busy = true;
                }
            }
        }
    }

    fn poll_ableton_udp(&mut self, now: Instant) {
        let mut buf = [0u8; 2048];
        let mut got_packet = false;
        loop {
            match self.udp.recv_from(&mut buf) {
                Ok((len, _addr)) => {
                    got_packet = true;
                    if let Some(pkt) = parse_bridge_packet(&buf[..len]) {
                        match pkt {
                            BridgePacket::State(st) => {
                                self.bye_exit_deadline = None;
                                if !self.ableton_connected {
                                    println!("[ABLETON OK] Connecte a Ableton Live 12 !");
                                    self.ableton_connected = true;
                                    self.force_full_redraw = true;
                                }
                                // If track changed, immediately reset VU meter & close any popup
                                let track_changed = self
                                    .latest_state
                                    .as_ref()
                                    .map(|prev| {
                                        prev.track_name != st.track_name
                                            || prev.track_badge != st.track_badge
                                    })
                                    .unwrap_or(false);
                                if track_changed {
                                    self.reset_vu_ballistics(now);
                                    if self.renderer.is_popup_open() {
                                        self.popup_expires_at = None;
                                        let restore = self.renderer.close_popup(self.device_id, &st);
                                        self.display_queue.extend(restore);
                                    }
                                }
                                self.sync_tempo_phase(&st, now);
                                self.last_ableton_rx = now;
                                self.latest_state = Some(st);
                                self.state_dirty = true;
                            }
                            BridgePacket::Meter { left, right } => {
                                self.last_ableton_rx = now;
                                self.vu_target_l = left;
                                self.vu_target_r = right;
                                if left > self.vu_disp_l {
                                    self.vu_disp_l = left;
                                }
                                if right > self.vu_disp_r {
                                    self.vu_disp_r = right;
                                }
                                if left >= self.vu_peak_l {
                                    self.vu_peak_l = left;
                                    self.vu_peak_l_at = now;
                                }
                                if right >= self.vu_peak_r {
                                    self.vu_peak_r = right;
                                    self.vu_peak_r_at = now;
                                }
                            }
                            BridgePacket::Ping => {
                                self.bye_exit_deadline = None;
                                self.last_ableton_rx = now;
                                if !self.ableton_connected {
                                    self.send_ableton_cmd("hello", None);
                                }
                            }
                            BridgePacket::Bye => {
                                if self.ableton_connected {
                                    println!("[ABLETON] Ableton Live ferme -> mode attente.");
                                    self.ableton_connected = false;
                                    self.latest_state = None;
                                    self.popup_expires_at = None;
                                    self.reset_vu_ballistics(now);
                                    self.force_full_redraw = true;
                                    self.state_dirty = true;
                                }
                                if let Some(grace) = self.cfg.bye_grace_secs {
                                    self.bye_exit_deadline =
                                        Some(now + Duration::from_secs(grace));
                                }
                            }
                        }
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }

        if !got_packet
            && self.ableton_connected
            && now.duration_since(self.last_ableton_rx) > ABLETON_TIMEOUT
        {
            println!("[ABLETON] Connexion perdue (timeout) -> mode attente.");
            self.ableton_connected = false;
            self.latest_state = None;
            self.force_full_redraw = true;
            self.state_dirty = true;
        }

        if !self.ableton_connected && now >= self.next_ableton_hello {
            self.send_ableton_cmd("hello", None);
            self.next_ableton_hello = now + ABLETON_HELLO_INTERVAL;
        }
    }

    fn poll_sl_midi(&mut self, now: Instant) {
        if self.midi.as_ref().map(|l| l.is_closed()).unwrap_or(false) {
            println!("[WARN] Port MIDI ferme par Windows (MIM_CLOSE) -> reconnexion...");
            self.drop_midi_connection();
            return;
        }
        let messages = match &self.midi {
            Some(link) => link.drain_rx(),
            None => return,
        };
        for raw in messages {
            if self.cfg.verbose {
                println!("[RX] {}", format_hex(&raw));
            }
            if let Some(ev) = parse_sysex(&raw, Some(self.device_id)) {
                self.handle_sl_event(ev, now);
            }
        }
    }

    fn handle_sl_event(&mut self, ev: SlEvent, now: Instant) {
        match ev {
            SlEvent::IdentificationApproved => {
                println!(
                    "[SL LINK OK] Identification acceptee ! Sur le SL mk2 : bouton APP -> '{}'.",
                    APP_DISPLAY_NAME
                );
                self.session = SessionState::Registered;
                let msg = build_device_notification(self.device_id);
                self.enqueue_control(msg);
                self.next_keepalive_at = now + KEEPALIVE_INTERVAL;
                self.next_query_at = now + PRESENCE_QUERY_INTERVAL;
            }
            SlEvent::IdentificationRejected { reason } => {
                if reason == ID_REJECT_TAKEN_OR_RESERVED {
                    self.id_salt += 1;
                    self.device_id = generate_device_id(self.id_salt);
                    println!(
                        "[SL LINK] DeviceID rejete (deja pris), nouvel ID={:02X} {:02X}",
                        self.device_id.0, self.device_id.1
                    );
                    self.next_identify_at = now;
                } else if reason == ID_REJECT_LIST_FULL {
                    println!("[SL LINK] Liste APP du SL mk2 pleine, nouvelle tentative dans 5s...");
                    self.next_identify_at = now + IDENTIFY_FULL_RETRY;
                }
            }
            SlEvent::IdentificationQueryResponse { is_identified } => {
                if !is_identified {
                    println!("[SL LINK] Clavier redemarre -> re-identification...");
                    self.session = SessionState::Identifying;
                    self.icon_transfer_active = false;
                    self.display_queue.clear();
                    self.renderer.reset();
                    self.renderer.set_icon_ready(false);
                    self.next_identify_at = now;
                }
            }
            SlEvent::SystemLogin {
                is_recall,
                fw_major,
                fw_minor,
                fw_rev,
                model_id,
            } => {
                println!(
                    "[SL LINK OK] {} connecte en mode App ({}, FW {}.{}.{}) !",
                    model_name(model_id),
                    if is_recall { "Recall" } else { "Login" },
                    fw_major,
                    fw_minor,
                    fw_rev
                );
                self.session = SessionState::Active;
                self.next_keepalive_at = now + KEEPALIVE_INTERVAL;
                self.next_query_at = now + PRESENCE_QUERY_INTERVAL;
                self.renderer.set_icon_ready(is_recall);
                self.request_full_redraw();
                self.send_ableton_cmd("hello", None);
                if !is_recall {
                    self.icon_transfer_active = true;
                    self.icon_retries = 0;
                    let pkt0 = build_send_icon_packet(self.device_id, 0, &ABLETON_ICON_565);
                    self.enqueue_control(pkt0);
                }
            }
            SlEvent::SystemStandby => {
                println!("[SL LINK] Standby (retour temporaire au mode clavier).");
                self.session = SessionState::Standby;
                self.icon_transfer_active = false;
                self.display_queue.clear();
            }
            SlEvent::SystemRestart => {
                println!("[SL LINK] Retour en mode App -> rafraichissement rapide.");
                self.session = SessionState::Active;
                self.request_full_redraw();
                self.send_ableton_cmd("hello", None);
            }
            SlEvent::SystemLogoutRequest => {
                println!("[SL LINK] Logout demande par le clavier -> confirmation.");
                self.icon_transfer_active = false;
                self.display_queue.clear();
                let confirm = build_logout_confirmation(self.device_id);
                self.send_midi_now(&confirm);
                self.session = SessionState::Registered;
            }
            SlEvent::SystemLogoutConfirmation => {}
            SlEvent::SystemIconAck { packet_num } => {
                if !self.icon_transfer_active {
                    return;
                }
                self.icon_retries = 0;
                let next = packet_num + 1;
                if next < ICON_PACKET_COUNT {
                    let pkt = build_send_icon_packet(self.device_id, next, &ABLETON_ICON_565);
                    self.enqueue_control(pkt);
                } else {
                    self.icon_transfer_active = false;
                    if self.session == SessionState::Active {
                        let frames = self.renderer.render_device_icon(self.device_id);
                        self.display_queue.extend(frames);
                    }
                }
            }
            SlEvent::SystemIconNack { expected_packet_num } => {
                if !self.icon_transfer_active {
                    return;
                }
                self.icon_retries += 1;
                if self.icon_retries <= MAX_ICON_RETRIES && expected_packet_num < ICON_PACKET_COUNT {
                    let pkt = build_send_icon_packet(
                        self.device_id,
                        expected_packet_num,
                        &ABLETON_ICON_565,
                    );
                    self.enqueue_control(pkt);
                } else {
                    self.icon_transfer_active = false;
                }
            }
            SlEvent::Button {
                button_id,
                event_type,
            } => {
                if self.session == SessionState::Active
                    && (event_type == BTN_EVENT_SHORT || event_type == BTN_EVENT_LONG)
                {
                    self.handle_button(button_id, event_type == BTN_EVENT_LONG);
                }
            }
            SlEvent::Encoder { encoder_id, delta } => {
                if self.session == SessionState::Active && delta != 0 {
                    self.handle_encoder(encoder_id, delta);
                }
            }
            SlEvent::HardwareSettings { .. } | SlEvent::MasterVolume { .. } => {}
        }
    }

    fn handle_button(&mut self, button_id: u8, is_long: bool) {
        match button_id {
            BTN_ZONE_1 => self.send_ableton_cmd("loop_toggle", None),
            BTN_ZONE_2 => self.send_ableton_cmd("stop", None),
            BTN_ZONE_3 => self.send_ableton_cmd("play_toggle", None),
            BTN_ZONE_4 => self.send_ableton_cmd("rec_toggle", None),
            BTN_JOY_LEFT => self.send_ableton_cmd("step_track", Some(-1)),
            BTN_JOY_RIGHT => self.send_ableton_cmd("step_track", Some(1)),
            BTN_JOY_UP => self.send_ableton_cmd("step_scene", Some(-1)),
            BTN_JOY_DOWN => self.send_ableton_cmd("step_scene", Some(1)),
            BTN_JOY_MAIN | BTN_APPLY => self.send_ableton_cmd("arm_toggle", None),
            BTN_ENC_1 | BTN_CANCEL => self.send_ableton_cmd("mute_toggle", None),
            BTN_ENC_2 => {
                self.send_ableton_cmd("pan_reset", None);
                self.show_popup(PopupKind::Pan, POPUP_DURATION);
            }
            BTN_ENC_3 => self.send_ableton_cmd("solo_toggle", None),
            BTN_ENC_4 | BTN_GLOBAL => self.send_ableton_cmd("metronome_toggle", None),
            BTN_ENC_B => {
                if is_long {
                    self.send_ableton_cmd("undo", None);
                    self.show_popup(
                        PopupKind::Toast {
                            title: "EDITION".to_string(),
                            value: "UNDO".to_string(),
                            subtitle: "Derniere action annulee".to_string(),
                            accent: BPM_COLOR,
                        },
                        TOAST_DURATION,
                    );
                } else {
                    self.send_ableton_cmd("jump_start", None);
                    let is_loop = self
                        .latest_state
                        .as_ref()
                        .map(|s| s.is_looping)
                        .unwrap_or(false);
                    self.show_popup(
                        PopupKind::Toast {
                            title: "TIMELINE".to_string(),
                            value: if is_loop {
                                "DEBUT BOUCLE".to_string()
                            } else {
                                "MESURE 1.1".to_string()
                            },
                            subtitle: "Tete de lecture replacee".to_string(),
                            accent: (196, 206, 220),
                        },
                        TOAST_DURATION,
                    );
                }
            }
            BTN_HOME => self.request_full_redraw(),
            _ => {}
        }
    }

    fn handle_encoder(&mut self, encoder_id: u8, delta: i32) {
        match encoder_id {
            ENC_ZONE_1 => {
                self.send_ableton_cmd("vol_delta", Some(delta));
                self.show_popup(PopupKind::Volume, POPUP_DURATION);
            }
            ENC_ZONE_2 => {
                self.send_ableton_cmd("pan_delta", Some(delta));
                self.show_popup(PopupKind::Pan, POPUP_DURATION);
            }
            ENC_ZONE_3 => {
                self.send_ableton_cmd("step_device", Some(if delta > 0 { 1 } else { -1 }))
            }
            ENC_ZONE_4 => {
                self.send_ableton_cmd("tempo_delta", Some(delta));
                self.show_popup(PopupKind::Tempo, POPUP_DURATION);
            }
            ENC_JOYSTICK => {
                self.send_ableton_cmd("step_track", Some(if delta > 0 { 1 } else { -1 }))
            }
            ENC_B => self.send_ableton_cmd("scrub_bars", Some(delta)),
            _ => {}
        }
    }

    fn show_popup(&mut self, kind: PopupKind, duration: Duration) {
        if self.session != SessionState::Active || !self.ableton_connected {
            return;
        }
        let now = Instant::now();
        self.popup_expires_at = Some(now + duration);
        if let Some(ref st) = self.latest_state {
            let frames = self.renderer.render_popup(self.device_id, &kind, st);
            self.display_queue.extend(frames);
        }
    }

    fn reset_vu_ballistics(&mut self, now: Instant) {
        self.vu_target_l = 0.0;
        self.vu_target_r = 0.0;
        self.vu_disp_l = 0.0;
        self.vu_disp_r = 0.0;
        self.vu_peak_l = 0.0;
        self.vu_peak_r = 0.0;
        self.vu_peak_l_at = now;
        self.vu_peak_r_at = now;
    }

    fn tick_popup_and_vu(&mut self, now: Instant) {
        if self.midi.is_none() || self.session != SessionState::Active || !self.ableton_connected {
            return;
        }

        // Auto-close pop-up overlay after inactivity
        if let Some(exp) = self.popup_expires_at {
            if now >= exp && self.display_queue.is_empty() {
                self.popup_expires_at = None;
                if let Some(ref st) = self.latest_state {
                    let frames = self.renderer.close_popup(self.device_id, st);
                    self.display_queue.extend(frames);
                }
                return;
            }
        }

        // Real-time stereo VU-meter ballistics (~18 fps, only when queue & popup are idle)
        if self.renderer.is_popup_open() || !self.display_queue.is_empty() || now < self.next_vu_at {
            return;
        }
        let dt = now.duration_since(self.last_vu_tick).as_secs_f32().min(0.2);
        self.last_vu_tick = now;
        self.next_vu_at = now + VU_FRAME_INTERVAL;

        // Smooth release decay (~1.6 units/sec -> ~0.6s full-scale falloff)
        let decay = dt * 1.65;
        if self.vu_target_l >= self.vu_disp_l {
            self.vu_disp_l = self.vu_target_l;
        } else {
            self.vu_disp_l = (self.vu_disp_l - decay).max(self.vu_target_l).max(0.0);
        }
        if self.vu_target_r >= self.vu_disp_r {
            self.vu_disp_r = self.vu_target_r;
        } else {
            self.vu_disp_r = (self.vu_disp_r - decay).max(self.vu_target_r).max(0.0);
        }

        // Peak hold (550 ms hold, then gentle glide down)
        let peak_decay = dt * 0.85;
        if now.duration_since(self.vu_peak_l_at) > VU_PEAK_HOLD {
            self.vu_peak_l = (self.vu_peak_l - peak_decay).max(self.vu_disp_l).max(0.0);
        }
        if now.duration_since(self.vu_peak_r_at) > VU_PEAK_HOLD {
            self.vu_peak_r = (self.vu_peak_r - peak_decay).max(self.vu_disp_r).max(0.0);
        }

        let frames = self.renderer.render_vu_meter(
            self.device_id,
            self.vu_disp_l,
            self.vu_disp_r,
            self.vu_peak_l,
            self.vu_peak_r,
        );
        self.display_queue.extend(frames);
    }

    fn sync_tempo_phase(&mut self, st: &LiveState, now: Instant) {
        let bpm = (st.tempo as f64).clamp(20.0, 999.0);
        let elapsed = now.duration_since(self.beat_anchor_at).as_secs_f64();
        let predicted = self.beat_anchor_beats + elapsed * (bpm / 60.0);

        if st.is_playing {
            let drift = st.song_time - predicted;
            if !self.was_playing || drift.abs() > 0.15 {
                // Hard-lock right onto Ableton's beat when Play starts, loops, or scrubs
                self.beat_anchor_beats = st.song_time;
            } else {
                // Smoothly trim minor UDP/poll jitter without visual jumps
                self.beat_anchor_beats = predicted + drift * 0.25;
            }
            self.beat_anchor_at = now;
            self.was_playing = true;
        } else {
            // Keep pulsing across the full bar (e.g. 1 pink + 3 white in 4/4) even
            // while stopped so you can preview both tempo and time signature live.
            let bar_len_qn = 4.0 * (st.sig_num.max(1) as f64) / (st.sig_den.max(1) as f64);
            self.beat_anchor_beats = predicted.rem_euclid(bar_len_qn);
            self.beat_anchor_at = now;
            self.was_playing = false;
        }
    }

    fn tick_tempo_led(&mut self, now: Instant) {
        if self.midi.is_none()
            || self.session != SessionState::Active
            || !self.ableton_connected
            || !self.control_queue.is_empty()
            || !self.display_queue.is_empty()
            || now < self.next_sysex_at
            || now < self.next_tempo_led_at
        {
            return;
        }
        let Some(ref st) = self.latest_state else {
            return;
        };

        self.next_tempo_led_at = now + TEMPO_LED_INTERVAL;

        // When metronome is OFF, stop blinking and turn the Tempo LED off cleanly.
        if !st.metronome {
            let off = ((0, 0, 0), 0);
            if self.last_tempo_led != Some(off) {
                self.last_tempo_led = Some(off);
                let msg = build_led_rgb(self.device_id, LED_RGB_ZONE_4, (0, 0, 0), 0);
                self.send_midi_now(&msg);
                self.next_sysex_at = now + Duration::from_millis(3);
            }
            return;
        }

        let bpm = (st.tempo as f64).clamp(20.0, 999.0);
        let elapsed = now.duration_since(self.beat_anchor_at).as_secs_f64();
        let beats_now = self.beat_anchor_beats + elapsed * (bpm / 60.0);
        let (color, br) = tempo_pulse_led(beats_now, st.sig_num, st.sig_den);

        let should_send = match self.last_tempo_led {
            None => true,
            Some((prev_color, prev_br)) => {
                if color != prev_color {
                    true
                } else if br == prev_br {
                    false
                } else if br == TEMPO_LED_MAX_BR || br == TEMPO_LED_MIN_BR {
                    true
                } else {
                    prev_br.abs_diff(br) >= 5
                }
            }
        };

        if should_send {
            self.last_tempo_led = Some((color, br));
            let msg = build_led_rgb(self.device_id, LED_RGB_ZONE_4, color, br);
            self.send_midi_now(&msg);
            self.next_sysex_at = now + Duration::from_millis(3);
        }
    }

    fn request_full_redraw(&mut self) {
        self.display_queue.clear();
        self.renderer.reset();
        self.last_tempo_led = None;
        self.popup_expires_at = None;
        self.force_full_redraw = true;
        self.state_dirty = true;
    }

    fn tick_protocol(&mut self, now: Instant) {
        if self.midi.is_none() {
            return;
        }
        if self.session == SessionState::Identifying {
            if now >= self.next_identify_at && self.control_queue.is_empty() {
                let req = build_identification_request(self.device_id, APP_DISPLAY_NAME);
                self.enqueue_control(req);
                self.next_identify_at = now + IDENTIFY_RETRY;
            }
            return;
        }

        if now >= self.next_keepalive_at {
            let notif = build_device_notification(self.device_id);
            self.enqueue_control(notif);
            self.next_keepalive_at = now + KEEPALIVE_INTERVAL;
        }

        if now >= self.next_query_at {
            let q = build_identification_query(self.device_id);
            self.enqueue_control(q);
            self.next_query_at = now + PRESENCE_QUERY_INTERVAL;
        }
    }

    fn tick_display(&mut self, now: Instant) {
        if self.midi.is_none() {
            return;
        }

        if self.session == SessionState::Active {
            // Only compute next diff when current fast paced batch finishes draining
            // (takes ~15-50 ms!), automatically coalescing rapid scrolling/faders.
            if (self.display_queue.is_empty() || self.force_full_redraw) && self.state_dirty {
                let frames = if self.ableton_connected {
                    if let Some(ref st) = self.latest_state {
                        self.renderer
                            .render_live(self.device_id, st, self.force_full_redraw)
                    } else {
                        self.renderer
                            .render_waiting(self.device_id, self.force_full_redraw)
                    }
                } else {
                    self.renderer
                        .render_waiting(self.device_id, self.force_full_redraw)
                };
                self.force_full_redraw = false;
                self.state_dirty = false;
                self.display_queue.extend(frames);
            }
        }

        // Unified paced SysEx transmitter: high-priority protocol/keepalive packets
        // ALWAYS preempt display/VU frames and never collide at 0 ms gap.
        if now >= self.next_sysex_at {
            let next_frame = if let Some(ctrl) = self.control_queue.pop_front() {
                Some(ctrl)
            } else if self.session == SessionState::Active {
                self.display_queue.pop_front()
            } else {
                None
            };
            if let Some(frame) = next_frame {
                self.send_midi_now(&frame.bytes);
                self.next_sysex_at = now + Duration::from_millis(frame.delay_ms);
            }
        }
    }

    fn shutdown(&mut self) {
        if self.midi.is_some() && self.session != SessionState::Identifying {
            println!("\n[STOP] Envoi Logout Request au SL mk2...");
            let logout = build_logout_request(self.device_id);
            self.send_midi_now(&logout);
            thread::sleep(Duration::from_millis(30));
        }
        self.midi = None;
    }

    fn should_auto_exit(&mut self, now: Instant) -> bool {
        if let Some(deadline) = self.bye_exit_deadline {
            if now >= deadline {
                println!("[AUTO-EXIT] Delai apres fermeture du script ecoule -> arret propre.");
                return true;
            }
        }
        if now >= self.next_parent_check {
            self.next_parent_check = now + Duration::from_millis(250);
            if let Some(ref watcher) = self.parent_watcher {
                if watcher.has_exited() {
                    println!("[AUTO-EXIT] Ableton Live s'est ferme -> arret propre.");
                    return true;
                }
            }
        }
        false
    }

    fn run(&mut self) {
        println!("============================================================");
        println!("  SL mk2 <-> Ableton Live 12  (Native Rust Engine)");
        println!(
            "  UDP ecoute={} | Ableton={} | Pacing LCD={}ms",
            self.cfg.listen_port, self.cfg.ableton_port, self.cfg.pace_ms
        );
        println!("  Appuyez sur Ctrl+C pour quitter proprement.");
        println!("============================================================");

        while !is_stop_requested() {
            let now = Instant::now();
            if self.should_auto_exit(now) {
                break;
            }
            self.try_connect_midi(now);
            self.poll_ableton_udp(now);
            self.poll_sl_midi(now);
            self.tick_protocol(now);
            self.tick_display(now);
            self.tick_popup_and_vu(now);
            self.tick_tempo_led(now);

            // 1 ms loop with timeBeginPeriod(1) active: <0.1% CPU, ultra-snappy response!
            thread::sleep(Duration::from_millis(1));
        }

        self.shutdown();
    }
}

fn main() {
    let cfg = parse_args();
    if cfg.list_only {
        print_midi_ports();
        return;
    }

    install_ctrl_c_handler();
    let _timer_guard = HighResTimerGuard::enable();

    match BridgeApp::new(cfg) {
        InitResult::Ready(mut app) => app.run(),
        InitResult::AlreadyRunning => {
            // Silently exit so an already-running instance stays active.
        }
        InitResult::Error(e) => {
            eprintln!("[ERREUR] {}", e);
            std::process::exit(1);
        }
    }
}
