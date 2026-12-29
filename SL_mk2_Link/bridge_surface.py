# -*- coding: utf-8 -*-
"""
Lightweight Ableton Live 12 UDP Bridge for the native Rust SL mk2 engine.

Does NOT open any MIDI ports in Ableton (set Input/Output to 'None' in Live).
Instead:
  - Immediately pushes Live state snapshots over localhost UDP (127.0.0.1:11088)
    whenever tracks, mixer, devices, or transport change (~0 ms push latency).
  - Receives hardware button/encoder commands from `sl-mk2-ableton.exe` over
    localhost UDP (127.0.0.1:11089) and applies them safely on Live's main thread.
"""

import os
import socket
import subprocess
import time
import traceback
from typing import Callable, Optional, Tuple

try:
    import Live  # type: ignore
except ImportError:
    Live = None

from .config import (
    ABLETON_CMD_PORT,
    AUTO_LAUNCH_RUST,
    DEBUG_LOGGING,
    HEARTBEAT_INTERVAL_SEC,
    MIN_METER_PUSH_INTERVAL_SEC,
    MIN_STATE_PUSH_INTERVAL_SEC,
    PAN_STEP_PER_TICK,
    RUST_BYE_GRACE_SECS,
    RUST_EXE_NAME,
    RUST_LISTEN_PORT,
    RUST_PACE_MS,
    TEMPO_STEP_PER_TICK,
    UDP_HOST,
    VOLUME_STEP_PER_TICK,
)
from .live_state import LiveStateObserver

_CREATE_NO_WINDOW = 0x08000000


def parse_command_packet(raw: bytes) -> Optional[Tuple[str, int]]:
    """Parse a `cmd=...\nval=...\n` UDP packet sent by sl-mk2-ableton.exe."""
    try:
        text = raw.decode("utf-8", errors="ignore")
    except Exception:
        return None
    cmd = ""
    val = 0
    for line in text.splitlines():
        if "=" not in line:
            continue
        key, value = line.split("=", 1)
        if key == "cmd":
            cmd = value.strip()
        elif key == "val":
            try:
                val = int(value.strip())
            except ValueError:
                val = 0
    return (cmd, val) if cmd else None


class SLmk2BridgeSurface(object):
    """Thin Ableton Live Control Surface bridging Live <-> sl-mk2-ableton.exe via UDP."""

    def __init__(
        self,
        c_instance,
        rust_port: int = RUST_LISTEN_PORT,
        cmd_port: int = ABLETON_CMD_PORT,
        clock_fn: Optional[Callable[[], float]] = None,
        auto_launch: Optional[bool] = None,
    ):
        self._c_instance = c_instance
        self._clock = clock_fn or time.monotonic
        self._rust_port = rust_port
        self._rust_addr = (UDP_HOST, rust_port)
        self._cmd_port = cmd_port
        self._disconnected = False

        now = self._clock()
        self._dirty = True
        self._last_push_at = now - 1.0
        self._last_meter_push_at = now - 1.0
        self._last_meter_sent = (-1.0, -1.0)
        self._next_heartbeat_at = now + HEARTBEAT_INTERVAL_SEC

        self._tx_sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self._rx_sock: Optional[socket.socket] = None
        self._open_rx_socket()

        should_launch = AUTO_LAUNCH_RUST if auto_launch is None else auto_launch
        if should_launch:
            self._ensure_rust_engine_running()

        self._observer = LiveStateObserver(
            song=self._safe_song(),
            on_change=self._on_live_state_changed,
            on_meter=self._on_meter_changed,
            log_fn=self._log,
        )

        self._log(
            "SL_mk2_Link UDP Bridge ready (TX->{}:{}, RX<-{}:{})".format(
                UDP_HOST, rust_port, UDP_HOST, cmd_port
            )
        )
        self._push_state_now(force=True)

    def _find_rust_exe(self) -> Optional[str]:
        here = os.path.dirname(os.path.abspath(__file__))
        local_exe = os.path.join(here, RUST_EXE_NAME)
        if os.path.isfile(local_exe):
            return local_exe
        return None

    def _ensure_rust_engine_running(self) -> None:
        if os.name != "nt":
            return
        exe_path = self._find_rust_exe()
        if not exe_path:
            self._log(
                "Auto-launch skipped: {} not found in script folder".format(
                    RUST_EXE_NAME
                )
            )
            return
        cmd = [
            exe_path,
            "--parent-pid",
            str(os.getpid()),
            "--bye-grace-secs",
            str(RUST_BYE_GRACE_SECS),
            "--pace-ms",
            str(RUST_PACE_MS),
            "--listen-port",
            str(self._rust_port),
            "--ableton-port",
            str(self._cmd_port),
        ]
        try:
            subprocess.Popen(
                cmd,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                close_fds=True,
                creationflags=_CREATE_NO_WINDOW,
            )
            self._log("Auto-launched {} silently (parent PID={})".format(exe_path, os.getpid()))
        except Exception:
            self._log_exception("Failed to auto-launch {}".format(exe_path))

    def _open_rx_socket(self) -> None:
        try:
            sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            sock.setblocking(False)
            sock.bind((UDP_HOST, self._cmd_port))
            self._rx_sock = sock
        except Exception:
            self._log_exception(
                "Could not bind UDP command port {}:{}".format(UDP_HOST, self._cmd_port)
            )
            self._rx_sock = None

    # ------------------------------------------------------------------
    # Ableton Live Control Surface Interface
    # ------------------------------------------------------------------
    def disconnect(self) -> None:
        if self._disconnected:
            return
        self._disconnected = True
        self._log("Disconnecting SL_mk2_Link UDP Bridge")
        try:
            self._observer.disconnect()
        except Exception:
            self._log_exception("Error disconnecting observer")

        self._send_udp(b"type=bye\n")

        if self._rx_sock is not None:
            try:
                self._rx_sock.close()
            except Exception:
                pass
            self._rx_sock = None
        try:
            self._tx_sock.close()
        except Exception:
            pass

    def connect_script_instances(self, instanciated_scripts) -> None:
        pass

    def request_rebuild_midi_map(self) -> None:
        try:
            self._c_instance.request_rebuild_midi_map()
        except Exception:
            pass

    def build_midi_map(self, midi_map_handle) -> None:
        pass

    def port_settings_changed(self) -> None:
        self._push_state_now(force=True)

    def refresh_state(self) -> None:
        self._push_state_now(force=True)

    def receive_midi(self, midi_bytes) -> None:
        pass

    def receive_midi_chunk(self, midi_chunk) -> None:
        pass

    def can_lock_to_devices(self) -> bool:
        return False

    def supports_pad_translation(self) -> bool:
        return False

    def suggest_input_port(self) -> str:
        # Rust owns SL (Port 3) directly; Ableton should NOT lock it.
        return ""

    def suggest_output_port(self) -> str:
        return ""

    def suggest_map_mode(self, cc_no, channel):
        if Live is not None:
            return Live.MidiMap.MapMode.absolute
        return 0

    def application(self):
        if Live is not None:
            return Live.Application.get_application()
        return None

    def song(self):
        return self._safe_song()

    # ------------------------------------------------------------------
    # Periodic Loop (~10 Hz, invoked by Ableton Live on main thread)
    # ------------------------------------------------------------------
    def update_display(self) -> None:
        if self._disconnected:
            return
        try:
            self._drain_udp_commands()
            if self._observer.ensure_track_synced():
                self._dirty = True
            if self._observer.poll_song_position_changed():
                self._dirty = True

            now = self._clock()
            if self._dirty:
                self._push_state_now(force=True)
            elif now >= self._next_heartbeat_at:
                self._send_udp(b"type=ping\n")
                self._next_heartbeat_at = now + HEARTBEAT_INTERVAL_SEC

            # Also poll stereo meter cleanly so audio decay reaches 0.0 reliably
            left, right = self._observer.read_stereo_meter()
            self._push_meter_if_needed(left, right, force=False)
        except Exception:
            self._log_exception("Exception inside update_display")

    # ------------------------------------------------------------------
    # Live -> Rust UDP Push
    # ------------------------------------------------------------------
    def _on_live_state_changed(self) -> None:
        self._dirty = True
        # Push immediately so track/fader changes in Ableton reach Rust in <1 ms!
        self._push_state_now(force=False)

    def _on_meter_changed(self, left: float, right: float) -> None:
        self._push_meter_if_needed(left, right, force=False)

    def _push_meter_if_needed(
        self, left: float, right: float, force: bool = False
    ) -> None:
        if self._disconnected:
            return
        now = self._clock()
        if not force and (now - self._last_meter_push_at) < MIN_METER_PUSH_INTERVAL_SEC:
            return
        prev_l, prev_r = self._last_meter_sent
        # Avoid spamming zeros when the track is silent
        if (
            not force
            and abs(left - prev_l) < 0.008
            and abs(right - prev_r) < 0.008
        ):
            return
        self._last_meter_push_at = now
        self._last_meter_sent = (left, right)
        payload = "type=meter\nl={:.3f}\nr={:.3f}\n".format(left, right).encode("ascii")
        self._send_udp(payload)

    def _push_state_now(self, force: bool = False) -> None:
        if self._disconnected:
            return
        now = self._clock()
        if not force and (now - self._last_push_at) < MIN_STATE_PUSH_INTERVAL_SEC:
            return
        state = self._observer.capture()
        self._send_udp(state.to_udp_bytes())
        self._last_push_at = now
        self._next_heartbeat_at = now + HEARTBEAT_INTERVAL_SEC
        self._dirty = False

    def _send_udp(self, payload: bytes) -> None:
        try:
            self._tx_sock.sendto(payload, self._rust_addr)
        except Exception:
            pass

    # ------------------------------------------------------------------
    # Rust -> Live UDP Command Handling
    # ------------------------------------------------------------------
    def _drain_udp_commands(self) -> None:
        if self._rx_sock is None:
            return
        handled_any = False
        for _ in range(64):
            try:
                raw, _addr = self._rx_sock.recvfrom(512)
            except BlockingIOError:
                break
            except OSError:
                break
            parsed = parse_command_packet(raw)
            if parsed is not None:
                cmd, val = parsed
                self._execute_command(cmd, val)
                handled_any = True
        if handled_any:
            self._push_state_now(force=True)

    def _execute_command(self, cmd: str, val: int) -> None:
        if cmd == "hello":
            self._dirty = True
            return

        song = self._safe_song()
        if song is None:
            return

        if cmd == "loop_toggle":
            song.loop = not song.loop
        elif cmd == "stop":
            song.stop_playing()
        elif cmd == "play_toggle":
            if song.is_playing:
                song.stop_playing()
            else:
                song.start_playing()
        elif cmd == "rec_toggle":
            song.record_mode = not song.record_mode
        elif cmd == "metronome_toggle":
            song.metronome = not song.metronome
        elif cmd == "step_track":
            self._step_selected_track(val)
        elif cmd == "step_scene":
            self._step_selected_scene(val)
        elif cmd == "step_device":
            self._step_selected_device(val)
        elif cmd == "mute_toggle":
            self._toggle_selected_track_mute()
        elif cmd == "solo_toggle":
            self._toggle_selected_track_solo()
        elif cmd == "arm_toggle":
            self._toggle_selected_track_arm()
        elif cmd == "pan_reset":
            self._reset_selected_track_pan()
        elif cmd == "vol_delta":
            self._adjust_selected_track_volume(val)
        elif cmd == "pan_delta":
            self._adjust_selected_track_pan(val)
        elif cmd == "tempo_delta":
            new_tempo = max(
                20.0, min(999.0, float(song.tempo) + val * TEMPO_STEP_PER_TICK)
            )
            song.tempo = round(new_tempo, 1)
        elif cmd == "scrub_bars":
            self._scrub_bars(val)
        elif cmd == "jump_start":
            self._jump_to_loop_or_start()
        elif cmd == "undo":
            self._undo_last_action()

    # ------------------------------------------------------------------
    # Track / Scene / Device Actions
    # ------------------------------------------------------------------
    def _selected_track(self):
        song = self._safe_song()
        if song is None or getattr(song, "view", None) is None:
            return None
        return getattr(song.view, "selected_track", None)

    def _step_selected_track(self, step: int) -> None:
        song = self._safe_song()
        if song is None or step == 0:
            return
        tracks = self._observer.get_all_navigable_tracks()
        if not tracks:
            return
        current = self._selected_track()
        idx = -1
        try:
            idx = tracks.index(current)
        except ValueError:
            parent = getattr(current, "group_track", None)
            while parent is not None and idx < 0:
                try:
                    idx = tracks.index(parent)
                except ValueError:
                    parent = getattr(parent, "group_track", None)
            if idx < 0:
                idx = 0
        target = max(0, min(len(tracks) - 1, idx + step))
        if tracks[target] != current:
            song.view.selected_track = tracks[target]
            self._observer.ensure_track_synced()
            self._dirty = True

    def _step_selected_scene(self, step: int) -> None:
        song = self._safe_song()
        if song is None or step == 0:
            return
        scenes = list(getattr(song, "scenes", ()))
        if not scenes:
            return
        current = getattr(song.view, "selected_scene", None)
        try:
            idx = scenes.index(current)
        except ValueError:
            idx = 0
        target = max(0, min(len(scenes) - 1, idx + step))
        if scenes[target] != current:
            song.view.selected_scene = scenes[target]
            self._dirty = True

    def _step_selected_device(self, step: int) -> None:
        song = self._safe_song()
        track = self._selected_track()
        if song is None or track is None or step == 0:
            return
        devices = list(getattr(track, "devices", ()))
        if not devices:
            return
        track_view = getattr(track, "view", None)
        current = getattr(track_view, "selected_device", None) if track_view else None
        try:
            idx = devices.index(current)
        except ValueError:
            idx = 0
        target = max(0, min(len(devices) - 1, idx + step))
        select_device = getattr(song.view, "select_device", None)
        if select_device is not None:
            select_device(devices[target])
        elif track_view is not None:
            track_view.selected_device = devices[target]
        self._dirty = True

    def _toggle_selected_track_mute(self) -> None:
        song = self._safe_song()
        track = self._selected_track()
        if track is None or (song is not None and track == song.master_track):
            return
        track.mute = not track.mute

    def _toggle_selected_track_solo(self) -> None:
        song = self._safe_song()
        track = self._selected_track()
        if track is None or (song is not None and track == song.master_track):
            return
        track.solo = not track.solo

    def _toggle_selected_track_arm(self) -> None:
        track = self._selected_track()
        if track is None or not getattr(track, "can_be_armed", False):
            return
        track.arm = not track.arm

    def _adjust_selected_track_volume(self, delta: int) -> None:
        track = self._selected_track()
        if track is None:
            return
        mixer = getattr(track, "mixer_device", None)
        vol = getattr(mixer, "volume", None) if mixer else None
        if vol is None:
            return
        v_min = float(getattr(vol, "min", 0.0))
        v_max = float(getattr(vol, "max", 1.0))
        new_val = float(vol.value) + delta * VOLUME_STEP_PER_TICK * (v_max - v_min)
        vol.value = max(v_min, min(v_max, new_val))

    def _adjust_selected_track_pan(self, delta: int) -> None:
        track = self._selected_track()
        if track is None:
            return
        mixer = getattr(track, "mixer_device", None)
        pan = getattr(mixer, "panning", None) if mixer else None
        if pan is None:
            return
        p_min = float(getattr(pan, "min", -1.0))
        p_max = float(getattr(pan, "max", 1.0))
        new_val = float(pan.value) + delta * PAN_STEP_PER_TICK
        pan.value = max(p_min, min(p_max, new_val))

    def _reset_selected_track_pan(self) -> None:
        track = self._selected_track()
        if track is None:
            return
        mixer = getattr(track, "mixer_device", None)
        pan = getattr(mixer, "panning", None) if mixer else None
        if pan is not None:
            pan.value = 0.0

    def _scrub_bars(self, delta_bars: int) -> None:
        song = self._safe_song()
        if song is None or delta_bars == 0:
            return
        try:
            sig_num = float(getattr(song, "signature_numerator", 4))
            sig_den = float(getattr(song, "signature_denominator", 4)) or 4.0
            bar_beats = 4.0 * sig_num / sig_den
            song.jump_by(delta_bars * bar_beats)
            self._dirty = True
        except Exception:
            pass

    def _jump_to_loop_or_start(self) -> None:
        song = self._safe_song()
        if song is None:
            return
        try:
            if getattr(song, "loop", False):
                loop_start = float(getattr(song, "loop_start", 0.0))
                cur = float(getattr(song, "current_song_time", 0.0))
                if abs(cur - loop_start) > 0.01:
                    song.current_song_time = loop_start
                else:
                    song.current_song_time = 0.0
            else:
                song.current_song_time = 0.0
            self._dirty = True
        except Exception:
            pass

    def _undo_last_action(self) -> None:
        song = self._safe_song()
        if song is None:
            return
        try:
            if getattr(song, "can_undo", False):
                song.undo()
                self._dirty = True
        except Exception:
            pass

    def _safe_song(self):
        try:
            return self._c_instance.song()
        except Exception:
            return None

    def _log(self, message: str) -> None:
        if not DEBUG_LOGGING:
            return
        try:
            self._c_instance.log_message("[SL_mk2_Link] {}".format(message))
        except Exception:
            pass

    def _log_exception(self, context: str) -> None:
        try:
            self._c_instance.log_message(
                "[SL_mk2_Link] {}: {}".format(context, traceback.format_exc())
            )
        except Exception:
            pass
