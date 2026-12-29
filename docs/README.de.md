# SL mk2 × Ableton Live 12 — Deutsche Anleitung

[English](../README.md) · [Français](README.fr.md) · **Deutsch**

Ultraschnelle **SL Link App-Mode**-Integration zwischen **Studiologic SL mk2** MIDI-Controllern (**SL73 mk2**, **SL88 mk2**, **SL88 GT mk2**) und **Ableton Live 12** unter Windows — angetrieben von einer nativen **Rust-Engine** ohne externe Abhängigkeiten (`sl-mk2-ableton.exe`) und einem extrem schlanken **Ableton Remote Script** (`SL_mk2_Link`).

---

## Hauptfunktionen

- **Native Rust-Engine (`~360 KB`, null externe Crates)** — spricht USB-Port 3 des Keyboards direkt über `winmm.dll` mit einem 1-ms-Windows-Timer (`timeBeginPeriod(1)`) an: kompletter 320×240-Bildaufbau in **~50 ms**, Spurwechsel in **~15 ms**, automatische USB-Wiederverbindung.
- **100 % automatischer Start & Beendigung** — beim Öffnen von Ableton Live startet `sl-mk2-ableton.exe` lautlos im Hintergrund (ohne Konsolenfenster); beim Schließen von Ableton trennt sich die Engine sauber vom Keyboard, gibt MIDI-Port 3 frei und beendet sich selbst.
- **320×240-Farbdisplay in Echtzeit** — Spurfarbe, M/S/R-Anzeigen, aktiver Session-Clip (`>`, `[REC]`, `..`), **Stereo-L/R-VU-Meter** mit Peak-Hold, **große automatische Pop-ups** beim Drehen von Lautstärke / Panorama / Tempo oder Undo sowie echte **Szenennamen**.
- **Aussagekräftige RGB-Encoder-LEDs** — Spurfarbe / Orange (Mute), neutrales Weiß (Panorama), Solo-Blau nur bei aktivem Solo sowie **taktsynchrones BPM-Pulsieren** auf Zone 4 (**Pink auf Zählzeit `1`**, **Weiß auf den übrigen Zählzeiten** von 10 % bis 100 % bei aktiviertem Metronom, aus bei deaktiviertem Metronom).

---

## Schnellinstallation (Windows — Ein-Klick-Setup)

1. Laden Sie **`SL_mk2_Ableton_Setup_26.12.29.exe`** unter [**Releases**](https://github.com/enzoenbrrr/SL-mk2-to-Ableton/releases) herunter *(die Kurzreferenz `CONTROLS.md` liegt direkt daneben)*.
2. Starten Sie die `.exe` per Doppelklick und drücken Sie **Enter** *(alles wird automatisch in Ableton installiert — danach können Sie die Setup-Datei löschen oder später zum Aktualisieren / Deinstallieren erneut starten)*.
3. **Starten Sie Ableton Live 12 neu** und öffnen Sie **Einstellungen** (`Strg + ,`) → **Link, Tempo & MIDI**:
   - **Bedienoberfläche**: `SL_mk2_Link`
   - **Eingang**: **`Keine`** *(die Rust-Engine nutzt USB-Port 3 direkt!)*
   - **Ausgang**: **`Keine`**
4. Unter **MIDI-Ports**:
   - **Eingang `SL`**: **Track** aktiviert lassen *(für den normalen Keyboard-Modus)*.
   - **Eingang `SL (Port 3)`**: **Track** **aktiviert lassen** *(erforderlich — im App-Modus sendet das SL mk2 Noten, Pedale und Sticks über Port 3!)*, **Sync** & **Fernst.** deaktiviert lassen.
   - **Ausgang `SL (Port 3)`**: alle Häkchen **deaktiviert** lassen.
5. Drücken Sie auf dem **SL mk2** die Taste **`APP`** → wählen Sie **`Ableton Live`**.

> **Kein ZIP-Entpacken, kein Rust, kein Python nötig!** Die Rust-Engine startet und beendet sich ab sofort automatisch mit Ableton Live.

### Aus dem Quellcode kompilieren *(optional)*

Voraussetzungen unter Windows: [Rust (`msvc`)](https://rustup.rs/) + Visual Studio C++ Build Tools.

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

---

## 1. Drehregler & Encoder (`A`, `B` & Zones `1–4`)

![Drehregler und Encoder](../assets/knobs_de.svg)

| Encoder | Drehen | Klick | Halten (> 1 s) | LED-Ring |
| :--- | :--- | :--- | :--- | :--- |
| **Regler A** *(nativ)* | USB-Audio-Lautstärke des SL mk2 | USB-Audio stumm | — | Nativ |
| **Regler B** | Abspielposition **±1 Takt** | **Loop-Start** *(2. Klick → `1.1`)* | **Undo** (`Strg+Z`) | **Weiß** bei Live-Verbindung |
| **Zone 1** | **Lautstärke** der Spur | **Mute** | — | **Spurfarbe** · **Orange** bei Mute |
| **Zone 2** | **Panorama (`Pan`)** | Zurück zur Mitte (**`C`**) | — | **Dezent weiß** mittig · **Hellweiß** gepannt |
| **Zone 3** | Vorheriges / nächstes **Gerät** | **Solo** | — | **Solo-Blau** bei Solo AN · **Dezent weiß** bei Gerät *(sonst aus)* |
| **Zone 4** | **Tempo (`BPM`)** *(±1 BPM)* | **Metronom AN / AUS** | — | **AN**: **Pink** (Takt 1) + **Weiß** (übrige) 10 %→100 % · **AUS**: **aus** |

---

## 2. Transporttasten (`1–4`, unter den Reglern)

![Transporttasten](../assets/transport_de.svg)

| Taste | Aktion in Ableton Live | Weiße LED |
| :--- | :--- | :--- |
| **Zone 1** (`⇄`) | **Loop** ein- / ausschalten | Leuchtet bei aktivem Loop |
| **Zone 2** (`■`) | **Stopp** | Leuchtet im Stopp-Zustand |
| **Zone 3** (`▶`) | **Play / Stopp** | Leuchtet während der Wiedergabe |
| **Zone 4** (`●`) | **Aufnahme (Record)** ein- / ausschalten | Leuchtet während der Aufnahme |

---

## 3. Display, Tasten & Joystick

![Display, Tasten und Joystick](../assets/screen_de.svg)

### Tasten neben dem Display

| Taste | Aktion | Weiße LED |
| :--- | :--- | :--- |
| **APP** *(nativ)* | Kurz: Standby / zurück zur App · Lang: App verlassen | Vom Keyboard gesteuert |
| **Global (`⚙`)** | **Metronom AN / AUS** *(synchron mit Zone 4)* | Leuchtet bei aktivem Metronom |
| **DAW (`☰`)** | *Frei* | Verbindungsanzeige Ableton Live |
| **Apply (`✓`)** | Ausgewählte Spur **scharfschalten (`Arm`)** | — |
| **Cancel (`✕`)** | Ausgewählte Spur **stummschalten (`Mute`)** | — |
| **Home (`⊞`)** | Erzwingt ein **vollständiges Neuzeichnen** von Display & LEDs | — |

### Joystick

| Bewegung | Aktion in Ableton Live |
| :--- | :--- |
| **Links / Rechts** *(oder **drehen**)* | Vorherige / nächste **Spur** *(sichtbare Spuren → Returns → Main)* |
| **Hoch / Runter** | Vorherige / nächste **Szene** |
| **Zentral drücken** | Ausgewählte Spur **scharfschalten (`Arm`)** |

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
  1. Prüfen Sie, ob in Ableton bei `SL_mk2_Link` **Eingang** und **Ausgang** auf **`Keine`** stehen.
  2. Deaktivieren Sie **Track / Sync / Fernst.** bei **Ausgang `SL (Port 3)`** *(**Track** bei **Eingang `SL (Port 3)`** aktiviert lassen, damit Tasten im App-Modus spielen)*.
  3. Schließen Sie ggf. *Numa Player* oder *SL Editor*.
- Wenn der App-Modus auf dem Keyboard nach einigen Minuten von selbst beendet wird:
  - Deaktivieren Sie das **selektive USB-Energiesparen** von Windows *(unter Windows 11 oft ausgeblendet)*:
    ```powershell
    powercfg /SETACVALUEINDEX SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0
    powercfg /SETDCVALUEINDEX SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0
    powercfg /SETACTIVE SCHEME_CURRENT
    ```
  - Deaktivieren Sie im **Geräte-Manager → USB-Controller → USB-Root-Hub (USB 3.0) → Eigenschaften → Energieverwaltung** die Option *„Computer kann das Gerät ausschalten, um Energie zu sparen“*.
