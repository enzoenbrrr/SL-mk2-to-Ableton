# -*- coding: utf-8 -*-
"""
Unit & localhost UDP loopback tests for the SL88_GT_Link Ableton UDP Bridge.
Run with: python -m unittest discover -s tests -v
"""

import socket
import unittest

from SL88_GT_Link import create_instance
from SL88_GT_Link.bridge_surface import SL88BridgeSurface, parse_command_packet


class _ListenerMixin:
    def __init__(self):
        self._listeners = {}

    def _add(self, name, cb):
        lst = self._listeners.setdefault(name, [])
        if cb not in lst:
            lst.append(cb)

    def _remove(self, name, cb):
        lst = self._listeners.get(name, [])
        if cb in lst:
            lst.remove(cb)

    def _has(self, name, cb):
        return cb in self._listeners.get(name, [])

    def _fire(self, name):
        for cb in list(self._listeners.get(name, [])):
            cb()

    def total_listeners(self):
        return sum(len(v) for v in self._listeners.values())


class MockParam(_ListenerMixin):
    def __init__(self, value, min_val=0.0, max_val=1.0, fmt=None):
        super().__init__()
        self._value = value
        self.min = min_val
        self.max = max_val
        self._fmt = fmt

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, val):
        self._value = val
        self._fire("value")

    def add_value_listener(self, cb): self._add("value", cb)
    def remove_value_listener(self, cb): self._remove("value", cb)
    def value_has_listener(self, cb): return self._has("value", cb)

    def __str__(self):
        return self._fmt(self._value) if self._fmt else "{:.2f}".format(self._value)


class MockDevice(_ListenerMixin):
    def __init__(self, name):
        super().__init__()
        self._name = name

    @property
    def name(self): return self._name
    def add_name_listener(self, cb): self._add("name", cb)
    def remove_name_listener(self, cb): self._remove("name", cb)
    def name_has_listener(self, cb): return self._has("name", cb)


class MockTrackView(_ListenerMixin):
    def __init__(self, selected_device=None):
        super().__init__()
        self._selected_device = selected_device

    @property
    def selected_device(self): return self._selected_device

    @selected_device.setter
    def selected_device(self, dev):
        self._selected_device = dev
        self._fire("selected_device")

    def add_selected_device_listener(self, cb): self._add("selected_device", cb)
    def remove_selected_device_listener(self, cb): self._remove("selected_device", cb)
    def selected_device_has_listener(self, cb): return self._has("selected_device", cb)


class MockMixer:
    def __init__(self, volume=0.85, pan=0.0):
        self.volume = MockParam(volume, 0.0, 1.0, fmt=lambda v: "{:.1f} dB".format((v - 0.85) * 40.0))
        self.panning = MockParam(pan, -1.0, 1.0, fmt=lambda p: "C" if abs(p) < 0.01 else "{:.0f}".format(p * 50))


class MockTrack(_ListenerMixin):
    def __init__(self, name, color=0x30B0FF, is_midi=True, is_audio=False, is_master=False, is_return=False, devices=None):
        super().__init__()
        self._name = name
        self._color = color
        self.has_midi_input = is_midi
        self.has_audio_input = is_audio
        self.has_audio_output = True
        self.output_meter_left = 0.0
        self.output_meter_right = 0.0
        self.playing_slot_index = -1
        self.fired_slot_index = -1
        self.clip_slots = []
        self.is_foldable = False
        self.can_be_armed = not (is_master or is_return)
        self._is_master = is_master
        self._mute = False
        self._solo = False
        self._arm = False
        self._implicit_arm = False
        self.devices = list(devices or [])
        self.view = MockTrackView(self.devices[0] if self.devices else None)
        self.mixer_device = MockMixer()

    @property
    def name(self): return self._name
    @name.setter
    def name(self, v): self._name = v; self._fire("name")
    @property
    def color(self): return self._color
    @property
    def mute(self):
        if self._is_master: raise AttributeError("master")
        return self._mute
    @mute.setter
    def mute(self, v):
        if self._is_master: raise AttributeError("master")
        self._mute = bool(v); self._fire("mute")
    @property
    def solo(self):
        if self._is_master: raise AttributeError("master")
        return self._solo
    @solo.setter
    def solo(self, v):
        if self._is_master: raise AttributeError("master")
        self._solo = bool(v); self._fire("solo")
    @property
    def arm(self):
        if not self.can_be_armed: raise AttributeError("no arm")
        return self._arm
    @arm.setter
    def arm(self, v):
        if not self.can_be_armed: raise AttributeError("no arm")
        self._arm = bool(v); self._fire("arm")
    @property
    def implicit_arm(self): return self._implicit_arm

    def add_name_listener(self, cb): self._add("name", cb)
    def remove_name_listener(self, cb): self._remove("name", cb)
    def name_has_listener(self, cb): return self._has("name", cb)
    def add_color_listener(self, cb): self._add("color", cb)
    def remove_color_listener(self, cb): self._remove("color", cb)
    def color_has_listener(self, cb): return self._has("color", cb)
    def add_devices_listener(self, cb): self._add("devices", cb)
    def remove_devices_listener(self, cb): self._remove("devices", cb)
    def devices_has_listener(self, cb): return self._has("devices", cb)
    def add_mute_listener(self, cb): self._add("mute", cb)
    def remove_mute_listener(self, cb): self._remove("mute", cb)
    def mute_has_listener(self, cb): return self._has("mute", cb)
    def add_solo_listener(self, cb): self._add("solo", cb)
    def remove_solo_listener(self, cb): self._remove("solo", cb)
    def solo_has_listener(self, cb): return self._has("solo", cb)
    def add_arm_listener(self, cb): self._add("arm", cb)
    def remove_arm_listener(self, cb): self._remove("arm", cb)
    def arm_has_listener(self, cb): return self._has("arm", cb)
    def add_implicit_arm_listener(self, cb): self._add("implicit_arm", cb)
    def remove_implicit_arm_listener(self, cb): self._remove("implicit_arm", cb)
    def implicit_arm_has_listener(self, cb): return self._has("implicit_arm", cb)
    def add_playing_slot_index_listener(self, cb): self._add("playing_slot_index", cb)
    def remove_playing_slot_index_listener(self, cb): self._remove("playing_slot_index", cb)
    def playing_slot_index_has_listener(self, cb): return self._has("playing_slot_index", cb)
    def add_fired_slot_index_listener(self, cb): self._add("fired_slot_index", cb)
    def remove_fired_slot_index_listener(self, cb): self._remove("fired_slot_index", cb)
    def fired_slot_index_has_listener(self, cb): return self._has("fired_slot_index", cb)
    def add_output_meter_left_listener(self, cb): self._add("output_meter_left", cb)
    def remove_output_meter_left_listener(self, cb): self._remove("output_meter_left", cb)
    def output_meter_left_has_listener(self, cb): return self._has("output_meter_left", cb)
    def add_output_meter_right_listener(self, cb): self._add("output_meter_right", cb)
    def remove_output_meter_right_listener(self, cb): self._remove("output_meter_right", cb)
    def output_meter_right_has_listener(self, cb): return self._has("output_meter_right", cb)


class MockScene(_ListenerMixin):
    def __init__(self, name=""):
        super().__init__()
        self.name = name

    def add_name_listener(self, cb): self._add("name", cb)
    def remove_name_listener(self, cb): self._remove("name", cb)
    def name_has_listener(self, cb): return self._has("name", cb)


class MockBeatsTime:
    def __init__(self, bars=1, beats=1):
        self.bars = bars
        self.beats = beats


class MockSongView(_ListenerMixin):
    def __init__(self, track, scene):
        super().__init__()
        self._selected_track = track
        self._selected_scene = scene

    @property
    def selected_track(self): return self._selected_track
    @selected_track.setter
    def selected_track(self, t): self._selected_track = t; self._fire("selected_track")

    @property
    def selected_scene(self): return self._selected_scene
    @selected_scene.setter
    def selected_scene(self, s): self._selected_scene = s; self._fire("selected_scene")

    def select_device(self, d): self._selected_track.view.selected_device = d
    def add_selected_track_listener(self, cb): self._add("selected_track", cb)
    def remove_selected_track_listener(self, cb): self._remove("selected_track", cb)
    def selected_track_has_listener(self, cb): return self._has("selected_track", cb)
    def add_selected_scene_listener(self, cb): self._add("selected_scene", cb)
    def remove_selected_scene_listener(self, cb): self._remove("selected_scene", cb)
    def selected_scene_has_listener(self, cb): return self._has("selected_scene", cb)


class MockSong(_ListenerMixin):
    def __init__(self):
        super().__init__()
        self.tracks = [
            MockTrack("Synthé Lead", color=0xFF5533, devices=[MockDevice("Analog"), MockDevice("Delay")]),
            MockTrack("Batterie", color=0x33CC66, is_midi=False, is_audio=True, devices=[MockDevice("Drum Buss")]),
        ]
        self.visible_tracks = list(self.tracks)
        self.return_tracks = [MockTrack("A-Reverb", color=0x4488FF, is_midi=False, is_return=True)]
        self.master_track = MockTrack("Main", color=0xCCCCCC, is_midi=False, is_master=True)
        self.scenes = [MockScene("Intro"), MockScene("Chorus")]
        self.view = MockSongView(self.tracks[0], self.scenes[0])
        self._is_playing = False
        self._record_mode = False
        self._session_record = False
        self._loop = False
        self._metronome = False
        self._tempo = 120.0
        self.signature_numerator = 4
        self.signature_denominator = 4
        self.beats_time = MockBeatsTime(1, 1)
        self.current_song_time = 0.0
        self.loop_start = 16.0
        self.can_undo = True
        self.undo_count = 0

    def jump_by(self, beats):
        self.current_song_time = max(0.0, self.current_song_time + float(beats))
        bar = int(self.current_song_time // 4.0) + 1
        beat = int(self.current_song_time % 4.0) + 1
        self.beats_time = MockBeatsTime(bar, beat)

    def undo(self):
        if self.can_undo:
            self.undo_count += 1

    @property
    def is_playing(self): return self._is_playing
    def start_playing(self): self._is_playing = True; self._fire("is_playing")
    def stop_playing(self): self._is_playing = False; self._fire("is_playing")
    @property
    def record_mode(self): return self._record_mode
    @record_mode.setter
    def record_mode(self, v): self._record_mode = bool(v); self._fire("record_mode")
    @property
    def session_record(self): return self._session_record
    @property
    def loop(self): return self._loop
    @loop.setter
    def loop(self, v): self._loop = bool(v); self._fire("loop")
    @property
    def metronome(self): return self._metronome
    @metronome.setter
    def metronome(self, v): self._metronome = bool(v); self._fire("metronome")
    @property
    def tempo(self): return self._tempo
    @tempo.setter
    def tempo(self, v): self._tempo = float(v); self._fire("tempo")
    def get_current_beats_song_time(self): return self.beats_time

    def add_is_playing_listener(self, cb): self._add("is_playing", cb)
    def remove_is_playing_listener(self, cb): self._remove("is_playing", cb)
    def is_playing_has_listener(self, cb): return self._has("is_playing", cb)
    def add_record_mode_listener(self, cb): self._add("record_mode", cb)
    def remove_record_mode_listener(self, cb): self._remove("record_mode", cb)
    def record_mode_has_listener(self, cb): return self._has("record_mode", cb)
    def add_session_record_listener(self, cb): self._add("session_record", cb)
    def remove_session_record_listener(self, cb): self._remove("session_record", cb)
    def session_record_has_listener(self, cb): return self._has("session_record", cb)
    def add_loop_listener(self, cb): self._add("loop", cb)
    def remove_loop_listener(self, cb): self._remove("loop", cb)
    def loop_has_listener(self, cb): return self._has("loop", cb)
    def add_metronome_listener(self, cb): self._add("metronome", cb)
    def remove_metronome_listener(self, cb): self._remove("metronome", cb)
    def metronome_has_listener(self, cb): return self._has("metronome", cb)
    def add_tempo_listener(self, cb): self._add("tempo", cb)
    def remove_tempo_listener(self, cb): self._remove("tempo", cb)
    def tempo_has_listener(self, cb): return self._has("tempo", cb)
    def add_signature_numerator_listener(self, cb): self._add("sig_n", cb)
    def remove_signature_numerator_listener(self, cb): self._remove("sig_n", cb)
    def signature_numerator_has_listener(self, cb): return self._has("sig_n", cb)
    def add_signature_denominator_listener(self, cb): self._add("sig_d", cb)
    def remove_signature_denominator_listener(self, cb): self._remove("sig_d", cb)
    def signature_denominator_has_listener(self, cb): return self._has("sig_d", cb)
    def add_tracks_listener(self, cb): self._add("tracks", cb)
    def remove_tracks_listener(self, cb): self._remove("tracks", cb)
    def tracks_has_listener(self, cb): return self._has("tracks", cb)
    def add_visible_tracks_listener(self, cb): self._add("visible_tracks", cb)
    def remove_visible_tracks_listener(self, cb): self._remove("visible_tracks", cb)
    def visible_tracks_has_listener(self, cb): return self._has("visible_tracks", cb)
    def add_return_tracks_listener(self, cb): self._add("return_tracks", cb)
    def remove_return_tracks_listener(self, cb): self._remove("return_tracks", cb)
    def return_tracks_has_listener(self, cb): return self._has("return_tracks", cb)


class MockCInstance:
    def __init__(self, song=None):
        self._song = song or MockSong()
        self.logs = []

    def song(self): return self._song
    def log_message(self, msg): self.logs.append(msg)
    def show_message(self, msg): pass
    def request_rebuild_midi_map(self): pass


class FakeClock:
    def __init__(self, t=100.0):
        self.now = t

    def __call__(self):
        return self.now

    def advance(self, dt):
        self.now += dt


class TestAbletonUdpBridge(unittest.TestCase):
    def test_parse_command_packet(self):
        self.assertEqual(parse_command_packet(b"cmd=step_track\nval=-1\n"), ("step_track", -1))
        self.assertEqual(parse_command_packet(b"cmd=play_toggle\n"), ("play_toggle", 0))
        self.assertIsNone(parse_command_packet(b"invalid"))

    def test_create_instance_suggests_no_midi_ports(self):
        cs = create_instance(MockCInstance())
        self.assertIsInstance(cs, SL88BridgeSurface)
        self.assertEqual(cs.suggest_input_port(), "")
        self.assertEqual(cs.suggest_output_port(), "")
        cs.disconnect()

    def test_udp_state_push_and_command_execution_end_to_end(self):
        # Bind ephemeral UDP port to act as Rust daemon receiver
        rust_rx = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        rust_rx.bind(("127.0.0.1", 0))
        rust_rx.settimeout(0.5)
        rust_port = rust_rx.getsockname()[1]

        # Pick an ephemeral command port for the bridge
        probe = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        probe.bind(("127.0.0.1", 0))
        cmd_port = probe.getsockname()[1]
        probe.close()

        song = MockSong()
        clock = FakeClock(100.0)
        bridge = SL88BridgeSurface(
            MockCInstance(song),
            rust_port=rust_port,
            cmd_port=cmd_port,
            clock_fn=clock,
            auto_launch=False,
        )

        try:
            # 1. Startup immediately pushes initial state snapshot
            pkt, _ = rust_rx.recvfrom(2048)
            text = pkt.decode("utf-8")
            self.assertIn("type=state", text)
            self.assertIn("track_name=Synthé Lead", text)
            self.assertIn("device_name=Analog", text)
            self.assertIn("song_time=0.0000", text)
            self.assertIn("scene_name=Intro", text)
            self.assertIn("clip_status=none", text)

            # 2. Send commands from fake Rust -> Ableton bridge
            cmd_tx = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            try:
                cmd_tx.sendto(b"cmd=step_track\nval=1\n", ("127.0.0.1", cmd_port))
                cmd_tx.sendto(b"cmd=play_toggle\n", ("127.0.0.1", cmd_port))
                cmd_tx.sendto(b"cmd=tempo_delta\nval=5\n", ("127.0.0.1", cmd_port))
                cmd_tx.sendto(b"cmd=scrub_bars\nval=2\n", ("127.0.0.1", cmd_port))
                cmd_tx.sendto(b"cmd=undo\n", ("127.0.0.1", cmd_port))
                clock.advance(0.1)
                bridge.update_display()

                self.assertEqual(song.current_song_time, 8.0)
                self.assertEqual(song.undo_count, 1)

                # Short click Encoder B with loop ON -> jump to loop_start, then 2nd click -> 0.0
                song.loop = True
                cmd_tx.sendto(b"cmd=jump_start\n", ("127.0.0.1", cmd_port))
                clock.advance(0.1)
                bridge.update_display()
                self.assertEqual(song.current_song_time, 16.0)

                cmd_tx.sendto(b"cmd=jump_start\n", ("127.0.0.1", cmd_port))
                clock.advance(0.1)
                bridge.update_display()
                self.assertEqual(song.current_song_time, 0.0)
            finally:
                cmd_tx.close()

            self.assertEqual(song.view.selected_track.name, "Batterie")
            self.assertTrue(song.is_playing)
            self.assertEqual(song.tempo, 125.0)

            # Drain latest pushed UDP packet and confirm Batterie + playing + 125.0
            latest = ""
            rust_rx.setblocking(False)
            while True:
                try:
                    data, _ = rust_rx.recvfrom(2048)
                    latest = data.decode("utf-8")
                except BlockingIOError:
                    break
            self.assertIn("track_name=Batterie", latest)
            self.assertIn("is_playing=1", latest)
            self.assertIn("tempo=125.0", latest)

            # 3. Disconnect sends type=bye and removes ALL Live listeners
            rust_rx.settimeout(0.5)
            bridge.disconnect()
            bye_pkt, _ = rust_rx.recvfrom(512)
            self.assertEqual(bye_pkt, b"type=bye\n")
            self.assertEqual(song.total_listeners(), 0)
            self.assertEqual(song.view.total_listeners(), 0)
        finally:
            bridge.disconnect()
            rust_rx.close()


if __name__ == "__main__":
    unittest.main()
