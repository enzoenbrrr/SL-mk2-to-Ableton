# SL88 GT → Ableton Live 12 Controls Reference

**English** · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [← Back to README](README.md)

Complete visual & quick-reference guide for **SL88 GT mk2** controls in **App Mode (`Ableton Live`)**.

---

## Panel Overview

![SL88 GT mk2 Panel Map](assets/sl88_gt_panel.svg)

<details>
<summary>Compact text layout (if SVG rendering is unavailable)</summary>

```text
  [A]  |  (1) Volume     (2) Pan        (3) Device     (4) Tempo       |  [APP]  ┌─────────────────────┐  [✓] Arm      (▲ Scene -)
  USB  |  Click: Mute    Click: Center  Click: Solo    Click: Metro    |  [ ⚙ ]  │  320×240 COLOR LCD  │  [✕] Mute    ◄  (●)  ► Tracks
 Audio |  🎨/🟠          ⚪/⬜          🔵/⚪          🩷+⬜ / ⚫      |  Metro  │  Stereo VU · Pop-up │  [⊞] Redraw   (▼ Scene +)
  [B]  |  [⇄] Loop       [■] Stop       [▶] Play       [●] Record      |  [ ☰ ]  └─────────────────────┘               Click: Arm
 Timel.|                                                               |  Live
```

</details>

### LED Color Meaning

| Color | Meaning |
| :--- | :--- |
| 🎨 **Track color** | **Zone 1** — Active volume on selected track |
| 🟠 **Orange** | **Zone 1** — Track is **Muted** |
| ⚪ / ⬜ **Dim → Bright White** | **Zone 2** — Pan centered (`C`) → panned · **Zone 3** — Device present *(Solo OFF)* · **Knob B** — Ableton connected |
| 🔵 **Solo Blue** | **Zone 3** — Track is **Soloed** *(Solo ON)* |
| 🩷 + ⬜ **Pink → White** *(10% → 100%)* | **Zone 4** — **Metronome ON** *(Pink on downbeat `1`, White on remaining beats)* |
| ⚫ **Off** | **Zone 4** — **Metronome OFF** · **Zone 3** — No devices and Solo OFF |

---

## Transport — Zone Buttons (`1` to `4`)

| Button | Action in Ableton Live | White LED |
| :--- | :--- | :--- |
| **Zone 1** (`⇄`) | Toggle **Loop** | Lit when Loop is ON |
| **Zone 2** (`■`) | **Stop** | Lit when stopped |
| **Zone 3** (`▶`) | **Play / Stop** | Lit while playing |
| **Zone 4** (`●`) | Toggle **Record** | Lit while recording |

---

## Track & Tempo — Zone Encoders (`1` to `4`)

| Encoder | Turn | Click | RGB LED Ring |
| :--- | :--- | :--- | :--- |
| **Zone 1** | Selected track **Volume** | **Mute** | **Track color** · **Orange** when Muted |
| **Zone 2** | Selected track **Pan** | Reset to center (**`C`**) | **Dim White** at center · **Bright White** when panned |
| **Zone 3** | Previous / Next **Device / plugin** | **Solo** | **Solo Blue** when Solo ON · **Dim White** if track has devices *(OFF otherwise)* |
| **Zone 4** | **Tempo (`BPM`)** *(±1 BPM)* | **Metronome ON / OFF** | **ON**: pulses **Pink** (downbeat) then **White** (other beats) 10%→100% · **OFF**: **off** |

---

## Audio & Timeline — Knobs `A` & `B`

| Knob | Turn | Short Click | Long Press (> 1 s) |
| :--- | :--- | :--- | :--- |
| **Knob A** *(keyboard native)* | SL88 GT USB audio output volume | Mute USB audio output | — |
| **Knob B** *(white LED lit when Live connected)* | Scrub **playhead** bar by bar (`±1 bar`) | Jump to **Loop start** *(or `1.1`; 2nd click → `1.1`)* | **Undo** (`Ctrl+Z`) |

---

## Navigation — Joystick

| Gesture | Action in Ableton Live |
| :--- | :--- |
| **Left / Right** *(or **twist** joystick)* | Previous / Next **Track** *(visible tracks → Returns → Main)* |
| **Up / Down** | Previous / Next **Scene** |
| **Center Press** | **Arm / Disarm** selected track |

---

## Display Buttons

| Button | Action | White LED |
| :--- | :--- | :--- |
| **APP** *(keyboard native)* | Short press: standby / return to App · Long press: exit App | Keyboard-managed |
| **Global (`⚙`)** | **Metronome ON / OFF** *(synced with Zone 4)* | Lit when Metronome is ON |
| **DAW (`☰`)** | *Unassigned* | Ableton Live connection indicator |
| **Apply (`✓`)** | **Arm / Disarm** selected track | — |
| **Cancel (`✕`)** | **Mute** selected track | — |
| **Home (`⊞`)** | Force a **full redraw** of the screen and LEDs | — |

---

## 320 × 240 Color Display Features

- **Real-time Stereo L/R VU Meter** below the track name *(green → amber → red + peak-hold ticks)*.
- **Large Auto-Closing Pop-up** *(1.1 s)* when adjusting **Volume**, **Pan**, **Tempo**, or triggering **Undo / Jump Start**, returning smoothly to the main screen without flicker.
- **Active Clip & Scene Name**: displays the playing (`>`), recording (`[REC]`), or queued (`..`) Session clip on the track, plus the **actual scene name** in the bottom-right footer.
