# SL88 GT × Ableton Live 12

**English** · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md)

High-speed **SL Link App Mode** integration between the **Studiologic SL88 GT mk2** MIDI controller and **Ableton Live 12** on Windows — powered by a zero-dependency **native Rust engine** (`sl88-ableton.exe`) and an ultra-thin **Ableton Live Remote Script** (`SL88_GT_Link`).

![SL88 GT mk2 Control Layout for Ableton Live 12](assets/sl88_gt_panel.svg)

---

## Highlights

- **Native Rust LCD & LED Engine (`~360 KB`, zero crates)** — talks directly to the keyboard's USB Port 3 (`winmm.dll`) with a 1 ms Windows timer (`timeBeginPeriod(1)`): full 320×240 redraw in **~50 ms**, track switch in **~15 ms**, automatic USB hot-plug reconnect.
- **100% Automatic Launch & Shutdown** — opening Ableton Live silently starts `sl88-ableton.exe` in the background (no console window); closing Ableton cleanly disconnects from the keyboard, releases MIDI Port 3, and exits.
- **Live 320×240 Color Display** — track color accent, M/S/R badges, active Session clip (`>`, `[REC]`, `..`), real-time **stereo L/R VU meter** with peak-hold ticks, **large auto-closing pop-ups** when turning Volume / Pan / Tempo or triggering Undo, and real **scene names**.
- **Meaningful RGB Encoder LEDs** — Track color / Orange (Mute), Neutral White (Pan), Solo Blue only when Solo is ON, and **phase-locked BPM pulse** on Zone 4 (**Pink on beat 1**, **White on beats 2..N**, pulsing 10%→100% when Metronome is ON, OFF when Metronome is OFF).

---

## Quick Installation (Windows — No Rust Required)

1. Download the latest **`SL88_GT_Ableton_v0.2.0_Windows.zip`** from [**Releases**](https://github.com/enzoenbrrr/sl88-gt-ableton/releases).
2. Extract the archive and double-click **`install.bat`**.
3. **Restart Ableton Live 12**, then open **Settings** (`Ctrl + ,`) → **Link, Tempo & MIDI**:
   - **Control Surface**: `SL88_GT_Link`
   - **Input**: **`None`** *(Rust owns USB Port 3 directly!)*
   - **Output**: **`None`**
4. Under **MIDI Ports**, leave all checkboxes **unchecked** on **`SL (Port 3)`** (keep **Track** enabled on your main **`SL`** port for playing keys).
5. On your **SL88 GT mk2**, press **`APP`** → select **`Ableton Live`**.

> **Nothing else to run!** Every time you launch or close Ableton Live, the Rust engine starts and stops automatically in the background.

---

## Build From Source

Requirements on Windows: [Rust toolchain (`msvc`)](https://rustup.rs/) + Visual Studio C++ Build Tools. No internet access or external Cargo crates are needed.

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

This compiles `sl88_bridge_rs` in `--release` mode and installs `SL88_GT_Link/*.py` + `sl88-ableton.exe` into `%USERPROFILE%\Documents\Ableton\User Library\Remote Scripts\SL88_GT_Link`.

---

## Controls Overview

| SL88 GT Control | Action in Ableton Live | LED Feedback |
| :--- | :--- | :--- |
| **Zone 1–4 Buttons** (`⇄ ■ ▶ ●`) | **Loop** / **Stop** / **Play-Stop** / **Record** | White LEDs synced to transport |
| **Zone 1 Encoder** | **Volume** · Click = **Mute** | **Track color** · **Orange** when Muted |
| **Zone 2 Encoder** | **Pan** · Click = Center (**`C`**) | **Dim White** at center · **Bright White** panned |
| **Zone 3 Encoder** | Prev / Next **Device** · Click = **Solo** | **Solo Blue** when Solo ON · **Dim White** if devices exist *(OFF otherwise)* |
| **Zone 4 Encoder** | **Tempo (BPM)** ±1 · Click = **Metronome ON/OFF** | **Pink** (beat 1) + **White** (other beats) pulsing 10%→100% when ON · **OFF** when Metronome OFF |
| **Knob A** *(keyboard native)* | SL88 GT USB audio output volume / mute | Native |
| **Knob B** *(far left)* | **Timeline ±1 bar** · Short click = **Loop start / `1.1`** · Long press (>1 s) = **Undo** | White LED ON when Ableton is connected |
| **Joystick** | `◀ ▶` or turn = **Tracks** · `▲ ▼` = **Scenes** · Press = **Arm** | — |
| **Global (`⚙`) / DAW (`☰`)** | `⚙` **Metronome ON/OFF** · `☰` *Free* | `⚙` Metronome · `☰` Ableton connected |
| **Apply (`✓`) / Cancel (`✕`) / Home (`⊞`)** | `✓` **Arm** · `✕` **Mute** · `⊞` **Force full LCD redraw** | — |

👉 Full visual reference & LED color guide: [**CONTROLS.md**](CONTROLS.md)

---

## Architecture

```text
SL88_GT_Ableton/
├── sl88_bridge_rs/              # Zero-dependency native Rust engine (WinMM SysEx + 1 ms timer)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs              # 1 ms event loop, USB reconnect, BPM pulse, VU ballistics, UDP bridge
│       ├── winmm_midi.rs        # Direct Win32 winmm.dll SysEx FFI + parent-PID auto-exit
│       ├── sl_protocol.rs       # Official Studiologic SL Link SysEx protocol encoder/decoder
│       ├── ableton_icon.rs      # 32×32 RGB565 Live app icon
│       ├── state.rs             # LiveState model & lightweight UDP parser
│       └── ui_renderer.rs       # Differential 320×240 LCD renderer, VU meter, pop-ups & LEDs
├── SL88_GT_Link/                # Ultra-thin Ableton Live 12 Python Remote Script (UDP only, no MIDI port)
│   ├── __init__.py
│   ├── config.py
│   ├── live_state.py
│   └── bridge_surface.py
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
- **Inspect live SysEx traffic** *(close Ableton or stop any auto-launched `sl88-ableton.exe` first)*:
  ```powershell
  .\run.ps1 --verbose
  ```
- **`[PORT OCCUPE]` / Port busy error:**
  1. Make sure **Input** and **Output** for `SL88_GT_Link` in Ableton Settings are set to **`None`**.
  2. Uncheck **Track / Sync / Remote** on `SL (Port 3)` in Ableton's MIDI Ports list.
  3. Close *Numa Player* or *SL Editor* if open.

---

## Disclaimer & License

- Built on the open [Studiologic SL Link](https://github.com/fatarsrl/sl-link) SysEx specification.
- Independent open-source community project — not affiliated with, endorsed by, or sponsored by Ableton AG or Studiologic / Fatar S.r.l. All trademarks and icons belong to their respective owners.
- Licensed under the [MIT License](LICENSE).
