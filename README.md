# SL mk2 × Ableton Live 12

**English** · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md)

High-speed **SL Link App Mode** integration between **Studiologic SL mk2** MIDI controllers (**SL73 mk2**, **SL88 mk2**, **SL88 GT mk2**) and **Ableton Live 12** on Windows — powered by a zero-dependency **native Rust engine** (`sl-mk2-ableton.exe`) and an ultra-thin **Ableton Live Remote Script** (`SL_mk2_Link`).

---

## Highlights

- **Native Rust LCD & LED Engine (`~360 KB`, zero crates)** — talks directly to the keyboard's USB Port 3 (`winmm.dll`) with a 1 ms Windows timer (`timeBeginPeriod(1)`): full 320×240 redraw in **~50 ms**, track switch in **~15 ms**, automatic USB hot-plug reconnect.
- **100% Automatic Launch & Shutdown** — opening Ableton Live silently starts `sl-mk2-ableton.exe` in the background (no console window); closing Ableton cleanly disconnects from the keyboard, releases MIDI Port 3, and exits.
- **Live 320×240 Color Display** — track color accent, M/S/R badges, active Session clip (`>`, `[REC]`, `..`), real-time **stereo L/R VU meter** with peak-hold ticks, **large auto-closing pop-ups** when turning Volume / Pan / Tempo or triggering Undo, and real **scene names**.
- **Meaningful RGB Encoder LEDs** — Track color / Orange (Mute), Neutral White (Pan), Solo Blue only when Solo is ON, and **phase-locked BPM pulse** on Zone 4 (**Pink on beat 1**, **White on beats 2..N**, pulsing 10%→100% when Metronome is ON, OFF when Metronome is OFF).

---

## Quick Installation (Windows — One-Click Setup)

1. Download **`SL_mk2_Ableton_Setup_26.12.29.exe`** from [**Releases**](https://github.com/enzoenbrrr/SL-mk2-to-Ableton/releases) *(optional: grab `CONTROLS.md` right next to it as a cheat sheet)*.
2. Double-click the setup file and press **Enter** *(it installs everything automatically into Ableton Live — you can delete the `.exe` right after, or run it again anytime to update or uninstall)*.
3. **Restart Ableton Live 12**, then open **Settings** (`Ctrl + ,`) → **Link, Tempo & MIDI**:
   - **Control Surface**: `SL_mk2_Link`
   - **Input**: **`None`** *(Rust owns USB Port 3 directly!)*
   - **Output**: **`None`**
4. Under **MIDI Ports**:
   - **Input `SL`**: keep **Track** checked *(for normal keyboard mode)*.
   - **Input `SL (Port 3)`**: keep **Track** **checked** *(required — in App Mode the SL mk2 routes keys, pedals & sticks to Port 3!)*, leave **Sync** & **Remote** unchecked.
   - **Output `SL (Port 3)`**: leave all checkboxes **unchecked**.
5. On your **SL mk2**, press **`APP`** → select **`Ableton Live`**.

> **No Rust, no Python, no ZIP extraction required!** Every time you launch or close Ableton Live, the Rust engine starts and stops automatically in the background.

---

## Build From Source

Requirements on Windows: [Rust toolchain (`msvc`)](https://rustup.rs/) + Visual Studio C++ Build Tools. No internet access or external Cargo crates are needed.

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

This compiles `sl_mk2_bridge_rs` in `--release` mode and installs `SL_mk2_Link/*.py` + `sl-mk2-ableton.exe` into `%USERPROFILE%\Documents\Ableton\User Library\Remote Scripts\SL_mk2_Link`.

---

## Controls Overview

### Rotary Encoders (`A`, `B` & Zones `1–4`)
![Rotary Encoders](assets/knobs.svg)

### Transport Buttons (`1–4`)
![Transport Buttons](assets/transport.svg)

### Display, Buttons & Joystick
![Display, Buttons & Joystick](assets/screen.svg)

👉 Full reference tables & LED color meanings: [**CONTROLS.md**](CONTROLS.md)

---

## Architecture

```text
SL-mk2-to-Ableton/
├── sl_mk2_bridge_rs/            # Zero-dependency native Rust engine (WinMM SysEx + 1 ms timer)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs              # 1 ms event loop, USB reconnect, BPM pulse, VU ballistics, UDP bridge
│       ├── winmm_midi.rs        # Direct Win32 winmm.dll SysEx FFI + parent-PID auto-exit
│       ├── sl_protocol.rs       # Official Studiologic SL Link SysEx protocol encoder/decoder
│       ├── ableton_icon.rs      # 32×32 RGB565 Live app icon
│       ├── state.rs             # LiveState model & lightweight UDP parser
│       └── ui_renderer.rs       # Differential 320×240 LCD renderer, VU meter, pop-ups & LEDs
├── SL_mk2_Link/                 # Ultra-thin Ableton Live 12 Python Remote Script (UDP only, no MIDI port)
│   ├── __init__.py
│   ├── config.py
│   ├── live_state.py
│   └── bridge_surface.py
├── installer_rs/                # Self-contained 1-click Windows installer/uninstaller (embeds engine + scripts)
├── assets/                      # Hardware-accurate SVG control schematics (EN / FR / DE)
├── docs/                        # Localized guides (Français / Deutsch)
├── tests/                       # Python UDP bridge unit tests
├── install.bat                  # One-click Windows installer
├── install.ps1                  # PowerShell installer (prebuilt release or build from source)
└── run.ps1                      # Optional manual console launcher for debugging
```

---

## Troubleshooting & Diagnostics

- **List Windows MIDI ports:**
  ```powershell
  .\run.ps1 --list
  ```
- **Inspect live SysEx traffic** *(close Ableton or stop any auto-launched `sl-mk2-ableton.exe` first)*:
  ```powershell
  .\run.ps1 --verbose
  ```
- **`[PORT OCCUPE]` / Port busy error:**
  1. Make sure **Input** and **Output** for `SL_mk2_Link` in Ableton Settings are set to **`None`**.
  2. Uncheck **Track / Sync / Remote** on **Output `SL (Port 3)`** (keep **Track** enabled on **Input `SL (Port 3)`** so keys play in App Mode).
  3. Close *Numa Player* or *SL Editor* if open.
- **App Mode randomly exits back to the keyboard home screen after a few minutes:**
  - Windows **USB Selective Suspend** can briefly sleep the keyboard's unused `SL AUDIO` USB interface and reset the MIDI connection. Disable it via:
    ```powershell
    powercfg /SETACVALUEINDEX SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0
    powercfg /SETDCVALUEINDEX SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0
    powercfg /SETACTIVE SCHEME_CURRENT
    ```
  - Also open **Device Manager → Universal Serial Bus controllers → USB Root Hub (USB 3.0) → Properties → Power Management** and uncheck *"Allow the computer to turn off this device to save power"*.

---

## Disclaimer & License

- Built on the open [Studiologic SL Link](https://github.com/fatarsrl/sl-link) SysEx specification.
- Independent open-source community project — not affiliated with, endorsed by, or sponsored by Ableton AG or Studiologic / Fatar S.r.l. All trademarks and icons belong to their respective owners.
- Licensed under the [MIT License](LICENSE).
