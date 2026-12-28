# SL88 GT × Ableton Live 12 — Deutsche Anleitung

[English](../README.md) · [Français](README.fr.md) · **Deutsch**

Ultraschnelle **SL Link App-Mode**-Integration zwischen dem **Studiologic SL88 GT mk2** MIDI-Controller und **Ableton Live 12** unter Windows — angetrieben von einer nativen **Rust-Engine** ohne externe Abhängigkeiten (`sl88-ableton.exe`) und einem extrem schlanken **Ableton Remote Script** (`SL88_GT_Link`).

![SL88 GT mk2 Bedienfeld für Ableton Live 12](../assets/sl88_gt_panel_de.svg)

---

## Hauptfunktionen

- **Native Rust-Engine (`~360 KB`, null externe Crates)** — spricht USB-Port 3 des Keyboards direkt über `winmm.dll` mit einem 1-ms-Windows-Timer (`timeBeginPeriod(1)`) an: kompletter 320×240-Bildaufbau in **~50 ms**, Spurwechsel in **~15 ms**, automatische USB-Wiederverbindung.
- **100 % automatischer Start & Beendigung** — beim Öffnen von Ableton Live startet `sl88-ableton.exe` lautlos im Hintergrund (ohne Konsolenfenster); beim Schließen von Ableton trennt sich die Engine sauber vom Keyboard, gibt MIDI-Port 3 frei und beendet sich selbst.
- **320×240-Farbdisplay in Echtzeit** — Spurfarbe, M/S/R-Anzeigen, aktiver Session-Clip (`>`, `[REC]`, `..`), **Stereo-L/R-VU-Meter** mit Peak-Hold, **große automatische Pop-ups** beim Drehen von Lautstärke / Panorama / Tempo oder Undo sowie echte **Szenennamen**.
- **Aussagekräftige RGB-Encoder-LEDs** — Spurfarbe / Orange (Mute), neutrales Weiß (Panorama), Solo-Blau nur bei aktivem Solo sowie **taktsynchrones BPM-Pulsieren** auf Zone 4 (**Pink auf Zählzeit `1`**, **Weiß auf den übrigen Zählzeiten** von 10 % bis 100 % bei aktiviertem Metronom, aus bei deaktiviertem Metronom).

---

## Schnellinstallation (Windows — ohne Rust)

1. Laden Sie das neueste Archiv **`SL88_GT_Ableton_v0.2.0_Windows.zip`** unter [**Releases**](https://github.com/enzoenbrrr/sl88-gt-ableton/releases) herunter.
2. Entpacken Sie das Archiv und starten Sie **`install.bat`** per Doppelklick.
3. **Starten Sie Ableton Live 12 neu** und öffnen Sie **Einstellungen** (`Strg + ,`) → **Link, Tempo & MIDI**:
   - **Bedienoberfläche**: `SL88_GT_Link`
   - **Eingang**: **`Keine`** *(die Rust-Engine nutzt USB-Port 3 direkt!)*
   - **Ausgang**: **`Keine`**
4. Lassen Sie unter **MIDI-Ports** bei **`SL (Port 3)`** alle Häkchen **deaktiviert** (behalten Sie **Track** auf dem Hauptport **`SL`** zum Spielen aktiviert).
5. Drücken Sie auf dem **SL88 GT mk2** die Taste **`APP`** → wählen Sie **`Ableton Live`**.

> **Nichts weiter zu starten!** Die Rust-Engine startet und beendet sich ab sofort automatisch mit Ableton Live.

### Aus dem Quellcode kompilieren *(optional)*

Voraussetzungen unter Windows: [Rust (`msvc`)](https://rustup.rs/) + Visual Studio C++ Build Tools.

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

---

## Bedienelemente im Überblick

### Bedeutung der LED-Farben

| Farbe | Bedeutung |
| :--- | :--- |
| 🎨 **Spurfarbe** | **Zone 1** — Aktive Lautstärke der ausgewählten Spur |
| 🟠 **Orange** | **Zone 1** — Spur ist **stummgeschaltet** *(Mute AN)* |
| ⚪ / ⬜ **Dezent → Hellweiß** | **Zone 2** — Panorama mittig (`C`) → gepannt · **Zone 3** — Gerät vorhanden *(Solo AUS)* · **Regler B** — Ableton verbunden |
| 🔵 **Solo-Blau** | **Zone 3** — Spur ist auf **Solo** geschaltet *(Solo AN)* |
| 🩷 + ⬜ **Pink → Weiß** *(10 % → 100 %)* | **Zone 4** — **Metronom AN** *(Pink auf Zählzeit `1`, Weiß auf den übrigen Zählzeiten)* |
| ⚫ **Aus** | **Zone 4** — **Metronom AUS** · **Zone 3** — Kein Gerät und Solo AUS |

### Transport — Zone-Tasten (`1` bis `4`)

| Taste | Aktion in Ableton Live | Weiße LED |
| :--- | :--- | :--- |
| **Zone 1** (`⇄`) | **Loop** ein- / ausschalten | Leuchtet bei aktivem Loop |
| **Zone 2** (`■`) | **Stopp** | Leuchtet im Stopp-Zustand |
| **Zone 3** (`▶`) | **Play / Stopp** | Leuchtet während der Wiedergabe |
| **Zone 4** (`●`) | **Aufnahme (Record)** ein- / ausschalten | Leuchtet während der Aufnahme |

### Spur & Tempo — Zone-Encoder (`1` bis `4`)

| Encoder | Drehen | Drücken (Klick) | RGB-LED-Ring |
| :--- | :--- | :--- | :--- |
| **Zone 1** | **Lautstärke** der Spur | **Mute** | **Spurfarbe** · **Orange** bei Mute |
| **Zone 2** | **Panorama (`Pan`)** | Zurück zur Mitte (**`C`**) | **Dezent weiß** in der Mitte · **Hellweiß** wenn gepannt |
| **Zone 3** | Vorheriges / nächstes **Gerät / Plugin** | **Solo** | **Solo-Blau** bei Solo AN · **Dezent weiß** wenn ein Gerät vorhanden ist *(sonst aus)* |
| **Zone 4** | **Tempo (`BPM`)** *(±1 BPM)* | **Metronom AN / AUS** | **AN**: pulsiert **Pink** (Zählzeit 1) dann **Weiß** (übrige Zählzeiten) 10 %→100 % · **AUS**: **aus** |

### Audio & Timeline — Regler `A` & `B`

| Regler | Drehen | Kurzer Klick | Lang drücken (> 1 s) |
| :--- | :--- | :--- | :--- |
| **Regler A** *(Keyboard-nativ)* | USB-Audio-Ausgangslautstärke des SL88 GT | USB-Audio stummschalten | — |
| **Regler B** *(weiße LED bei Verbindung)* | **Abspielposition** taktweise bewegen (`±1 Takt`) | Sprung zum **Loop-Start** *(oder Takt `1.1`; 2. Klick → `1.1`)* | **Rückgängig (`Undo` / `Strg+Z`)** |

### Navigation — Joystick

| Bewegung | Aktion in Ableton Live |
| :--- | :--- |
| **Links / Rechts** *(oder **drehen**)* | Vorherige / nächste **Spur** *(sichtbare Spuren → Returns → Main)* |
| **Hoch / Runter** | Vorherige / nächste **Szene** |
| **Zentral drücken** | Ausgewählte Spur **scharfschalten (`Arm`)** |

### Tasten neben dem Display

| Taste | Aktion | Weiße LED |
| :--- | :--- | :--- |
| **APP** *(Keyboard-nativ)* | Kurz: Standby / zurück zur App · Lang: App verlassen | Vom Keyboard gesteuert |
| **Global (`⚙`)** | **Metronom AN / AUS** *(synchron mit Zone 4)* | Leuchtet bei aktivem Metronom |
| **DAW (`☰`)** | *Frei* | Verbindungsanzeige Ableton Live |
| **Apply (`✓`)** | Ausgewählte Spur **scharfschalten (`Arm`)** | — |
| **Cancel (`✕`)** | Ausgewählte Spur **stummschalten (`Mute`)** | — |
| **Home (`⊞`)** | Erzwingt ein **vollständiges Neuzeichnen** von Display & LEDs | — |

---

## Fehlerbehebung & Diagnose

- Erkannte Windows-MIDI-Ports auflisten:
  ```powershell
  .\run.ps1 --list
  ```
- SysEx-Datenverkehr live anzeigen *(Ableton vorher schließen)*:
  ```powershell
  .\run.ps1 --verbose
  ```
- Bei Meldung **`[PORT OCCUPE]`** (Port belegt):
  1. Prüfen Sie, ob in Ableton bei `SL88_GT_Link` **Eingang** und **Ausgang** auf **`Keine`** stehen.
  2. Deaktivieren Sie **Track / Sync / Fernst.** für `SL (Port 3)`.
  3. Schließen Sie ggf. *Numa Player* oder *SL Editor*.
