# SL mk2 × Ableton Live 12 — Notice Française

[English](../README.md) · **Français** · [Deutsch](README.de.md)

Intégration haute vitesse en mode **App (SL Link)** entre les claviers maîtres **Studiologic SL mk2** (**SL73 mk2**, **SL88 mk2**, **SL88 GT mk2**) et **Ableton Live 12** sous Windows — combinant un **moteur natif Rust** sans dépendance (`sl-mk2-ableton.exe`) et un **Remote Script Python ultra-léger** (`SL_mk2_Link`).

---

## Points forts

- **Moteur natif Rust (`~360 Ko`, zéro crate externe)** : pilote directement le port USB 3 du clavier (`winmm.dll`) avec un timer Windows 1 ms (`timeBeginPeriod(1)`). Rafraîchissement complet de l'écran 320×240 en **~50 ms**, changement de piste en **~15 ms** et reconnexion USB automatique.
- **Démarrage et fermeture 100 % automatiques** : ouvrir Ableton Live lance silencieusement `sl-mk2-ableton.exe` en arrière-plan (sans fenêtre console) ; fermer Ableton déconnecte proprement le clavier, libère le port MIDI 3 et ferme le moteur.
- **Écran couleur 320×240 temps réel** : couleur de piste, badges `M/S/R`, clip Session actif (`>`, `[REC]`, `..`), **VU-mètre stéréo L/R** avec crêtes maintenues, **pop-ups grand format** automatiques (Volume, Pan, Tempo, Undo) et **nom réel de la scène**.
- **Anneaux RGB intuitifs** : couleur de piste / orange (Mute), blanc neutre (Pan), bleu Solo uniquement quand Solo est actif, et **clignotement BPM calé sur le tempo** sur la Zone 4 (**rose sur le temps fort `1`**, **blanc sur les autres temps** de 10 % à 100 % quand le métronome est ON, éteint quand il est OFF).

---

## Installation rapide (Windows — en un clic)

1. Téléchargez **`SL_mk2_Ableton_Setup_26.12.29.exe`** depuis l'onglet [**Releases**](https://github.com/enzoenbrrr/SL-mk2-to-Ableton/releases) *(le mémo `CONTROLS.md` est disponible juste à côté)*.
2. Double-cliquez sur l'installateur puis appuyez sur **Entrée** *(tout s'installe automatiquement dans Ableton — vous pouvez supprimer le `.exe` ensuite, ou le relancer plus tard pour mettre à jour ou désinstaller)*.
3. **Redémarrez complètement Ableton Live 12**, puis ouvrez **Paramètres** (`Ctrl + ,`) → **Link, Tempo & MIDI** :
   - **Surface de contrôle** : `SL_mk2_Link`
   - **Entrée** : **`Aucun`** *(c'est Rust qui pilote directement le port USB 3 !)*
   - **Sortie** : **`Aucun`**
4. Dans **Ports d'entrée / Ports de sortie** :
   - **Entrée `SL`** : gardez **Piste** cochée *(pour jouer hors mode App)*.
   - **Entrée `SL (Port 3)`** : gardez **Piste** **cochée** *(indispensable : en mode App, le SL mk2 envoie les notes, pédales et sticks sur le Port 3 !)*, laissez **Sync** et **Téléc.** décochées.
   - **Sortie `SL (Port 3)`** : laissez toutes les cases **décochées**.
5. Sur votre **SL mk2**, appuyez sur **`APP`** → sélectionnez **`Ableton Live`**.

> **Aucun ZIP à extraire, ni Rust ni Python à installer !** Tout démarre et s'arrête désormais tout seul avec Ableton Live.

### Compiler depuis les sources *(optionnel)*

Prérequis sous Windows : [Rust (`msvc`)](https://rustup.rs/) + Visual Studio C++ Build Tools.

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

---

## 1. Molettes & Encodeurs (`A`, `B` et Zones `1–4`)

![Molettes et encodeurs SL mk2](../assets/knobs_fr.svg)

| Encodeur | Rotation | Clic | Appui long (> 1 s) | Anneau LED |
| :--- | :--- | :--- | :--- | :--- |
| **Molette A** *(natif)* | Volume audio USB du SL mk2 | Mute audio USB | — | Natif |
| **Molette B** | Déplace la tête de lecture **±1 mesure** | **Début de boucle** *(2ᵉ clic → `1.1`)* | **Annuler (`Undo`)** | **Blanc** si Ableton connecté |
| **Zone 1** | **Volume** de la piste | **Mute** | — | **Couleur piste** · **Orange** si Mutée |
| **Zone 2** | **Panoramique (`Pan`)** | Recentre (**`C`**) | — | **Blanc discret** au centre · **Blanc vif** décalé |
| **Zone 3** | **Device** précédent / suivant | **Solo** | — | **Bleu Solo** si Solo ON · **Blanc discret** si device *(éteinte sinon)* |
| **Zone 4** | **Tempo (`BPM`)** *(±1 BPM)* | **Métronome ON / OFF** | — | **ON** : clignote **Rose** (temps 1) + **Blanc** (autres temps) 10 %→100 % · **OFF** : **éteinte** |

---

## 2. Boutons sous les molettes (`1–4`)

![Boutons transport sous les molettes](../assets/transport_fr.svg)

| Bouton | Action dans Ableton | LED blanche |
| :--- | :--- | :--- |
| **Zone 1** (`⇄`) | Active / désactive la **Boucle (Loop)** | Allumée si Loop actif |
| **Zone 2** (`■`) | **Stop** | Allumée à l'arrêt |
| **Zone 3** (`▶`) | **Play / Stop** | Allumée en lecture |
| **Zone 4** (`●`) | Active / désactive l'**Enregistrement (Record)** | Allumée en enregistrement |

---

## 3. Écran, Boutons autour & Joystick

![Écran, boutons autour et Joystick](../assets/screen_fr.svg)

### Boutons autour de l'écran

| Bouton | Action | LED blanche |
| :--- | :--- | :--- |
| **APP** *(natif)* | Appui court : veille / retour mode App · Appui long : quitter l'app | Gérée par le clavier |
| **Global (`⚙`)** | **Métronome ON / OFF** *(synchronisé avec Zone 4)* | Allumée si métronome ON |
| **DAW (`☰`)** | *Libre* | Témoin de connexion Ableton |
| **Apply (`✓`)** | **Armer / Désarmer** la piste sélectionnée (`Arm`) | — |
| **Cancel (`✕`)** | **Mute** sur la piste sélectionnée | — |
| **Home (`⊞`)** | Force un **rafraîchissement complet** de l'écran et des LEDs | — |

### Joystick

| Mouvement | Action dans Ableton |
| :--- | :--- |
| **Gauche / Droite** *(ou **tourner**)* | Piste précédente / suivante *(pistes visibles → Retours → Main)* |
| **Haut / Bas** | Scène précédente / suivante |
| **Appui central** | **Armer / Désarmer** la piste sélectionnée (`Arm`) |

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
  1. Vérifiez que **Entrée** et **Sortie** de `SL_mk2_Link` dans Ableton sont bien sur **`Aucun`**.
  2. Décochez **Piste / Sync / Téléc.** sur **Sortie `SL (Port 3)`** *(gardez **Piste** coché sur **Entrée `SL (Port 3)`** pour jouer en mode App)*.
  3. Fermez *Numa Player* ou *SL Editor* s'ils sont ouverts.
- Si l'application **se coupe toute seule** sur le clavier au bout de quelques minutes :
  - Désactivez la **Suspension sélective USB** de Windows *(souvent masquée sur Windows 11)* :
    ```powershell
    powercfg /SETACVALUEINDEX SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0
    powercfg /SETDCVALUEINDEX SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0
    powercfg /SETACTIVE SCHEME_CURRENT
    ```
  - Dans le **Gestionnaire de périphériques → Contrôleurs de bus USB → Hub USB racine (USB 3.0) → Propriétés → Gestion de l'alimentation**, décochez *« Autoriser l'ordinateur à éteindre ce périphérique pour économiser l'énergie »*.
