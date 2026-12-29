# SL mk2 → Ableton Live 12 Controls Reference

**English** · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [← Back to README](README.md)

Complete guide to every **SL mk2** control in **App Mode (`Ableton Live`)**.

---

## 1. Rotary Encoders (`A`, `B` & Zones `1–4`)

![Rotary Encoders](assets/knobs.svg)

| Encoder | Turn | Click | Hold (> 1 s) | LED Ring |
| :--- | :--- | :--- | :--- | :--- |
| **Knob A** *(native)* | SL mk2 USB audio output volume | Mute USB audio | — | Native |
| **Knob B** | Scrub playhead **±1 bar** | Jump to **Loop start** *(2nd click → `1.1`)* | **Undo** (`Ctrl+Z`) | **White** when Live is connected |
| **Zone 1** | Selected track **Volume** | **Mute** | — | **Track color** · **Orange** when Muted |
| **Zone 2** | Selected track **Pan** | Reset to center (**`C`**) | — | **Dim White** at center · **Bright White** panned |
| **Zone 3** | Prev / Next **Device** | **Solo** | — | **Solo Blue** when Solo ON · **Dim White** if devices exist *(OFF otherwise)* |
| **Zone 4** | **Tempo (`BPM`)** *(±1 BPM)* | **Metronome ON / OFF** | — | **ON**: pulses **Pink** (beat 1) + **White** (other beats) 10%→100% · **OFF**: **off** |

---

## 2. Transport Buttons (`1–4`, under the encoders)

![Transport Buttons](assets/transport.svg)

| Button | Action in Ableton Live | White LED |
| :--- | :--- | :--- |
| **Zone 1** (`⇄`) | Toggle **Loop** | Lit when Loop is ON |
| **Zone 2** (`■`) | **Stop** | Lit when stopped |
| **Zone 3** (`▶`) | **Play / Stop** | Lit while playing |
| **Zone 4** (`●`) | Toggle **Record** | Lit while recording |

---

## 3. Display, Surrounding Buttons & Joystick

![Display, Buttons & Joystick](assets/screen.svg)

### Buttons around the Display

| Button | Action | White LED |
| :--- | :--- | :--- |
| **APP** *(native)* | Short press: standby / return to App · Long press: exit App | Keyboard-managed |
| **Global (`⚙`)** | **Metronome ON / OFF** *(synced with Zone 4)* | Lit when Metronome is ON |
| **DAW (`☰`)** | *Unassigned* | Ableton Live connection indicator |
| **Apply (`✓`)** | **Arm / Disarm** selected track | — |
| **Cancel (`✕`)** | **Mute** selected track | — |
| **Home (`⊞`)** | Force a **full redraw** of the screen and LEDs | — |

### Joystick

| Gesture | Action in Ableton Live |
| :--- | :--- |
| **Left / Right** *(or **twist**)* | Previous / Next **Track** *(visible tracks → Returns → Main)* |
| **Up / Down** | Previous / Next **Scene** |
| **Center Press** | **Arm / Disarm** selected track |

### 320 × 240 Color Display Features

- **Real-time Stereo L/R VU Meter** below the track name *(green → amber → red + peak-hold ticks)*.
- **Large Auto-Closing Pop-up** *(1.1 s)* when adjusting **Volume**, **Pan**, **Tempo**, or triggering **Undo / Jump Start**.
- **Active Clip & Scene Name**: displays the playing (`>`), recording (`[REC]`), or queued (`..`) Session clip, plus the **real scene name** in the bottom-right footer.
