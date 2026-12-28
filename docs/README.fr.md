# SL88 GT × Ableton Live 12 — Notice Française

[English](../README.md) · **Français** · [Deutsch](README.de.md)

Intégration haute vitesse en mode **App (SL Link)** entre le clavier maître **Studiologic SL88 GT mk2** et **Ableton Live 12** sous Windows — combinant un **moteur natif Rust** sans dépendance (`sl88-ableton.exe`) et un **Remote Script Python ultra-léger** (`SL88_GT_Link`).

![Schéma du panneau SL88 GT mk2 pour Ableton Live 12](../assets/sl88_gt_panel_fr.svg)

---

## Points forts

- **Moteur natif Rust (`~360 Ko`, zéro crate externe)** : pilote directement le port USB 3 du clavier (`winmm.dll`) avec un timer Windows 1 ms (`timeBeginPeriod(1)`). Rafraîchissement complet de l'écran 320×240 en **~50 ms**, changement de piste en **~15 ms** et reconnexion USB automatique.
- **Démarrage et fermeture 100 % automatiques** : ouvrir Ableton Live lance silencieusement `sl88-ableton.exe` en arrière-plan (sans aucune fenêtre console) ; fermer Ableton déconnecte proprement le clavier, libère le port MIDI 3 et ferme le moteur.
- **Écran couleur 320×240 temps réel** : couleur de piste, badges `M/S/R`, clip Session actif (`>`, `[REC]`, `..`), **VU-mètre stéréo L/R** avec crêtes maintenues, **pop-ups grand format** automatiques (Volume, Pan, Tempo, Undo) et **nom réel de la scène**.
- **Anneaux RGB intuitifs** : couleur de piste / orange (Mute), blanc neutre (Pan), bleu Solo uniquement quand Solo est actif, et **clignotement BPM calé sur le tempo** sur la Zone 4 (**rose sur le temps fort `1`**, **blanc sur les autres temps** de 10 % à 100 % quand le métronome est ON, éteint quand il est OFF).

---

## Installation rapide (Windows — sans installer Rust)

1. Téléchargez la dernière archive **`SL88_GT_Ableton_v0.2.0_Windows.zip`** depuis l'onglet [**Releases**](https://github.com/enzoenbrrr/sl88-gt-ableton/releases).
2. Décompressez le dossier puis double-cliquez sur **`install.bat`**.
3. **Redémarrez complètement Ableton Live 12**, puis ouvrez **Paramètres** (`Ctrl + ,`) → **Link, Tempo & MIDI** :
   - **Surface de contrôle** : `SL88_GT_Link`
   - **Entrée** : **`Aucun`** *(c'est Rust qui pilote directement le port USB 3 !)*
   - **Sortie** : **`Aucun`**
4. Dans **Ports d'entrée / Ports de sortie**, laissez toutes les cases **décochées** sur **`SL (Port 3)`** (gardez uniquement **Piste** cochée sur le port principal **`SL`** pour jouer).
5. Sur votre **SL88 GT mk2**, appuyez sur **`APP`** → sélectionnez **`Ableton Live`**.

> **Rien d'autre à lancer !** Tout démarre et s'arrête désormais tout seul avec Ableton Live.

### Compiler depuis les sources *(optionnel)*

Prérequis sous Windows : [Rust (`msvc`)](https://rustup.rs/) + Visual Studio C++ Build Tools.

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

---

## Référence des contrôles

### Code couleur des LEDs

| Couleur | Signification |
| :--- | :--- |
| 🎨 **Couleur de la piste** | **Zone 1** — Volume actif de la piste sélectionnée |
| 🟠 **Orange** | **Zone 1** — Piste **Mutée** *(Mute ON)* |
| ⚪ / ⬜ **Blanc discret → vif** | **Zone 2** — Pan centré (`C`) → décalé · **Zone 3** — Device présent *(Solo OFF)* · **Molette B** — Ableton connecté |
| 🔵 **Bleu Solo** | **Zone 3** — Piste en **Solo** *(Solo ON)* |
| 🩷 + ⬜ **Rose → Blanc** *(10 % → 100 %)* | **Zone 4** — **Métronome ON** *(Rose sur le temps fort `1`, Blanc sur les autres temps)* |
| ⚫ **Éteint** | **Zone 4** — **Métronome OFF** · **Zone 3** — Aucun device et Solo OFF |

### Transport — Boutons Zone (`1` à `4`)

| Bouton | Action dans Ableton | LED blanche |
| :--- | :--- | :--- |
| **Zone 1** (`⇄`) | Active / désactive la **Boucle (Loop)** | Allumée si Loop actif |
| **Zone 2** (`■`) | **Stop** | Allumée à l'arrêt |
| **Zone 3** (`▶`) | **Play / Stop** | Allumée en lecture |
| **Zone 4** (`●`) | Active / désactive l'**Enregistrement (Record)** | Allumée en enregistrement |

### Piste & Tempo — Encodeurs Zone (`1` à `4`)

| Encodeur | Rotation | Clic | LED RGB |
| :--- | :--- | :--- | :--- |
| **Zone 1** | **Volume** de la piste | **Mute** | **Couleur de la piste** · **Orange** si Mutée |
| **Zone 2** | **Panoramique (`Pan`)** | Recentre au milieu (**`C`**) | **Blanc discret** au centre · **Blanc vif** si décalé |
| **Zone 3** | **Device / plugin** précédent / suivant | **Solo** | **Bleu Solo** si Solo ON · **Blanc discret** si un device est présent *(éteinte sinon)* |
| **Zone 4** | **Tempo (`BPM`)** *(±1 BPM)* | **Métronome ON / OFF** | **ON** : clignote **Rose** (temps fort) puis **Blanc** (autres temps) 10 %→100 % · **OFF** : **éteinte** |

### Audio & Timeline — Molettes `A` et `B`

| Molette | Rotation | Clic court | Appui long (> 1 s) |
| :--- | :--- | :--- | :--- |
| **Molette A** *(natif clavier)* | Volume de la sortie audio USB du SL88 GT | Mute sortie audio USB | — |
| **Molette B** *(LED active si Ableton connecté)* | Déplace la **tête de lecture** mesure par mesure (`±1 mesure`) | Retour au **début de la boucle** *(ou `1.1` ; 2ᵉ clic → `1.1`)* | **Annuler (`Undo` / `Ctrl+Z`)** |

### Navigation — Joystick

| Mouvement | Action dans Ableton |
| :--- | :--- |
| **Gauche / Droite** *(ou **tourner** le joystick)* | Piste précédente / suivante *(pistes visibles → Retours → Main)* |
| **Haut / Bas** | Scène précédente / suivante |
| **Appui central** | **Armer / Désarmer** la piste sélectionnée (`Arm`) |

### Boutons autour de l'écran

| Bouton | Action | LED blanche |
| :--- | :--- | :--- |
| **APP** *(natif clavier)* | Appui court : veille / retour mode App · Appui long : quitter l'app | Gérée par le clavier |
| **Global (`⚙`)** | **Métronome ON / OFF** *(synchronisé avec Zone 4)* | Allumée si métronome ON |
| **DAW (`☰`)** | *Libre* | Témoin de connexion Ableton |
| **Apply (`✓`)** | **Armer / Désarmer** la piste sélectionnée (`Arm`) | — |
| **Cancel (`✕`)** | **Mute** sur la piste sélectionnée | — |
| **Home (`⊞`)** | Force un **rafraîchissement complet** de l'écran et des LEDs | — |

---

## Diagnostic rapide

- Lister les ports MIDI Windows détectés :
  ```powershell
  .\run.ps1 --list
  ```
- Afficher les échanges SysEx en direct *(fermez Ableton au préalable)* :
  ```powershell
  .\run.ps1 --verbose
  ```
- Si le port affiche **`[PORT OCCUPE]`** :
  1. Vérifiez que **Entrée** et **Sortie** de `SL88_GT_Link` dans Ableton sont bien sur **`Aucun`**.
  2. Décochez **Piste / Sync / Téléc.** sur `SL (Port 3)`.
  3. Fermez *Numa Player* ou *SL Editor* s'ils sont ouverts.
