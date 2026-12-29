# -*- coding: utf-8 -*-
"""Configuration for the SL_mk2_Link Ableton Live 12 UDP Bridge."""

# Localhost UDP ports shared with the native Rust engine (sl-mk2-ableton.exe).
UDP_HOST = "127.0.0.1"
RUST_LISTEN_PORT = 11088   # Ableton -> Rust (Live state snapshots & ping/bye)
ABLETON_CMD_PORT = 11089   # Rust -> Ableton (Button & encoder commands)

# Auto-launch sl-mk2-ableton.exe silently (no console window) when Ableton starts
# and close it automatically when Ableton exits.
AUTO_LAUNCH_RUST = True
RUST_EXE_NAME = "sl-mk2-ableton.exe"
RUST_PACE_MS = 2
RUST_BYE_GRACE_SECS = 5

# Heartbeat & push throttling
HEARTBEAT_INTERVAL_SEC = 2.0
MIN_STATE_PUSH_INTERVAL_SEC = 0.015  # Max ~66 state pushes/sec during automation
MIN_METER_PUSH_INTERVAL_SEC = 0.040  # ~25 Hz stereo VU-meter updates to Rust

# Encoder control sensitivity
VOLUME_STEP_PER_TICK = 0.02
PAN_STEP_PER_TICK = 0.04
TEMPO_STEP_PER_TICK = 1.0

# Enable logging in Ableton's Log.txt
DEBUG_LOGGING = True

# Default accent color fallback for tracks without a bright color
DEFAULT_TRACK_COLOR = (0, 188, 212)
