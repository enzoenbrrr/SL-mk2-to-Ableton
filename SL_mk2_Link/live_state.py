# -*- coding: utf-8 -*-
"""
Ableton Live state snapshot & listener management.

Captures key information from Ableton Live's Song / Selected Track / Device /
Transport APIs into a pure immutable dataclass (`LiveState`), isolating all
Live Object Model quirks (Master/Return/Group track differences, deleted
objects, listener cleanup) in one place.
"""

from dataclasses import dataclass
from typing import Callable, List, Optional, Tuple

from .config import DEFAULT_TRACK_COLOR

ColorRGB = Tuple[int, int, int]


def int_color_to_rgb(color_int: Optional[int], default: ColorRGB) -> ColorRGB:
    """Convert Ableton's 24-bit integer color (0xRRGGBB) to an RGB tuple."""
    if color_int is None:
        return default
    try:
        val = int(color_int)
        if val < 0:
            return default
        r = (val >> 16) & 0xFF
        g = (val >> 8) & 0xFF
        b = val & 0xFF
        if r + g + b < 45:
            return default
        return (r, g, b)
    except Exception:
        return default


def _safe_str(obj, fallback: str = "") -> str:
    try:
        return str(obj).replace("\r", " ").replace("\n", " ")
    except Exception:
        return fallback


def _safe_add_listener(obj, name: str, callback: Callable) -> bool:
    add_fn = getattr(obj, "add_{}_listener".format(name), None)
    has_fn = getattr(obj, "{}_has_listener".format(name), None)
    if add_fn is None:
        return False
    try:
        if has_fn is not None and has_fn(callback):
            return True
        add_fn(callback)
        return True
    except Exception:
        return False


def _safe_remove_listener(obj, name: str, callback: Callable) -> None:
    if obj is None:
        return
    remove_fn = getattr(obj, "remove_{}_listener".format(name), None)
    has_fn = getattr(obj, "{}_has_listener".format(name), None)
    if remove_fn is None:
        return
    try:
        if has_fn is None or has_fn(callback):
            remove_fn(callback)
    except Exception:
        pass


@dataclass(frozen=True)
class LiveState:
    """Immutable snapshot of the Ableton Live state sent to sl-mk2-ableton.exe."""

    track_name: str = "No Track"
    track_badge: str = "TRK"
    track_type: str = ""
    track_color: ColorRGB = DEFAULT_TRACK_COLOR
    is_master: bool = False
    is_return: bool = False
    can_mute_solo: bool = False
    can_arm: bool = False
    is_muted: bool = False
    is_soloed: bool = False
    is_armed: bool = False

    volume_norm: float = 0.85
    volume_str: str = "0.0 dB"
    pan_norm: float = 0.0
    pan_str: str = "C"

    device_name: str = ""
    device_count: int = 0
    device_index: int = -1

    clip_status: str = "none"  # none | playing | recording | triggered
    clip_name: str = ""

    tempo: float = 120.0
    sig_num: int = 4
    sig_den: int = 4
    is_playing: bool = False
    is_recording: bool = False
    is_looping: bool = False
    metronome: bool = False
    song_pos_str: str = "001.1"
    song_time: float = 0.0

    scene_index: int = 1
    scene_name: str = ""

    def to_udp_bytes(self) -> bytes:
        """Serialize into compact newline-delimited key=value UTF-8 datagram."""
        lines = (
            "type=state",
            "track_name={}".format(self.track_name),
            "track_badge={}".format(self.track_badge),
            "track_type={}".format(self.track_type),
            "track_color={},{},{}".format(
                self.track_color[0], self.track_color[1], self.track_color[2]
            ),
            "can_mute_solo={}".format(1 if self.can_mute_solo else 0),
            "can_arm={}".format(1 if self.can_arm else 0),
            "is_muted={}".format(1 if self.is_muted else 0),
            "is_soloed={}".format(1 if self.is_soloed else 0),
            "is_armed={}".format(1 if self.is_armed else 0),
            "vol_norm={:.4f}".format(self.volume_norm),
            "vol_str={}".format(self.volume_str),
            "pan_norm={:.4f}".format(self.pan_norm),
            "pan_str={}".format(self.pan_str),
            "device_name={}".format(self.device_name),
            "device_count={}".format(self.device_count),
            "device_index={}".format(self.device_index),
            "clip_status={}".format(self.clip_status),
            "clip_name={}".format(self.clip_name),
            "tempo={:.1f}".format(self.tempo),
            "sig_num={}".format(self.sig_num),
            "sig_den={}".format(self.sig_den),
            "is_playing={}".format(1 if self.is_playing else 0),
            "is_recording={}".format(1 if self.is_recording else 0),
            "is_looping={}".format(1 if self.is_looping else 0),
            "metronome={}".format(1 if self.metronome else 0),
            "song_pos={}".format(self.song_pos_str),
            "song_time={:.4f}".format(self.song_time),
            "scene_index={}".format(self.scene_index),
            "scene_name={}".format(self.scene_name),
        )
        return ("\n".join(lines) + "\n").encode("utf-8", errors="replace")


class LiveStateObserver:
    """Subscribes to Ableton Live listeners and notifies on relevant changes."""

    def __init__(
        self,
        song,
        on_change: Callable[[], None],
        on_meter: Optional[Callable[[float, float], None]] = None,
        log_fn: Optional[Callable[[str], None]] = None,
    ):
        self._song = song
        self._on_change = on_change
        self._on_meter = on_meter
        self._log = log_fn or (lambda _msg: None)

        self._observed_track = None
        self._observed_volume = None
        self._observed_pan = None
        self._observed_device = None
        self._observed_scene = None
        self._observed_meter_track = None
        self._last_song_pos = ""
        self._connected = False

        self._attach_song_listeners()
        self._attach_track_listeners()
        self._attach_scene_listeners()
        self._connected = True

    def disconnect(self) -> None:
        self._connected = False
        self._detach_track_listeners()
        self._detach_scene_listeners()
        self._detach_song_listeners()

    def _attach_song_listeners(self) -> None:
        song = self._song
        if song is None:
            return
        _safe_add_listener(song, "is_playing", self._notify_change)
        _safe_add_listener(song, "record_mode", self._notify_change)
        _safe_add_listener(song, "session_record", self._notify_change)
        _safe_add_listener(song, "loop", self._notify_change)
        _safe_add_listener(song, "metronome", self._notify_change)
        _safe_add_listener(song, "tempo", self._notify_change)
        _safe_add_listener(song, "signature_numerator", self._notify_change)
        _safe_add_listener(song, "signature_denominator", self._notify_change)
        _safe_add_listener(song, "tracks", self._notify_change)
        _safe_add_listener(song, "visible_tracks", self._notify_change)
        _safe_add_listener(song, "return_tracks", self._notify_change)

        view = getattr(song, "view", None)
        if view is not None:
            _safe_add_listener(view, "selected_track", self._on_selected_track_changed)
            _safe_add_listener(view, "selected_scene", self._on_selected_scene_changed)

    def _detach_song_listeners(self) -> None:
        song = self._song
        if song is None:
            return
        _safe_remove_listener(song, "is_playing", self._notify_change)
        _safe_remove_listener(song, "record_mode", self._notify_change)
        _safe_remove_listener(song, "session_record", self._notify_change)
        _safe_remove_listener(song, "loop", self._notify_change)
        _safe_remove_listener(song, "metronome", self._notify_change)
        _safe_remove_listener(song, "tempo", self._notify_change)
        _safe_remove_listener(song, "signature_numerator", self._notify_change)
        _safe_remove_listener(song, "signature_denominator", self._notify_change)
        _safe_remove_listener(song, "tracks", self._notify_change)
        _safe_remove_listener(song, "visible_tracks", self._notify_change)
        _safe_remove_listener(song, "return_tracks", self._notify_change)

        view = getattr(song, "view", None)
        if view is not None:
            _safe_remove_listener(view, "selected_track", self._on_selected_track_changed)
            _safe_remove_listener(view, "selected_scene", self._on_selected_scene_changed)

    def _on_selected_track_changed(self) -> None:
        self._attach_track_listeners()
        self._notify_change()

    def _on_selected_device_changed(self) -> None:
        self._attach_device_listeners()
        self._notify_change()

    def _on_selected_scene_changed(self) -> None:
        self._attach_scene_listeners()
        self._notify_change()

    def _attach_track_listeners(self) -> None:
        self._detach_track_listeners()
        view = getattr(self._song, "view", None)
        track = getattr(view, "selected_track", None) if view is not None else None
        if track is None:
            return

        self._observed_track = track
        _safe_add_listener(track, "name", self._notify_change)
        _safe_add_listener(track, "color", self._notify_change)
        _safe_add_listener(track, "devices", self._on_selected_device_changed)
        _safe_add_listener(track, "playing_slot_index", self._notify_change)
        _safe_add_listener(track, "fired_slot_index", self._notify_change)

        if self._on_meter is not None and getattr(track, "has_audio_output", False):
            self._observed_meter_track = track
            _safe_add_listener(track, "output_meter_left", self._notify_meter)
            _safe_add_listener(track, "output_meter_right", self._notify_meter)

        if track != getattr(self._song, "master_track", None):
            _safe_add_listener(track, "mute", self._notify_change)
            _safe_add_listener(track, "solo", self._notify_change)
        if getattr(track, "can_be_armed", False):
            _safe_add_listener(track, "arm", self._notify_change)
            _safe_add_listener(track, "implicit_arm", self._notify_change)

        track_view = getattr(track, "view", None)
        if track_view is not None:
            _safe_add_listener(
                track_view, "selected_device", self._on_selected_device_changed
            )

        mixer = getattr(track, "mixer_device", None)
        if mixer is not None:
            vol = getattr(mixer, "volume", None)
            if vol is not None:
                self._observed_volume = vol
                _safe_add_listener(vol, "value", self._notify_change)
            pan = getattr(mixer, "panning", None)
            if pan is not None:
                self._observed_pan = pan
                _safe_add_listener(pan, "value", self._notify_change)

        self._attach_device_listeners()

    def _detach_track_listeners(self) -> None:
        self._detach_device_listeners()
        if self._observed_volume is not None:
            _safe_remove_listener(self._observed_volume, "value", self._notify_change)
            self._observed_volume = None
        if self._observed_pan is not None:
            _safe_remove_listener(self._observed_pan, "value", self._notify_change)
            self._observed_pan = None

        if self._observed_meter_track is not None:
            _safe_remove_listener(
                self._observed_meter_track, "output_meter_left", self._notify_meter
            )
            _safe_remove_listener(
                self._observed_meter_track, "output_meter_right", self._notify_meter
            )
            self._observed_meter_track = None

        track = self._observed_track
        self._observed_track = None
        if track is not None:
            _safe_remove_listener(track, "name", self._notify_change)
            _safe_remove_listener(track, "color", self._notify_change)
            _safe_remove_listener(track, "devices", self._on_selected_device_changed)
            _safe_remove_listener(track, "playing_slot_index", self._notify_change)
            _safe_remove_listener(track, "fired_slot_index", self._notify_change)
            _safe_remove_listener(track, "mute", self._notify_change)
            _safe_remove_listener(track, "solo", self._notify_change)
            _safe_remove_listener(track, "arm", self._notify_change)
            _safe_remove_listener(track, "implicit_arm", self._notify_change)
            try:
                track_view = getattr(track, "view", None)
            except Exception:
                track_view = None
            if track_view is not None:
                _safe_remove_listener(
                    track_view, "selected_device", self._on_selected_device_changed
                )

    def _attach_device_listeners(self) -> None:
        self._detach_device_listeners()
        device = self._get_current_device(self._observed_track)
        if device is not None:
            self._observed_device = device
            _safe_add_listener(device, "name", self._notify_change)

    def _detach_device_listeners(self) -> None:
        if self._observed_device is not None:
            _safe_remove_listener(self._observed_device, "name", self._notify_change)
            self._observed_device = None

    def _attach_scene_listeners(self) -> None:
        self._detach_scene_listeners()
        view = getattr(self._song, "view", None)
        scene = getattr(view, "selected_scene", None) if view is not None else None
        if scene is not None:
            self._observed_scene = scene
            _safe_add_listener(scene, "name", self._notify_change)

    def _detach_scene_listeners(self) -> None:
        if self._observed_scene is not None:
            _safe_remove_listener(self._observed_scene, "name", self._notify_change)
            self._observed_scene = None

    def _notify_change(self) -> None:
        if self._connected:
            self._on_change()

    def _notify_meter(self) -> None:
        if self._connected and self._on_meter is not None:
            left, right = self.read_stereo_meter()
            self._on_meter(left, right)

    def read_stereo_meter(self) -> Tuple[float, float]:
        track = self._observed_track
        if track is None or not getattr(track, "has_audio_output", False):
            return (0.0, 0.0)
        try:
            left = getattr(track, "output_meter_left", None)
            right = getattr(track, "output_meter_right", None)
            if left is not None and right is not None:
                return (
                    max(0.0, min(1.0, float(left))),
                    max(0.0, min(1.0, float(right))),
                )
            mono = float(getattr(track, "output_meter_level", 0.0))
            val = max(0.0, min(1.0, mono))
            return (val, val)
        except Exception:
            return (0.0, 0.0)

    def ensure_track_synced(self) -> bool:
        view = getattr(self._song, "view", None)
        if view is None:
            return False
        changed = False
        current_track = getattr(view, "selected_track", None)
        if current_track != self._observed_track:
            self._attach_track_listeners()
            changed = True
        current_scene = getattr(view, "selected_scene", None)
        if current_scene != self._observed_scene:
            self._attach_scene_listeners()
            changed = True
        return changed

    def read_song_position_str(self) -> str:
        try:
            bt = self._song.get_current_beats_song_time()
            return "{:03d}.{}".format(int(bt.bars), int(bt.beats))
        except Exception:
            return "001.1"

    def poll_song_position_changed(self) -> bool:
        pos = self.read_song_position_str()
        if pos != self._last_song_pos:
            self._last_song_pos = pos
            return True
        return False

    @staticmethod
    def _get_current_device(track):
        if track is None:
            return None
        track_view = getattr(track, "view", None)
        dev = getattr(track_view, "selected_device", None) if track_view else None
        if dev is not None:
            return dev
        devices = getattr(track, "devices", None)
        if devices and len(devices) > 0:
            return devices[0]
        return None

    def get_all_navigable_tracks(self) -> List:
        tracks: List = []
        try:
            visible = getattr(self._song, "visible_tracks", None)
            if visible is None:
                visible = getattr(self._song, "tracks", ())
            tracks.extend(list(visible))
        except Exception:
            pass
        try:
            tracks.extend(list(getattr(self._song, "return_tracks", ())))
        except Exception:
            pass
        master = getattr(self._song, "master_track", None)
        if master is not None:
            tracks.append(master)
        return tracks

    def capture(self) -> LiveState:
        song = self._song
        if song is None:
            return LiveState()

        view = getattr(song, "view", None)
        track = getattr(view, "selected_track", None) if view is not None else None
        master_track = getattr(song, "master_track", None)
        return_tracks = list(getattr(song, "return_tracks", ()))
        regular_tracks = list(getattr(song, "tracks", ()))

        track_name = "No Track"
        track_badge = "TRK"
        track_type = ""
        track_color = DEFAULT_TRACK_COLOR
        is_master = False
        is_return = False
        can_mute_solo = False
        can_arm = False
        is_muted = False
        is_soloed = False
        is_armed = False
        volume_norm = 0.85
        volume_str = "0.0 dB"
        pan_norm = 0.0
        pan_str = "C"
        device_name = ""
        device_count = 0
        device_index = -1
        clip_status = "none"
        clip_name = ""

        if track is not None:
            track_name = _safe_str(getattr(track, "name", ""), "Track") or "Track"
            track_color = int_color_to_rgb(
                getattr(track, "color", None), DEFAULT_TRACK_COLOR
            )

            if track == master_track:
                is_master = True
                track_badge = "MAIN"
                track_type = "MASTER"
            elif track in return_tracks:
                is_return = True
                idx = return_tracks.index(track)
                track_badge = "RET {}".format(chr(ord("A") + idx))
                track_type = "RETURN"
                can_mute_solo = True
            else:
                can_mute_solo = True
                if track in regular_tracks:
                    idx = regular_tracks.index(track) + 1
                    track_badge = "TRK {}/{}".format(idx, len(regular_tracks))
                else:
                    track_badge = "TRK"

                if getattr(track, "is_foldable", False):
                    track_type = "GROUP"
                elif getattr(track, "has_midi_input", False):
                    track_type = "MIDI"
                elif getattr(track, "has_audio_input", False):
                    track_type = "AUDIO"
                else:
                    track_type = "TRACK"

            if can_mute_solo:
                try:
                    is_muted = bool(getattr(track, "mute", False))
                except Exception:
                    is_muted = False
                try:
                    is_soloed = bool(getattr(track, "solo", False))
                except Exception:
                    is_soloed = False

            try:
                can_arm = bool(getattr(track, "can_be_armed", False))
            except Exception:
                can_arm = False
            if can_arm:
                try:
                    is_armed = bool(
                        getattr(track, "arm", False)
                        or getattr(track, "implicit_arm", False)
                    )
                except Exception:
                    is_armed = False

            mixer = getattr(track, "mixer_device", None)
            if mixer is not None:
                vol = getattr(mixer, "volume", None)
                if vol is not None:
                    try:
                        v_min = float(getattr(vol, "min", 0.0))
                        v_max = float(getattr(vol, "max", 1.0))
                        v_span = (v_max - v_min) or 1.0
                        volume_norm = max(
                            0.0, min(1.0, (float(vol.value) - v_min) / v_span)
                        )
                    except Exception:
                        volume_norm = 0.0
                    volume_str = _safe_str(vol, "0.0 dB")

                pan = getattr(mixer, "panning", None)
                if pan is not None:
                    try:
                        pan_norm = max(-1.0, min(1.0, float(pan.value)))
                    except Exception:
                        pan_norm = 0.0
                    pan_str = _safe_str(pan, "C")

            try:
                devices = list(getattr(track, "devices", ()))
            except Exception:
                devices = []
            device_count = len(devices)
            dev = self._get_current_device(track)
            if dev is not None:
                device_name = _safe_str(getattr(dev, "name", ""), "")
                if dev in devices:
                    device_index = devices.index(dev) + 1

            # Active/triggered clip on selected track (Session View)
            try:
                clip_slots = getattr(track, "clip_slots", None)
                if clip_slots:
                    play_idx = int(getattr(track, "playing_slot_index", -1))
                    fired_idx = int(getattr(track, "fired_slot_index", -1))
                    if 0 <= play_idx < len(clip_slots):
                        slot = clip_slots[play_idx]
                        clip = getattr(slot, "clip", None)
                        is_rec = bool(
                            getattr(slot, "is_recording", False)
                            or (clip is not None and getattr(clip, "is_recording", False))
                        )
                        clip_status = "recording" if is_rec else "playing"
                        raw_name = _safe_str(getattr(clip, "name", ""), "").strip() if clip else ""
                        clip_name = raw_name or "Clip {}".format(play_idx + 1)
                    elif 0 <= fired_idx < len(clip_slots):
                        slot = clip_slots[fired_idx]
                        clip = getattr(slot, "clip", None)
                        clip_status = "triggered"
                        raw_name = _safe_str(getattr(clip, "name", ""), "").strip() if clip else ""
                        clip_name = raw_name or "Clip {}".format(fired_idx + 1)
            except Exception:
                clip_status = "none"
                clip_name = ""

        try:
            tempo = round(float(getattr(song, "tempo", 120.0)), 1)
        except Exception:
            tempo = 120.0
        sig_num = int(getattr(song, "signature_numerator", 4))
        sig_den = int(getattr(song, "signature_denominator", 4))
        is_playing = bool(getattr(song, "is_playing", False))
        is_recording = bool(
            getattr(song, "record_mode", False)
            or getattr(song, "session_record", False)
        )
        is_looping = bool(getattr(song, "loop", False))
        metronome = bool(getattr(song, "metronome", False))
        song_pos_str = self.read_song_position_str()
        self._last_song_pos = song_pos_str
        try:
            song_time = float(getattr(song, "current_song_time", 0.0))
        except Exception:
            song_time = 0.0

        scene_index = 1
        scene_name = ""
        scenes = list(getattr(song, "scenes", ()))
        selected_scene = getattr(view, "selected_scene", None) if view else None
        if selected_scene is not None:
            scene_name = _safe_str(getattr(selected_scene, "name", ""), "").strip()
            if selected_scene in scenes:
                scene_index = scenes.index(selected_scene) + 1

        return LiveState(
            track_name=track_name,
            track_badge=track_badge,
            track_type=track_type,
            track_color=track_color,
            is_master=is_master,
            is_return=is_return,
            can_mute_solo=can_mute_solo,
            can_arm=can_arm,
            is_muted=is_muted,
            is_soloed=is_soloed,
            is_armed=is_armed,
            volume_norm=volume_norm,
            volume_str=volume_str,
            pan_norm=pan_norm,
            pan_str=pan_str,
            device_name=device_name,
            device_count=device_count,
            device_index=device_index,
            clip_status=clip_status,
            clip_name=clip_name,
            tempo=tempo,
            sig_num=sig_num,
            sig_den=sig_den,
            is_playing=is_playing,
            is_recording=is_recording,
            is_looping=is_looping,
            metronome=metronome,
            song_pos_str=song_pos_str,
            song_time=song_time,
            scene_index=scene_index,
            scene_name=scene_name,
        )
