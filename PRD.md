# HandFlow - Product Requirements Document (PRD)

> **Version:** 1.0.0
> **Date:** 2025-01-19
> **Auteur:** [Ton Nom]
> **Statut:** Draft → En développement
> **Licence:** MIT

---

## Table des Matières

1. [Vue d'ensemble](#1-vue-densemble)
2. [Problème & Opportunité](#2-problème--opportunité)
3. [Vision & Objectifs](#3-vision--objectifs)
4. [Utilisateurs Cibles](#4-utilisateurs-cibles)
5. [Scope MVP vs Full Product](#5-scope-mvp-vs-full-product)
6. [Spécifications Fonctionnelles](#6-spécifications-fonctionnelles)
7. [Spécifications Techniques](#7-spécifications-techniques)
8. [Architecture Système](#8-architecture-système)
9. [Modèle de Données](#9-modèle-de-données)
10. [Interface Utilisateur](#10-interface-utilisateur)
11. [Plan de Développement MVP](#11-plan-de-développement-mvp)
12. [Critères d'Acceptance MVP](#12-critères-dacceptance-mvp)
13. [Roadmap Post-MVP](#13-roadmap-post-mvp)
14. [Risques & Mitigations](#14-risques--mitigations)
15. [Métriques de Succès](#15-métriques-de-succès)
16. [Annexes](#16-annexes)

---

# 1. Vue d'ensemble

## 1.1 Résumé Exécutif

**HandFlow** est une application macOS native écrite en Rust qui permet de contrôler l'ordinateur (souris, clavier, applications) via des gestes de la main détectés par la webcam. L'application utilise des modèles de machine learning (MediaPipe Hand Landmarks via ONNX Runtime) pour détecter et suivre les mains en temps réel, puis traduit les gestes reconnus en actions système.

## 1.2 Elevator Pitch

> "HandFlow transforme ta webcam en contrôleur gestuel. Navigue dans tes présentations Keynote d'un simple geste de la main, contrôle ta souris sans la toucher, zoome et scroll naturellement. Open source, natif macOS, optimisé pour Apple Silicon."

## 1.3 Informations Clés

| Attribut | Valeur |
|----------|--------|
| **Plateforme** | macOS 13+ (Ventura et supérieur) |
| **Architecture** | Apple Silicon (M1/M2/M3/M4) - prioritaire, Intel supporté |
| **Langage** | Rust (100%) |
| **Licence** | MIT |
| **Repository** | github.com/[username]/handflow |
| **Statut** | MVP en développement |

---

# 2. Problème & Opportunité

## 2.1 Problèmes Identifiés

### Pour les Présentateurs
| Problème | Impact | Fréquence |
|----------|--------|-----------|
| Dépendance aux télécommandes/clickers | Batterie vide, oubli, perte | Élevée |
| Distance du clavier pendant présentation | Interruption du flow, perte d'attention audience | Élevée |
| Pointeur laser physique limité | Pas d'annotation, juste un point | Moyenne |
| Changement de slides maladroit | Image non professionnelle | Moyenne |

### Pour l'Usage Desktop
| Problème | Impact | Fréquence |
|----------|--------|-----------|
| RSI (Repetitive Strain Injury) | Douleurs, arrêts de travail | Moyenne |
| Mains occupées (cuisine, bricolage) | Impossibilité de contrôler l'ordi | Moyenne |
| Accessibilité motrice réduite | Exclusion numérique | Variable |
| Distance de l'écran (TV, projection) | Besoin de se déplacer | Occasionnelle |

## 2.2 Solutions Existantes & Limites

| Solution | Limites |
|----------|---------|
| **Télécommandes Keynote/Logitech** | Coût, batterie, objet supplémentaire à gérer |
| **Leap Motion** | Hardware dédié ($100+), drivers, discontinué |
| **Solutions Python (MediaPipe)** | Lent, consommation CPU élevée, pas natif macOS |
| **Kinect/RealSense** | Hardware volumineux, non portable, Windows-centric |
| **iOS Remote (Keynote)** | Besoin iPhone, Bluetooth, latence |

## 2.3 Opportunité

- **Aucune solution native macOS** performante et open source n'existe
- **Apple Silicon** offre une puissance ML inexploitée (Neural Engine)
- **Webcams HD** sont standard sur tous les Mac
- **Marché présentateurs** en croissance (remote work, conférences)
- **Communauté Rust** en expansion, besoin de projets vitrines

---

# 3. Vision & Objectifs

## 3.1 Vision Long Terme

> Faire de HandFlow **la référence open source** pour le contrôle gestuel sur macOS, avec une communauté active de contributeurs et un écosystème de plugins/gestes personnalisés.

## 3.2 Objectifs MVP (v0.1.0)

| ID | Objectif | Mesurable | Priorité |
|----|----------|-----------|----------|
| O1 | Détection main temps réel <30ms latence | Benchmark | P0 |
| O2 | Contrôle souris fluide et précis | Test utilisateur | P0 |
| O3 | 5 gestes de base fonctionnels | Checklist | P0 |
| O4 | Navigation Keynote (suivant/précédent) | Démo | P0 |
| O5 | Application stable (pas de crash 1h usage) | Test endurance | P0 |
| O6 | Installation simple (<5 min) | Timer | P1 |
| O7 | Consommation CPU <15% en usage normal | Moniteur | P1 |

## 3.3 Non-Objectifs MVP

- ❌ Support Windows/Linux
- ❌ Interface de configuration graphique complète
- ❌ Gestes personnalisables par l'utilisateur
- ❌ Support multi-écrans avancé
- ❌ Mode deux mains
- ❌ Annotations/dessin sur écran
- ❌ Support autres apps que Keynote (PowerPoint, etc.)

---

# 4. Utilisateurs Cibles

## 4.1 Personas

### Persona 1: Sophie - Conférencière Tech

| Attribut | Détail |
|----------|--------|
| **Âge** | 35 ans |
| **Profession** | Developer Advocate |
| **Équipement** | MacBook Pro M3, écran externe, webcam Logitech |
| **Contexte** | Donne 2-3 talks/mois, utilise Keynote |
| **Pain Points** | Oublie souvent sa télécommande, veut paraître "tech-savvy" |
| **Objectif** | Impressionner l'audience avec contrôle gestuel fluide |
| **Quote** | "Je veux que ma présentation soit aussi moderne que mon contenu" |

### Persona 2: Marc - Développeur Ergonomie

| Attribut | Détail |
|----------|--------|
| **Âge** | 42 ans |
| **Profession** | Senior Developer |
| **Équipement** | Mac Studio M2 Ultra, bureau debout |
| **Contexte** | Souffre de douleurs au poignet (RSI) |
| **Pain Points** | Doit limiter usage souris, cherche alternatives |
| **Objectif** | Alterner souris/gestes pour réduire fatigue |
| **Quote** | "Chaque heure sans souris, c'est du repos pour mon poignet" |

### Persona 3: Léa - Étudiante Maker

| Attribut | Détail |
|----------|--------|
| **Âge** | 23 ans |
| **Profession** | Étudiante design, projets DIY |
| **Équipement** | MacBook Air M2, webcam intégrée |
| **Contexte** | Suit des tutos YouTube en bricolant |
| **Pain Points** | Mains sales/occupées, ne peut pas toucher le clavier |
| **Objectif** | Pause/play vidéo, scroll recettes sans toucher l'écran |
| **Quote** | "Mes mains sont dans la peinture, pas sur le trackpad" |

## 4.2 User Stories MVP

### Critiques (Must Have)

```
US-001: En tant qu'utilisateur, je veux déplacer le curseur avec ma main
        pour naviguer sans souris.
        Critères: Mouvement fluide, latence <50ms, précision ±10px

US-002: En tant qu'utilisateur, je veux cliquer en pinçant pouce+index
        pour interagir avec les éléments.
        Critères: Détection fiable >95%, feedback visuel, pas de faux positifs

US-003: En tant qu'utilisateur, je veux faire défiler en levant 2 doigts
        pour naviguer dans les pages longues.
        Critères: Scroll proportionnel au mouvement, direction intuitive

US-004: En tant que présentateur, je veux passer au slide suivant avec swipe
        pour avancer dans ma présentation Keynote.
        Critères: Swipe droite→gauche = suivant, détection en <200ms

US-005: En tant qu'utilisateur, je veux activer/désactiver le tracking
        avec un raccourci clavier pour reprendre le contrôle classique.
        Critères: Cmd+Shift+H toggle, feedback visuel du statut

US-006: En tant qu'utilisateur, je veux une icône menubar
        pour voir le statut et accéder aux options.
        Critères: Icône template macOS, menu avec On/Off/Quit
```

### Importantes (Should Have)

```
US-007: En tant qu'utilisateur, je veux voir ma main détectée en overlay
        pour comprendre ce que l'app "voit".
        Critères: Fenêtre transparente, skeleton main, toggle on/off

US-008: En tant qu'utilisateur, je veux clic droit avec pouce+majeur
        pour accéder aux menus contextuels.
        Critères: Même fiabilité que clic gauche

US-009: En tant qu'utilisateur, je veux drag & drop en fermant le poing
        pour déplacer des fichiers/fenêtres.
        Critères: Grab = poing fermé, release = main ouverte

US-010: En tant que présentateur, je veux slide précédent avec swipe inverse
        pour revenir en arrière.
        Critères: Swipe gauche→droite = précédent
```

### Souhaitables (Nice to Have - Post MVP)

```
US-011: En tant qu'utilisateur, je veux zoomer avec geste pinch 2 mains
US-012: En tant qu'utilisateur, je veux un pointeur laser virtuel
US-013: En tant qu'utilisateur, je veux configurer mes propres gestes
US-014: En tant qu'utilisateur, je veux des profils par application
```

---

# 5. Scope MVP vs Full Product

## 5.1 Tableau de Scope

| Fonctionnalité | MVP v0.1 | v0.2 | v0.3 | v1.0 |
|----------------|:--------:|:----:|:----:|:----:|
| **Tracking & Souris** |
| Détection 1 main | ✅ | ✅ | ✅ | ✅ |
| Détection 2 mains | ❌ | ❌ | ✅ | ✅ |
| Mouvement curseur | ✅ | ✅ | ✅ | ✅ |
| Lissage One Euro | ✅ | ✅ | ✅ | ✅ |
| Calibration zone | ❌ | ✅ | ✅ | ✅ |
| **Gestes** |
| Point (index) | ✅ | ✅ | ✅ | ✅ |
| Pinch clic gauche | ✅ | ✅ | ✅ | ✅ |
| Pinch clic droit | ✅ | ✅ | ✅ | ✅ |
| Scroll 2 doigts | ✅ | ✅ | ✅ | ✅ |
| Swipe gauche/droite | ✅ | ✅ | ✅ | ✅ |
| Drag & Drop | ✅ | ✅ | ✅ | ✅ |
| Zoom pinch | ❌ | ❌ | ✅ | ✅ |
| Gestes custom | ❌ | ❌ | ❌ | ✅ |
| **Présentation** |
| Détection Keynote actif | ✅ | ✅ | ✅ | ✅ |
| Next/Previous slide | ✅ | ✅ | ✅ | ✅ |
| Start/Stop présentation | ❌ | ✅ | ✅ | ✅ |
| Pointeur laser | ❌ | ❌ | ✅ | ✅ |
| Annotations | ❌ | ❌ | ❌ | ✅ |
| Support PowerPoint | ❌ | ❌ | ✅ | ✅ |
| **Interface** |
| Menubar icon | ✅ | ✅ | ✅ | ✅ |
| Menu basique | ✅ | ✅ | ✅ | ✅ |
| Overlay debug | ✅ | ✅ | ✅ | ✅ |
| Settings window | ❌ | ✅ | ✅ | ✅ |
| Gesture editor | ❌ | ❌ | ❌ | ✅ |
| **Système** |
| Global hotkey toggle | ✅ | ✅ | ✅ | ✅ |
| Config fichier TOML | ✅ | ✅ | ✅ | ✅ |
| Multi-caméra select | ❌ | ✅ | ✅ | ✅ |
| Auto-start login | ❌ | ✅ | ✅ | ✅ |
| Updates check | ❌ | ❌ | ✅ | ✅ |

## 5.2 Définition du MVP

### Ce que le MVP FAIT

1. **Démarre** depuis le terminal ou en double-cliquant l'app
2. **Affiche** une icône dans la menubar macOS
3. **Capture** le flux vidéo de la webcam par défaut
4. **Détecte** une main et ses 21 landmarks en temps réel
5. **Déplace** le curseur selon la position de l'index
6. **Reconnaît** 6 gestes : point, pinch index, pinch majeur, scroll, swipe L/R, grab/release
7. **Exécute** les actions : move, click L/R, scroll, slide next/prev, drag
8. **Bascule** on/off avec Cmd+Shift+H
9. **Affiche** un overlay optionnel montrant la main détectée
10. **Charge** la config depuis `~/.config/handflow/config.toml`

### Ce que le MVP ne fait PAS

- Pas de fenêtre de configuration GUI
- Pas de sélection de caméra (utilise la défaut)
- Pas de support 2 mains simultanées
- Pas de zoom pinch
- Pas de pointeur laser
- Pas de gestes personnalisables
- Pas de profils par application
- Pas d'auto-update
- Pas de onboarding/tutorial

---

# 6. Spécifications Fonctionnelles

## 6.1 Détection et Tracking de la Main

### 6.1.1 Pipeline de Détection

```
┌─────────────┐    ┌─────────────┐    ┌─────────────┐    ┌─────────────┐
│   Webcam    │───►│    Palm     │───►│    Hand     │───►│  Landmarks  │
│   Frame     │    │  Detection  │    │  Landmark   │    │   Output    │
│  (720p)     │    │   (ONNX)    │    │   (ONNX)    │    │  (21 pts)   │
└─────────────┘    └─────────────┘    └─────────────┘    └─────────────┘
      │                  │                  │                  │
      │            192x192 crop       224x224 crop        x,y,z × 21
      │                  │                  │                  │
      ▼                  ▼                  ▼                  ▼
   ~33ms              ~5ms               ~8ms              ~2ms

   Total latence cible: <20ms sur M4 Pro
```

### 6.1.2 Landmarks de la Main

```
Numérotation MediaPipe:

         8    12   16   20        DOIGTS:
         │    │    │    │         0: Poignet
         7    11   15   19        1-4: Pouce
         │    │    │    │         5-8: Index
    4    6    10   14   18        9-12: Majeur
    │    │    │    │    │         13-16: Annulaire
    3    5    9    13   17        17-20: Auriculaire
    │    │    │    │    │
    2    │    │    │    │         TIPS (bouts): 4, 8, 12, 16, 20
    │    │    │    │    │         PIPs (2e phal): 3, 7, 11, 15, 19
    1────┴────┴────┴────┘         MCPs (base): 2, 6, 10, 14, 18
    │
    0 (WRIST)
```

### 6.1.3 Spécifications de Performance

| Métrique | Cible MVP | Acceptable | Inacceptable |
|----------|-----------|------------|--------------|
| FPS détection | ≥30 | 25-30 | <25 |
| Latence totale | <30ms | 30-50ms | >50ms |
| CPU usage | <15% | 15-25% | >25% |
| RAM usage | <200MB | 200-300MB | >300MB |
| Précision détection | >95% | 90-95% | <90% |
| Faux positifs gestes | <2% | 2-5% | >5% |

## 6.2 Gestes Reconnus (MVP)

### 6.2.1 Tableau des Gestes

| Geste | Trigger | Action Desktop | Action Présentation | Cooldown |
|-------|---------|----------------|---------------------|----------|
| **Point** | Index levé, autres pliés | Déplacer curseur | Déplacer curseur | - |
| **Pinch Index** | Distance pouce-index < 5% | Clic gauche | Clic gauche | 300ms |
| **Pinch Majeur** | Distance pouce-majeur < 5% | Clic droit | - | 300ms |
| **Scroll** | Index + Majeur levés + mouvement Y | Scroll page | - | - |
| **Swipe Left** | Main balaye vers gauche, vélocité > seuil | - | Slide suivant | 500ms |
| **Swipe Right** | Main balaye vers droite, vélocité > seuil | - | Slide précédent | 500ms |
| **Grab** | Poing fermé (tous doigts pliés) | Début drag | - | - |
| **Release** | Main ouverte après Grab | Fin drag (drop) | - | 200ms |

### 6.2.2 Détail des Algorithmes de Détection

#### Point (Pointage Index)

```
CONDITION: is_pointing(landmarks) → bool

index_extended = landmarks[8].y < landmarks[6].y  // Index tip au-dessus PIP
middle_folded = landmarks[12].y > landmarks[10].y // Majeur tip en-dessous PIP
ring_folded = landmarks[16].y > landmarks[14].y
pinky_folded = landmarks[20].y > landmarks[18].y

RETURN: index_extended AND middle_folded AND ring_folded AND pinky_folded
```

#### Pinch (Pincement)

```
CONDITION: is_pinching(landmarks, finger) → bool

thumb_tip = landmarks[4]
finger_tip = landmarks[8|12|16|20]  // selon finger

distance = sqrt((thumb_tip.x - finger_tip.x)² + (thumb_tip.y - finger_tip.y)²)

RETURN: distance < PINCH_THRESHOLD (0.05 normalized)
```

#### Swipe (Balayage)

```
CONDITION: detect_swipe(history[]) → SwipeDirection | None

// Historique des positions du poignet sur 10 frames
positions = history.map(h => h.landmarks[0])  // wrist positions

// Calcul vélocité moyenne X
velocity_x = (positions[-1].x - positions[0].x) / (10 frames * frame_time)

IF velocity_x > SWIPE_VELOCITY_THRESHOLD (0.5):
    RETURN SwipeDirection::Left  // Main va vers la gauche = slide suivant
ELSE IF velocity_x < -SWIPE_VELOCITY_THRESHOLD:
    RETURN SwipeDirection::Right
ELSE:
    RETURN None
```

#### Grab (Poing fermé)

```
CONDITION: is_grabbing(landmarks) → bool

// Tous les doigts sont pliés (tips en-dessous des MCPs)
all_folded = true
FOR finger IN [Index, Middle, Ring, Pinky]:
    tip = landmarks[finger.tip_idx]
    mcp = landmarks[finger.mcp_idx]
    IF tip.y < mcp.y:  // tip au-dessus = pas plié
        all_folded = false

// Pouce replié vers la paume
thumb_folded = landmarks[4].x > landmarks[3].x  // pour main droite

RETURN: all_folded AND thumb_folded
```

## 6.3 Modes d'Opération

### 6.3.1 Mode Desktop (défaut)

| Comportement | Détail |
|--------------|--------|
| Activation | Mode par défaut au lancement |
| Curseur | Contrôlé par position index (landmark 8) |
| Zone active | Écran principal entier |
| Mapping | Linéaire avec accélération configurable |
| Dead zone | 2% au centre (évite micro-mouvements) |

### 6.3.2 Mode Présentation

| Comportement | Détail |
|--------------|--------|
| Activation | Automatique quand Keynote est au premier plan ET en mode présentation |
| Curseur | Même comportement que desktop |
| Swipes | Activés pour navigation slides |
| Sensibilité | Réduite (moins de mouvements accidentels) |
| Désactivation | Retour auto quand Keynote perd le focus |

### 6.3.3 Mode Pause

| Comportement | Détail |
|--------------|--------|
| Activation | Raccourci Cmd+Shift+H ou via menu |
| Visuel | Icône menubar grisée |
| Caméra | Continue de tourner (reprise instantanée) |
| CPU | Réduit (~5%) |

## 6.4 Interface Utilisateur (MVP)

### 6.4.1 Menubar Icon

```
┌──────────────────────────────────┐
│  [🖐️] HandFlow                   │  ← Icône template macOS
├──────────────────────────────────┤
│  ✓ Tracking actif                │  ← Statut avec checkmark
│  ──────────────────────────────  │
│    Mode: Desktop                 │  ← Mode actuel
│    Main: Détectée ✓              │  ← Statut détection
│  ──────────────────────────────  │
│    Afficher overlay         ⌘O  │  ← Toggle overlay
│    Pause                    ⌘⇧H  │  ← Toggle tracking
│  ──────────────────────────────  │
│    Préférences...           ⌘,  │  ← Ouvre config (v0.2)
│    À propos                      │
│  ──────────────────────────────  │
│    Quitter                  ⌘Q  │
└──────────────────────────────────┘
```

### 6.4.2 Overlay Debug

```
┌─────────────────────────────────────────┐
│                                         │
│         ╭─────╮                         │
│        ╱       ╲                        │
│       │  ●   ●  │    ← Preview caméra  │
│       │    ◡    │       (optionnel)     │
│        ╲       ╱                        │
│         ╰─────╯                         │
│                                         │
│      ┌───┬───┬───┬───┐                 │
│      │ ● │ ● │ ● │ ● │  ← Skeleton     │
│      ├───┼───┼───┼───┤     main avec   │
│      │   │   │   │   │     landmarks   │
│      ├───┤   │   │   │                 │
│      │   │   │   │   │                 │
│      └───┴───┴───┴───┘                 │
│                                         │
│  Geste: Pinch Index  │ FPS: 32        │
│  Mode: Desktop       │ Latence: 18ms  │
└─────────────────────────────────────────┘

Position: Coin inférieur droit
Taille: 320×240 (configurable)
Opacité: 80%
Comportement: Click-through (ne capture pas les clics)
```

## 6.5 Configuration

### 6.5.1 Fichier de Configuration

**Emplacement:** `~/.config/handflow/config.toml`

```toml
# HandFlow Configuration
# Version: 1

[general]
# Langue de l'interface (fr, en)
language = "fr"

[tracking]
# Confiance minimale pour détecter une main (0.0-1.0)
detection_confidence = 0.7

# Confiance minimale pour suivre une main (0.0-1.0)
tracking_confidence = 0.5

# Main préférée (left, right, any)
preferred_hand = "any"

[smoothing]
# Activer le lissage One Euro Filter
enabled = true

# Fréquence de coupure minimale (stabilité au repos)
# Plus bas = plus stable mais plus de latence
min_cutoff = 1.0

# Coefficient de vitesse (réactivité en mouvement)
# Plus haut = plus réactif aux mouvements rapides
beta = 0.007

# Fréquence de coupure pour la dérivée
d_cutoff = 1.0

[gestures]
# Seuil de distance pour pinch (0.0-1.0 normalisé)
pinch_threshold = 0.05

# Seuil de vélocité pour swipe (unité/seconde)
swipe_velocity = 0.5

# Durée minimale pour confirmer un geste (ms)
hold_duration = 100

# Cooldown entre deux gestes identiques (ms)
cooldown = 300

[cursor]
# Vitesse du curseur (multiplicateur)
speed = 1.0

# Accélération (1.0 = linéaire, >1 = accéléré)
acceleration = 1.5

# Zone morte au centre (0.0-0.1)
dead_zone = 0.02

[modes]
# Mode par défaut au lancement (desktop, presentation)
default = "desktop"

# Basculer automatiquement en mode présentation quand Keynote est actif
auto_switch = true

[overlay]
# Afficher l'overlay au démarrage
enabled = false

# Afficher le squelette de la main
show_skeleton = true

# Afficher le nom du geste détecté
show_gesture = true

# Afficher les stats (FPS, latence)
show_stats = true

# Opacité de l'overlay (0.0-1.0)
opacity = 0.8

# Position (top_left, top_right, bottom_left, bottom_right)
position = "bottom_right"

# Taille en pixels (largeur, hauteur)
size = [320, 240]

[shortcuts]
# Toggle tracking on/off
toggle = "cmd+shift+h"

# Toggle overlay
overlay = "cmd+shift+o"

# Basculer entre modes
switch_mode = "cmd+shift+m"
```

### 6.5.2 Valeurs par Défaut

Si le fichier n'existe pas, il est créé avec les valeurs par défaut ci-dessus au premier lancement.

---

# 7. Spécifications Techniques

## 7.1 Stack Technologique

| Composant | Technologie | Version | Justification |
|-----------|-------------|---------|---------------|
| **Langage** | Rust | 1.75+ | Performance, sécurité mémoire, écosystème macOS |
| **Runtime ML** | ONNX Runtime | 2.0 | Support CoreML/Metal, modèles MediaPipe |
| **Capture vidéo** | nokhwa | 0.10 | AVFoundation natif, multi-caméra |
| **Contrôle souris** | enigo | 0.2 | Cross-platform, API simple |
| **Contrôle clavier** | rdev | 0.5 | Écoute globale, events système |
| **UI Framework** | egui/eframe | 0.27 | Pure Rust, GPU-accelerated |
| **Menubar** | tray-icon + muda | 0.14/0.13 | API native macOS |
| **Hotkeys globaux** | global-hotkey | 0.5 | Raccourcis système |
| **Sérialisation** | serde + toml | 1.0/0.8 | Config TOML |
| **Async** | tokio | 1.35 | Channels, timers |
| **Logging** | tracing | 0.1 | Structured logging |
| **macOS APIs** | cocoa, objc, core-* | Latest | Bindings natifs |

## 7.2 Dépendances Cargo.toml

```toml
[package]
name = "handflow"
version = "0.1.0"
edition = "2021"
authors = ["HandFlow Contributors"]
description = "Hand gesture control for macOS"
license = "MIT"
repository = "https://github.com/[username]/handflow"
readme = "README.md"
keywords = ["gesture", "hand-tracking", "macos", "accessibility"]
categories = ["multimedia", "accessibility"]

[dependencies]
# Async runtime
tokio = { version = "1.35", features = ["rt-multi-thread", "sync", "time", "macros"] }

# ML Inference - ONNX avec CoreML pour Apple Silicon
ort = { version = "2.0", features = ["coreml"] }
ndarray = "0.15"

# Camera capture - AVFoundation natif
nokhwa = { version = "0.10", features = ["input-avfoundation"] }

# Image processing
image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }

# Mouse & Keyboard control
enigo = "0.2"
rdev = "0.5"

# GUI - egui pour overlay et future settings window
eframe = { version = "0.27", features = ["persistence"] }
egui = "0.27"

# macOS native APIs
cocoa = "0.25"
objc = "0.2"
core-foundation = "0.9"
core-graphics = "0.23"

# System tray / Menubar
tray-icon = "0.14"
muda = "0.13"

# Global hotkeys
global-hotkey = "0.5"

# Configuration
serde = { version = "1.0", features = ["derive"] }
toml = "0.8"
directories = "5.0"

# Error handling & utilities
anyhow = "1.0"
thiserror = "1.0"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
parking_lot = "0.12"
crossbeam-channel = "0.5"
once_cell = "1.19"

[build-dependencies]
cc = "1.0"

[profile.dev]
opt-level = 1  # Optimisation légère même en dev pour ML

[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true
```

## 7.3 Modèles ML

### 7.3.1 Modèles Requis

| Modèle | Source | Taille | Input | Output |
|--------|--------|--------|-------|--------|
| **Palm Detection** | MediaPipe → ONNX | ~1.2 MB | 192×192×3 RGB | Bounding boxes + scores |
| **Hand Landmark** | MediaPipe → ONNX | ~2.5 MB | 224×224×3 RGB | 21 landmarks × (x,y,z) |

### 7.3.2 Source des Modèles

Les modèles pré-convertis sont disponibles sur :
- https://github.com/PINTO0309/PINTO_model_zoo
- Conversion manuelle via `tf2onnx` si nécessaire

### 7.3.3 Optimisation CoreML

```rust
// Configuration ONNX Runtime pour Apple Silicon
let session = Session::builder()?
    .with_execution_providers([
        CoreMLExecutionProvider::default()
            .with_subgraphs()      // Optimiser sous-graphes
            .with_ane_only()       // Préférer Neural Engine
            .build()
    ])?
    .with_optimization_level(GraphOptimizationLevel::Level3)?
    .commit_from_file(model_path)?;
```

## 7.4 Permissions macOS

### 7.4.1 Entitlements (Info.plist)

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <!-- Identité app -->
    <key>CFBundleIdentifier</key>
    <string>com.handflow.app</string>
    <key>CFBundleName</key>
    <string>HandFlow</string>
    <key>CFBundleVersion</key>
    <string>0.1.0</string>

    <!-- Permissions -->
    <key>NSCameraUsageDescription</key>
    <string>HandFlow utilise la caméra pour détecter les gestes de votre main.</string>

    <key>NSAppleEventsUsageDescription</key>
    <string>HandFlow utilise AppleScript pour contrôler Keynote.</string>

    <!-- App type -->
    <key>LSUIElement</key>
    <true/>  <!-- App menubar sans icône Dock -->

    <!-- Background execution -->
    <key>NSSupportsAutomaticTermination</key>
    <false/>
</dict>
</plist>
```

### 7.4.2 Permissions Système Requises

| Permission | Chemin Préférences | Raison |
|------------|-------------------|--------|
| **Caméra** | Confidentialité → Caméra | Capture vidéo webcam |
| **Accessibilité** | Confidentialité → Accessibilité | Contrôle souris/clavier global |
| **Automation** | Confidentialité → Automatisation → Keynote | AppleScript pour slides |

### 7.4.3 Gestion des Permissions au Runtime

```rust
// Vérification permission caméra
pub fn check_camera_permission() -> PermissionStatus {
    // AVFoundation vérifie automatiquement
    // L'app demandera la permission au premier accès
}

// Vérification permission accessibilité
pub fn check_accessibility_permission() -> bool {
    use core_graphics::access::*;

    // Vérifie si l'app est dans la liste Accessibilité
    let trusted = ax_is_process_trusted_with_options(/* prompt: */ true);
    trusted
}
```

---

# 8. Architecture Système

## 8.1 Vue d'Ensemble

```
┌────────────────────────────────────────────────────────────────────────────────┐
│                              HANDFLOW ARCHITECTURE                              │
├────────────────────────────────────────────────────────────────────────────────┤
│                                                                                │
│                              ┌─────────────────┐                               │
│                              │    MAIN THREAD  │                               │
│                              │    (Tokio RT)   │                               │
│                              └────────┬────────┘                               │
│                                       │                                        │
│              ┌────────────────────────┼────────────────────────┐               │
│              │                        │                        │               │
│              ▼                        ▼                        ▼               │
│  ┌───────────────────┐   ┌───────────────────┐   ┌───────────────────┐        │
│  │   CAMERA THREAD   │   │  DETECTOR THREAD  │   │    UI THREAD      │        │
│  │                   │   │                   │   │                   │        │
│  │  ┌─────────────┐  │   │  ┌─────────────┐  │   │  ┌─────────────┐  │        │
│  │  │ AVFoundation│  │   │  │    ONNX     │  │   │  │   Menubar   │  │        │
│  │  │   Capture   │──┼──►│  │   Runtime   │  │   │  │    Tray     │  │        │
│  │  └─────────────┘  │   │  │  (CoreML)   │  │   │  └─────────────┘  │        │
│  │         │         │   │  └──────┬──────┘  │   │         │         │        │
│  │         ▼         │   │         │         │   │         ▼         │        │
│  │  ┌─────────────┐  │   │         ▼         │   │  ┌─────────────┐  │        │
│  │  │   Frame     │  │   │  ┌─────────────┐  │   │  │   Overlay   │  │        │
│  │  │   Buffer    │  │   │  │  Landmarks  │  │   │  │   Window    │  │        │
│  │  └─────────────┘  │   │  │   Buffer    │  │   │  │   (egui)    │  │        │
│  └───────────────────┘   │  └──────┬──────┘  │   │  └─────────────┘  │        │
│                          └─────────┼─────────┘   └───────────────────┘        │
│                                    │                                          │
│                                    ▼                                          │
│                       ┌───────────────────────┐                               │
│                       │   GESTURE PROCESSOR   │                               │
│                       │                       │                               │
│                       │  ┌─────────────────┐  │                               │
│                       │  │  State Machine  │  │                               │
│                       │  │  ┌───────────┐  │  │                               │
│                       │  │  │   Idle    │◄─┼──┼── Landmarks input             │
│                       │  │  │     │     │  │  │                               │
│                       │  │  │     ▼     │  │  │                               │
│                       │  │  │ Detecting │  │  │                               │
│                       │  │  │     │     │  │  │                               │
│                       │  │  │     ▼     │  │  │                               │
│                       │  │  │ Triggered │──┼──┼── Action output               │
│                       │  │  └───────────┘  │  │                               │
│                       │  └─────────────────┘  │                               │
│                       └───────────┬───────────┘                               │
│                                   │                                           │
│                                   ▼                                           │
│                       ┌───────────────────────┐                               │
│                       │   ACTION DISPATCHER   │                               │
│                       │                       │                               │
│                       │  ┌────────┐ ┌────────┐│                               │
│                       │  │ Mouse  │ │Keyboard││                               │
│                       │  │ (enigo)│ │ (rdev) ││                               │
│                       │  └───┬────┘ └───┬────┘│                               │
│                       │      │          │     │                               │
│                       │  ┌───┴──────────┴───┐ │                               │
│                       │  │    Keynote       │ │                               │
│                       │  │  (AppleScript)   │ │                               │
│                       │  └──────────────────┘ │                               │
│                       └───────────────────────┘                               │
│                                                                                │
│  ┌──────────────────────────────────────────────────────────────────────────┐ │
│  │                           SHARED STATE (Arc<RwLock>)                      │ │
│  │                                                                           │ │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐      │ │
│  │  │   Config    │  │  App State  │  │   Metrics   │  │  Mode State │      │ │
│  │  │   (TOML)    │  │  (on/off)   │  │ (FPS, lat.) │  │(desk/pres.) │      │ │
│  │  └─────────────┘  └─────────────┘  └─────────────┘  └─────────────┘      │ │
│  └──────────────────────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────────────────────────┘
```

## 8.2 Communication Inter-Threads

```
┌─────────────────────────────────────────────────────────────────────┐
│                      CHANNEL ARCHITECTURE                           │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  Camera Thread                                                      │
│       │                                                             │
│       │  frame_tx ──────────────────────────────►  Detector Thread │
│       │            crossbeam::channel (bounded: 2)                  │
│                                                                     │
│  Detector Thread                                                    │
│       │                                                             │
│       │  landmarks_tx ──────────────────────────► Gesture Thread   │
│       │               crossbeam::channel (bounded: 2)               │
│       │                                                             │
│       │  landmarks_tx.clone() ──────────────────► UI Thread        │
│       │                       (for overlay display)                 │
│                                                                     │
│  Gesture Thread                                                     │
│       │                                                             │
│       │  action_tx ─────────────────────────────► Action Thread    │
│       │            crossbeam::channel (unbounded)                   │
│                                                                     │
│  Global Hotkey Listener                                             │
│       │                                                             │
│       │  command_tx ────────────────────────────► Main Thread      │
│       │             tokio::sync::mpsc                               │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

## 8.3 Flux de Données

```
                    ┌───────────────────────────────────────────────────────────────┐
                    │                       DATA FLOW                                │
                    └───────────────────────────────────────────────────────────────┘

Frame #N            │ Frame #N+1          │ Frame #N+2          │ Frame #N+3
────────────────────┼─────────────────────┼─────────────────────┼──────────────────
                    │                     │                     │
┌──────┐            │                     │                     │
│Capture│───────────┼─────────────────────┼─────────────────────┼──────────────►
└──────┘            │                     │                     │
    │ ~5ms          │                     │                     │
    ▼               │                     │                     │
┌──────┐            │┌──────┐             │                     │
│ Palm │────────────┼│ Palm │─────────────┼─────────────────────┼──────────────►
│Detect│            ││Detect│             │                     │
└──────┘            │└──────┘             │                     │
    │ ~5ms          │    │                │                     │
    ▼               │    ▼                │                     │
┌──────┐            │┌──────┐             │┌──────┐             │
│ Hand │────────────┼│ Hand │─────────────┼│ Hand │─────────────┼──────────────►
│Landmk│            ││Landmk│             ││Landmk│             │
└──────┘            │└──────┘             │└──────┘             │
    │ ~8ms          │    │                │    │                │
    ▼               │    ▼                │    ▼                │
┌──────┐            │┌──────┐             │┌──────┐             │┌──────┐
│Smooth│────────────┼│Smooth│─────────────┼│Smooth│─────────────┼│Smooth│─────►
│Filter│            ││Filter│             ││Filter│             ││Filter│
└──────┘            │└──────┘             │└──────┘             │└──────┘
    │ ~1ms          │    │                │    │                │    │
    ▼               │    ▼                │    ▼                │    ▼
┌──────┐            │┌──────┐             │┌──────┐             │┌──────┐
│Gesture│───────────┼│Gesture│────────────┼│Gesture│────────────┼│Gesture│────►
│Recog │            ││Recog │             ││Recog │             ││Recog │
└──────┘            │└──────┘             │└──────┘             │└──────┘
    │               │    │                │    │                │    │
    ▼               │    ▼                │    ▼                │    ▼
  [Point]           │  [Point]            │ [Pinch]             │[Release]
    │               │    │                │    │                │    │
    ▼               │    ▼                │    ▼                │    ▼
┌──────┐            │┌──────┐             │┌──────┐             │┌──────┐
│Move  │            ││Move  │             ││Click │             ││ Noop │
│Cursor│            ││Cursor│             ││      │             ││      │
└──────┘            │└──────┘             │└──────┘             │└──────┘

Total latency: ~20ms (capture to action)
```

## 8.4 Structure des Modules

```
src/
├── main.rs                 # Entry point, initialisation
├── lib.rs                  # Exports publics
│
├── app/                    # Application lifecycle
│   ├── mod.rs
│   ├── state.rs           # AppState: on/off, mode, config
│   ├── menubar.rs         # Tray icon et menu
│   ├── hotkeys.rs         # Global shortcuts handler
│   └── permissions.rs     # Check/request permissions
│
├── camera/                 # Capture vidéo
│   ├── mod.rs
│   ├── capture.rs         # AVFoundation wrapper
│   ├── device.rs          # Camera enumeration
│   └── frame.rs           # Frame buffer, format conversion
│
├── detection/              # ML inference
│   ├── mod.rs
│   ├── pipeline.rs        # Orchestration palm → landmark
│   ├── palm_detector.rs   # Premier stage détection
│   ├── hand_landmark.rs   # Second stage landmarks
│   ├── onnx.rs            # ONNX Runtime setup
│   └── preprocess.rs      # Image → Tensor conversion
│
├── tracking/               # Post-processing
│   ├── mod.rs
│   ├── hand.rs            # Hand struct (landmarks, confidence)
│   ├── smoother.rs        # One Euro Filter
│   └── mapper.rs          # Normalized coords → screen coords
│
├── gestures/               # Reconnaissance gestes
│   ├── mod.rs
│   ├── types.rs           # GestureType enum
│   ├── detector.rs        # Pattern matching
│   ├── state_machine.rs   # Idle → Detecting → Triggered
│   └── primitives.rs      # is_pinching(), is_pointing(), etc.
│
├── actions/                # Exécution actions
│   ├── mod.rs
│   ├── types.rs           # Action enum
│   ├── dispatcher.rs      # Gesture → Action routing
│   ├── mouse.rs           # Mouse control via enigo
│   ├── keyboard.rs        # Key simulation
│   └── keynote.rs         # AppleScript bridge
│
├── modes/                  # Modes d'opération
│   ├── mod.rs
│   ├── desktop.rs         # Mode desktop config
│   ├── presentation.rs    # Mode présentation config
│   └── detector.rs        # Auto-detect active app
│
├── overlay/                # UI overlay
│   ├── mod.rs
│   ├── window.rs          # Transparent egui window
│   ├── renderer.rs        # Drawing logic
│   └── hand_viz.rs        # Hand skeleton visualization
│
├── config/                 # Configuration
│   ├── mod.rs
│   ├── schema.rs          # Config structs (serde)
│   ├── loader.rs          # Load/save TOML
│   └── defaults.rs        # Default values
│
└── utils/                  # Utilitaires
    ├── mod.rs
    ├── math.rs            # Vectors, distances
    ├── one_euro.rs        # One Euro Filter impl
    └── macos.rs           # macOS-specific helpers
```

---

# 9. Modèle de Données

## 9.1 Types Principaux

```rust
// ═══════════════════════════════════════════════════════════════════
// HAND & LANDMARKS
// ═══════════════════════════════════════════════════════════════════

/// Point 3D normalisé (0.0 - 1.0)
#[derive(Debug, Clone, Copy, Default)]
pub struct Point3D {
    pub x: f32,  // 0.0 = gauche, 1.0 = droite
    pub y: f32,  // 0.0 = haut, 1.0 = bas
    pub z: f32,  // profondeur relative
}

/// Les 21 landmarks de la main
#[derive(Debug, Clone)]
pub struct HandLandmarks {
    pub points: [Point3D; 21],
    pub handedness: Handedness,
    pub confidence: f32,
    pub timestamp: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Handedness {
    Left,
    Right,
    Unknown,
}

/// Indices des landmarks pour accès sémantique
pub mod landmark {
    pub const WRIST: usize = 0;
    pub const THUMB_CMC: usize = 1;
    pub const THUMB_MCP: usize = 2;
    pub const THUMB_IP: usize = 3;
    pub const THUMB_TIP: usize = 4;
    pub const INDEX_MCP: usize = 5;
    pub const INDEX_PIP: usize = 6;
    pub const INDEX_DIP: usize = 7;
    pub const INDEX_TIP: usize = 8;
    pub const MIDDLE_MCP: usize = 9;
    pub const MIDDLE_PIP: usize = 10;
    pub const MIDDLE_DIP: usize = 11;
    pub const MIDDLE_TIP: usize = 12;
    pub const RING_MCP: usize = 13;
    pub const RING_PIP: usize = 14;
    pub const RING_DIP: usize = 15;
    pub const RING_TIP: usize = 16;
    pub const PINKY_MCP: usize = 17;
    pub const PINKY_PIP: usize = 18;
    pub const PINKY_DIP: usize = 19;
    pub const PINKY_TIP: usize = 20;
}

// ═══════════════════════════════════════════════════════════════════
// GESTURES
// ═══════════════════════════════════════════════════════════════════

/// Types de gestes reconnus
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GestureType {
    /// Aucun geste détecté
    None,
    /// Index pointé, autres doigts repliés
    Point,
    /// Pouce et index pincés
    PinchIndex,
    /// Pouce et majeur pincés
    PinchMiddle,
    /// Pouce et annulaire pincés
    PinchRing,
    /// Tous les doigts repliés (poing)
    Grab,
    /// Main ouverte (après grab)
    Release,
    /// Balayage vers la gauche
    SwipeLeft,
    /// Balayage vers la droite
    SwipeRight,
    /// Index et majeur levés, mouvement vertical
    Scroll,
}

/// État du state machine de gestes
#[derive(Debug, Clone)]
pub enum GestureState {
    /// En attente de geste
    Idle,
    /// Geste potentiel détecté, en cours de confirmation
    Detecting {
        gesture: GestureType,
        started_at: std::time::Instant,
        confidence: f32,
    },
    /// Geste confirmé et déclenché
    Triggered {
        gesture: GestureType,
    },
    /// Geste continu en cours (drag, scroll)
    Holding {
        gesture: GestureType,
        since: std::time::Instant,
    },
    /// Cooldown après un geste
    Cooldown {
        last_gesture: GestureType,
        until: std::time::Instant,
    },
}

/// Événement de geste émis
#[derive(Debug, Clone)]
pub struct GestureEvent {
    pub gesture: GestureType,
    pub event_type: GestureEventType,
    pub position: Point3D,       // Position au moment du geste
    pub timestamp: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GestureEventType {
    Started,    // Début de geste
    Continued,  // Geste continu (pour drag, scroll)
    Ended,      // Fin de geste
}

// ═══════════════════════════════════════════════════════════════════
// ACTIONS
// ═══════════════════════════════════════════════════════════════════

/// Actions exécutables
#[derive(Debug, Clone)]
pub enum Action {
    // Mouse actions
    MoveCursor { x: i32, y: i32 },
    LeftClick,
    RightClick,
    DoubleClick,
    DragStart,
    DragMove { x: i32, y: i32 },
    DragEnd,
    Scroll { delta_y: i32 },

    // Keyboard actions
    KeyPress { key: Key },
    KeyRelease { key: Key },

    // Keynote actions
    KeynoteNextSlide,
    KeynotePreviousSlide,
    KeynoteStartPresentation,
    KeynoteStopPresentation,

    // System actions
    ToggleTracking,
    SwitchMode,

    // No operation
    Noop,
}

// ═══════════════════════════════════════════════════════════════════
// APP STATE
// ═══════════════════════════════════════════════════════════════════

/// État global de l'application
#[derive(Debug, Clone)]
pub struct AppState {
    pub tracking_enabled: bool,
    pub current_mode: AppMode,
    pub hand_detected: bool,
    pub current_gesture: GestureType,
    pub last_error: Option<String>,
    pub metrics: Metrics,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppMode {
    Desktop,
    Presentation,
}

#[derive(Debug, Clone, Default)]
pub struct Metrics {
    pub fps: f32,
    pub latency_ms: f32,
    pub detection_confidence: f32,
    pub frames_processed: u64,
}

// ═══════════════════════════════════════════════════════════════════
// CONFIGURATION
// ═══════════════════════════════════════════════════════════════════

/// Configuration complète (voir section 6.5 pour détails)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub general: GeneralConfig,
    pub tracking: TrackingConfig,
    pub smoothing: SmoothingConfig,
    pub gestures: GesturesConfig,
    pub cursor: CursorConfig,
    pub modes: ModesConfig,
    pub overlay: OverlayConfig,
    pub shortcuts: ShortcutsConfig,
}

// ... (structs détaillées dans section 6.5)
```

## 9.2 Messages Inter-Threads

```rust
/// Frame capturée par la caméra
pub struct CameraFrame {
    pub data: Vec<u8>,           // RGB pixels
    pub width: u32,
    pub height: u32,
    pub timestamp: f64,
    pub frame_number: u64,
}

/// Résultat de détection
pub struct DetectionResult {
    pub hand: Option<HandLandmarks>,
    pub inference_time_ms: f32,
    pub frame_number: u64,
}

/// Commande de contrôle
pub enum Command {
    ToggleTracking,
    SetMode(AppMode),
    ToggleOverlay,
    UpdateConfig(Config),
    Quit,
}
```

---

# 10. Interface Utilisateur

## 10.1 Menubar (MVP)

### Design

```
┌─────────────────────────────────────────┐
│                                         │
│   Icône: Main stylisée (SF Symbol)      │
│   - Active: Couleur accent système      │
│   - Pause: Gris                         │
│   - Erreur: Rouge                       │
│                                         │
└─────────────────────────────────────────┘
```

### Menu Structure

```
┌─────────────────────────────────────────┐
│  HandFlow                               │
├─────────────────────────────────────────┤
│  ✓ Tracking actif                       │  ← Toggle, checkmark si actif
│  ─────────────────────────────────────  │
│    Mode: Desktop                        │  ← Affichage mode actuel
│    Main détectée: Oui                   │  ← Statut détection temps réel
│    FPS: 30 | Latence: 18ms              │  ← Stats (si activé)
│  ─────────────────────────────────────  │
│    Afficher overlay               ⌘⇧O  │
│  ─────────────────────────────────────  │
│    Ouvrir config...                     │  ← Ouvre ~/.config/handflow/
│    À propos de HandFlow                 │
│  ─────────────────────────────────────  │
│    Quitter                        ⌘Q   │
└─────────────────────────────────────────┘
```

## 10.2 Overlay Window (MVP)

### Layout

```
┌─────────────────────────────────────────────────────────────┐
│                     OVERLAY WINDOW                          │
│                     320 x 240 pixels                        │
│                     Position: bottom-right                  │
│                     Opacité: 80%                            │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│                    ┌───────────────┐                        │
│                    │               │                        │
│                    │   CAMERA      │                        │
│                    │   PREVIEW     │  ← Feed caméra        │
│                    │   (optional)  │     (peut être off)   │
│                    │               │                        │
│                    └───────────────┘                        │
│                                                             │
│                         ╭─────╮                             │
│                        ╱   ●   ╲                            │
│                       │ ● ● ● ● │    ← Hand skeleton       │
│                       │ │ │ │ │ │       21 points          │
│                       │ │ │ │ │ │       Connexions         │
│                       └─┴─┴─┴─┴─┘                          │
│                                                             │
│  ┌────────────────────────────────────────────────────────┐│
│  │ Geste: Point          │ Mode: Desktop                  ││
│  │ FPS: 30               │ Latence: 18ms                  ││
│  └────────────────────────────────────────────────────────┘│
│                                                             │
└─────────────────────────────────────────────────────────────┘

Propriétés:
- Level: Floating (au-dessus des autres fenêtres)
- Click-through: Oui (ne capture pas les clics)
- Background: Semi-transparent noir
- Border: 1px subtle
```

### Visualisation de la Main

```rust
// Couleurs par doigt
const COLORS: [(u8, u8, u8); 5] = [
    (255, 100, 100),  // Pouce - Rouge
    (100, 255, 100),  // Index - Vert
    (100, 100, 255),  // Majeur - Bleu
    (255, 255, 100),  // Annulaire - Jaune
    (255, 100, 255),  // Auriculaire - Magenta
];

// Connexions à dessiner
const CONNECTIONS: [(usize, usize); 21] = [
    // Pouce
    (0, 1), (1, 2), (2, 3), (3, 4),
    // Index
    (0, 5), (5, 6), (6, 7), (7, 8),
    // Majeur
    (0, 9), (9, 10), (10, 11), (11, 12),
    // Annulaire
    (0, 13), (13, 14), (14, 15), (15, 16),
    // Auriculaire
    (0, 17), (17, 18), (18, 19), (19, 20),
    // Palm
    (5, 9), (9, 13), (13, 17),
];
```

## 10.3 Feedback Visuel des Gestes

```
┌─────────────────────────────────────────────────────────────┐
│                   GESTURE FEEDBACK                          │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  Point:                                                     │
│    - Cercle vert autour de l'index tip                     │
│    - Ligne pointillée vers le curseur                      │
│                                                             │
│  Pinch (en cours):                                          │
│    - Cercle qui se remplit entre pouce et doigt            │
│    - Animation "squeeze"                                    │
│                                                             │
│  Pinch (déclenché):                                         │
│    - Flash lumineux au point de pinch                      │
│    - Ripple effect                                          │
│                                                             │
│  Swipe:                                                     │
│    - Flèche directionnelle temporaire                      │
│    - Trail effect suivant le mouvement                     │
│                                                             │
│  Grab:                                                      │
│    - Poing fermé highlighted                               │
│    - Icône "grab" près du curseur                          │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

---

# 11. Plan de Développement MVP

## 11.1 Vue d'Ensemble

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         MVP DEVELOPMENT TIMELINE                             │
│                           Total: ~4-6 semaines                              │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  SPRINT 1: Foundation                    SPRINT 2: Core Features            │
│  ═══════════════════                     ══════════════════════            │
│  Semaine 1-2                             Semaine 3-4                        │
│                                                                             │
│  ┌─────────────────────┐                 ┌─────────────────────┐           │
│  │ S1.1 Project Setup  │                 │ S2.1 One Euro Filter│           │
│  │ S1.2 Camera Capture │                 │ S2.2 Gesture Detect │           │
│  │ S1.3 ONNX Pipeline  │                 │ S2.3 State Machine  │           │
│  │ S1.4 Basic Mouse    │                 │ S2.4 All Actions    │           │
│  │ S1.5 Debug Window   │                 │ S2.5 Keynote Bridge │           │
│  └─────────────────────┘                 └─────────────────────┘           │
│           │                                        │                        │
│           ▼                                        ▼                        │
│  Milestone: Main détectée              Milestone: Gestes fonctionnels     │
│  et curseur qui bouge                  Keynote navigation marche          │
│                                                                             │
│  SPRINT 3: Polish & Ship                                                   │
│  ═══════════════════════                                                   │
│  Semaine 5-6                                                               │
│                                                                             │
│  ┌─────────────────────┐                                                   │
│  │ S3.1 Menubar App    │                                                   │
│  │ S3.2 Config System  │                                                   │
│  │ S3.3 Global Hotkeys │                                                   │
│  │ S3.4 Overlay Polish │                                                   │
│  │ S3.5 Testing & Bugs │                                                   │
│  │ S3.6 Documentation  │                                                   │
│  │ S3.7 Release Build  │                                                   │
│  └─────────────────────┘                                                   │
│           │                                                                 │
│           ▼                                                                 │
│  Milestone: MVP v0.1.0                                                     │
│  Prêt pour release GitHub                                                  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## 11.2 Sprint 1: Foundation (Semaine 1-2)

### S1.1 Project Setup (Jour 1-2)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S1.1.1 | Créer structure projet Cargo | `Cargo.toml`, `src/` | 1h |
| S1.1.2 | Setup dépendances initiales | `Cargo.toml` | 30min |
| S1.1.3 | Créer structure modules vide | `src/**/*.rs` | 1h |
| S1.1.4 | Setup logging (tracing) | `src/main.rs` | 30min |
| S1.1.5 | Créer README basique | `README.md` | 30min |
| S1.1.6 | Setup .gitignore | `.gitignore` | 10min |
| S1.1.7 | Vérifier compilation | - | 30min |

**Critère de succès:** `cargo build` compile sans erreur

<details>
<summary>📝 Détail S1.1.1 - Structure Cargo</summary>

```bash
# Commandes à exécuter
cargo new handflow
cd handflow

# Structure initiale
mkdir -p src/{app,camera,detection,tracking,gestures,actions,modes,overlay,config,utils}
mkdir -p assets/models
mkdir -p config
```

```toml
# Cargo.toml initial (minimal pour tester)
[package]
name = "handflow"
version = "0.1.0"
edition = "2021"

[dependencies]
anyhow = "1.0"
tracing = "0.1"
tracing-subscriber = "0.3"
```

</details>

### S1.2 Camera Capture (Jour 2-3)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S1.2.1 | Ajouter dépendance nokhwa | `Cargo.toml` | 10min |
| S1.2.2 | Implémenter CameraCapture struct | `src/camera/capture.rs` | 2h |
| S1.2.3 | Enumérer devices disponibles | `src/camera/device.rs` | 1h |
| S1.2.4 | Implémenter frame buffer | `src/camera/frame.rs` | 1h |
| S1.2.5 | Thread de capture async | `src/camera/mod.rs` | 2h |
| S1.2.6 | Test: afficher FPS console | - | 30min |

**Critère de succès:** Logs affichent "Frame captured: 1280x720 @ 30fps"

<details>
<summary>📝 Détail S1.2.2 - CameraCapture</summary>

```rust
// src/camera/capture.rs
use nokhwa::{
    pixel_format::RgbFormat,
    utils::{CameraIndex, RequestedFormat, RequestedFormatType, Resolution},
    Camera,
};
use anyhow::Result;

pub struct CameraCapture {
    camera: Camera,
    frame_count: u64,
}

impl CameraCapture {
    pub fn new(device_index: u32) -> Result<Self> {
        let index = CameraIndex::Index(device_index);
        let requested = RequestedFormat::new::<RgbFormat>(
            RequestedFormatType::Closest(Resolution::new(1280, 720))
        );

        let mut camera = Camera::new(index, requested)?;
        camera.open_stream()?;

        Ok(Self {
            camera,
            frame_count: 0,
        })
    }

    pub fn capture(&mut self) -> Result<CameraFrame> {
        let frame = self.camera.frame()?;
        self.frame_count += 1;

        Ok(CameraFrame {
            data: frame.buffer().to_vec(),
            width: frame.resolution().width(),
            height: frame.resolution().height(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs_f64(),
            frame_number: self.frame_count,
        })
    }
}

pub struct CameraFrame {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub timestamp: f64,
    pub frame_number: u64,
}
```

</details>

### S1.3 ONNX Pipeline (Jour 3-5)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S1.3.1 | Télécharger modèles ONNX | `assets/models/` | 1h |
| S1.3.2 | Setup ONNX Runtime + CoreML | `src/detection/onnx.rs` | 2h |
| S1.3.3 | Implémenter preprocessing | `src/detection/preprocess.rs` | 2h |
| S1.3.4 | Implémenter PalmDetector | `src/detection/palm_detector.rs` | 3h |
| S1.3.5 | Implémenter HandLandmark | `src/detection/hand_landmark.rs` | 3h |
| S1.3.6 | Pipeline complet palm→landmark | `src/detection/pipeline.rs` | 2h |
| S1.3.7 | Test: log landmarks détectés | - | 1h |

**Critère de succès:** Console affiche 21 coordonnées (x,y,z) quand main visible

<details>
<summary>📝 Détail S1.3.1 - Téléchargement modèles</summary>

```bash
# Depuis PINTO Model Zoo
cd assets/models

# Palm Detection (BlazePalm)
wget https://github.com/PINTO0309/PINTO_model_zoo/raw/main/053_BlazePalm/saved_model/palm_detection_full.onnx

# Hand Landmark
wget https://github.com/PINTO0309/PINTO_model_zoo/raw/main/033_Hand_Detection_and_Tracking/hand_landmark_full.onnx

# Vérifier les fichiers
ls -la *.onnx
```

</details>

<details>
<summary>📝 Détail S1.3.2 - ONNX Setup</summary>

```rust
// src/detection/onnx.rs
use ort::{Environment, Session, SessionBuilder, ExecutionProvider};
use anyhow::Result;
use std::sync::Arc;

pub struct OnnxRuntime {
    environment: Arc<Environment>,
}

impl OnnxRuntime {
    pub fn new() -> Result<Self> {
        let environment = Environment::builder()
            .with_name("handflow")
            .with_execution_providers([
                // Priorité: CoreML (Neural Engine) > Metal > CPU
                ExecutionProvider::CoreML(Default::default()),
                ExecutionProvider::CPU(Default::default()),
            ])
            .build()?
            .into_arc();

        Ok(Self { environment })
    }

    pub fn load_model(&self, path: &str) -> Result<Session> {
        let session = SessionBuilder::new(&self.environment)?
            .with_optimization_level(ort::GraphOptimizationLevel::Level3)?
            .with_model_from_file(path)?;

        Ok(session)
    }
}
```

</details>

### S1.4 Basic Mouse Control (Jour 5-6)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S1.4.1 | Ajouter enigo dependency | `Cargo.toml` | 10min |
| S1.4.2 | Implémenter MouseController | `src/actions/mouse.rs` | 1h |
| S1.4.3 | Mapping coords normalisées → écran | `src/tracking/mapper.rs` | 2h |
| S1.4.4 | Connecter pipeline → souris | `src/main.rs` | 1h |
| S1.4.5 | Test: curseur suit la main | - | 30min |

**Critère de succès:** Curseur se déplace quand on bouge la main devant la webcam

<details>
<summary>📝 Détail S1.4.2 - MouseController</summary>

```rust
// src/actions/mouse.rs
use enigo::{Enigo, Mouse, Coordinate, Button, Direction, Settings};
use anyhow::Result;

pub struct MouseController {
    enigo: Enigo,
    screen_width: i32,
    screen_height: i32,
}

impl MouseController {
    pub fn new() -> Result<Self> {
        let enigo = Enigo::new(&Settings::default())?;

        // Récupérer taille écran via core-graphics
        let (width, height) = Self::get_screen_size();

        Ok(Self {
            enigo,
            screen_width: width,
            screen_height: height,
        })
    }

    fn get_screen_size() -> (i32, i32) {
        use core_graphics::display::CGDisplay;
        let display = CGDisplay::main();
        (display.pixels_wide() as i32, display.pixels_high() as i32)
    }

    /// Déplace le curseur à une position normalisée (0.0-1.0)
    pub fn move_to_normalized(&mut self, x: f32, y: f32) -> Result<()> {
        // Inverser X pour effet miroir (plus intuitif)
        let screen_x = ((1.0 - x) * self.screen_width as f32) as i32;
        let screen_y = (y * self.screen_height as f32) as i32;

        self.enigo.move_mouse(screen_x, screen_y, Coordinate::Abs)?;
        Ok(())
    }

    pub fn left_click(&mut self) -> Result<()> {
        self.enigo.button(Button::Left, Direction::Click)?;
        Ok(())
    }

    pub fn right_click(&mut self) -> Result<()> {
        self.enigo.button(Button::Right, Direction::Click)?;
        Ok(())
    }

    pub fn scroll(&mut self, delta: i32) -> Result<()> {
        self.enigo.scroll(delta, enigo::Axis::Vertical)?;
        Ok(())
    }
}
```

</details>

### S1.5 Debug Window (Jour 6-7)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S1.5.1 | Setup egui/eframe | `Cargo.toml` | 30min |
| S1.5.2 | Créer fenêtre basique | `src/overlay/window.rs` | 2h |
| S1.5.3 | Afficher feed caméra | `src/overlay/renderer.rs` | 2h |
| S1.5.4 | Dessiner landmarks | `src/overlay/hand_viz.rs` | 2h |
| S1.5.5 | Afficher stats (FPS, latence) | `src/overlay/renderer.rs` | 1h |

**Critère de succès:** Fenêtre affiche la main avec skeleton superposé

---

## 11.3 Sprint 2: Core Features (Semaine 3-4)

### S2.1 One Euro Filter (Jour 1)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S2.1.1 | Implémenter LowPassFilter | `src/utils/one_euro.rs` | 1h |
| S2.1.2 | Implémenter OneEuroFilter | `src/utils/one_euro.rs` | 2h |
| S2.1.3 | Créer OneEuroFilter2D | `src/utils/one_euro.rs` | 30min |
| S2.1.4 | Intégrer dans Smoother | `src/tracking/smoother.rs` | 1h |
| S2.1.5 | Test: comparer avec/sans lissage | - | 30min |

**Critère de succès:** Curseur stable au repos, réactif en mouvement

### S2.2 Gesture Detection (Jour 2-3)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S2.2.1 | Définir GestureType enum | `src/gestures/types.rs` | 30min |
| S2.2.2 | Implémenter is_pointing() | `src/gestures/primitives.rs` | 1h |
| S2.2.3 | Implémenter is_pinching() | `src/gestures/primitives.rs` | 1h |
| S2.2.4 | Implémenter is_grabbing() | `src/gestures/primitives.rs` | 1h |
| S2.2.5 | Implémenter detect_scroll() | `src/gestures/primitives.rs` | 1h |
| S2.2.6 | Implémenter detect_swipe() | `src/gestures/primitives.rs` | 2h |
| S2.2.7 | Créer GestureDetector | `src/gestures/detector.rs` | 2h |

**Critère de succès:** Tous les gestes sont détectés (logs)

<details>
<summary>📝 Détail S2.2.2-S2.2.5 - Primitives</summary>

```rust
// src/gestures/primitives.rs
use crate::tracking::hand::{HandLandmarks, landmark};

/// Distance euclidienne 2D entre deux landmarks
fn distance_2d(a: usize, b: usize, landmarks: &HandLandmarks) -> f32 {
    let p1 = landmarks.points[a];
    let p2 = landmarks.points[b];
    ((p1.x - p2.x).powi(2) + (p1.y - p2.y).powi(2)).sqrt()
}

/// Vérifie si un doigt est étendu (tip au-dessus de PIP)
fn is_finger_extended(finger_tip: usize, finger_pip: usize, landmarks: &HandLandmarks) -> bool {
    landmarks.points[finger_tip].y < landmarks.points[finger_pip].y
}

/// Vérifie si un doigt est plié (tip en-dessous de MCP)
fn is_finger_folded(finger_tip: usize, finger_mcp: usize, landmarks: &HandLandmarks) -> bool {
    landmarks.points[finger_tip].y > landmarks.points[finger_mcp].y
}

// ═══════════════════════════════════════════════════════════════════
// GESTURE PRIMITIVES
// ═══════════════════════════════════════════════════════════════════

/// Point: Index étendu, autres pliés
pub fn is_pointing(landmarks: &HandLandmarks) -> bool {
    let index_extended = is_finger_extended(landmark::INDEX_TIP, landmark::INDEX_PIP, landmarks);
    let middle_folded = is_finger_folded(landmark::MIDDLE_TIP, landmark::MIDDLE_MCP, landmarks);
    let ring_folded = is_finger_folded(landmark::RING_TIP, landmark::RING_MCP, landmarks);
    let pinky_folded = is_finger_folded(landmark::PINKY_TIP, landmark::PINKY_MCP, landmarks);

    index_extended && middle_folded && ring_folded && pinky_folded
}

/// Pinch: Distance pouce-doigt inférieure au seuil
pub fn is_pinching(landmarks: &HandLandmarks, finger_tip: usize, threshold: f32) -> bool {
    distance_2d(landmark::THUMB_TIP, finger_tip, landmarks) < threshold
}

pub fn is_pinching_index(landmarks: &HandLandmarks, threshold: f32) -> bool {
    is_pinching(landmarks, landmark::INDEX_TIP, threshold)
}

pub fn is_pinching_middle(landmarks: &HandLandmarks, threshold: f32) -> bool {
    is_pinching(landmarks, landmark::MIDDLE_TIP, threshold)
}

/// Grab: Tous les doigts pliés (poing)
pub fn is_grabbing(landmarks: &HandLandmarks) -> bool {
    let index_folded = is_finger_folded(landmark::INDEX_TIP, landmark::INDEX_MCP, landmarks);
    let middle_folded = is_finger_folded(landmark::MIDDLE_TIP, landmark::MIDDLE_MCP, landmarks);
    let ring_folded = is_finger_folded(landmark::RING_TIP, landmark::RING_MCP, landmarks);
    let pinky_folded = is_finger_folded(landmark::PINKY_TIP, landmark::PINKY_MCP, landmarks);

    // Pouce replié (tip proche de la paume)
    let thumb_folded = landmarks.points[landmark::THUMB_TIP].x > landmarks.points[landmark::THUMB_IP].x;

    index_folded && middle_folded && ring_folded && pinky_folded && thumb_folded
}

/// Scroll: Index et majeur étendus, autres pliés
pub fn is_scroll_pose(landmarks: &HandLandmarks) -> bool {
    let index_extended = is_finger_extended(landmark::INDEX_TIP, landmark::INDEX_PIP, landmarks);
    let middle_extended = is_finger_extended(landmark::MIDDLE_TIP, landmark::MIDDLE_PIP, landmarks);
    let ring_folded = is_finger_folded(landmark::RING_TIP, landmark::RING_MCP, landmarks);
    let pinky_folded = is_finger_folded(landmark::PINKY_TIP, landmark::PINKY_MCP, landmarks);

    index_extended && middle_extended && ring_folded && pinky_folded
}
```

</details>

### S2.3 State Machine (Jour 4-5)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S2.3.1 | Définir GestureState enum | `src/gestures/state_machine.rs` | 30min |
| S2.3.2 | Implémenter transitions Idle→Detecting | `src/gestures/state_machine.rs` | 1h |
| S2.3.3 | Implémenter transitions Detecting→Triggered | `src/gestures/state_machine.rs` | 1h |
| S2.3.4 | Implémenter Holding pour gestes continus | `src/gestures/state_machine.rs` | 1h |
| S2.3.5 | Implémenter Cooldown anti-spam | `src/gestures/state_machine.rs` | 1h |
| S2.3.6 | Gérer historique pour swipe | `src/gestures/state_machine.rs` | 2h |
| S2.3.7 | Tests unitaires state machine | `tests/gesture_tests.rs` | 2h |

**Critère de succès:** State machine fonctionne avec tous les gestes, pas de faux positifs

### S2.4 All Actions (Jour 5-6)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S2.4.1 | Implémenter double-click | `src/actions/mouse.rs` | 30min |
| S2.4.2 | Implémenter drag start/end | `src/actions/mouse.rs` | 1h |
| S2.4.3 | Implémenter scroll continu | `src/actions/mouse.rs` | 1h |
| S2.4.4 | Créer ActionDispatcher | `src/actions/dispatcher.rs` | 2h |
| S2.4.5 | Mapper Gesture→Action | `src/actions/dispatcher.rs` | 1h |
| S2.4.6 | Test: toutes les actions desktop | - | 1h |

**Critère de succès:** Clic, double-clic, drag, scroll fonctionnent

### S2.5 Keynote Bridge (Jour 7)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S2.5.1 | Implémenter AppleScript runner | `src/actions/keynote.rs` | 1h |
| S2.5.2 | Implémenter is_keynote_active() | `src/actions/keynote.rs` | 1h |
| S2.5.3 | Implémenter is_presenting() | `src/actions/keynote.rs` | 30min |
| S2.5.4 | Implémenter next/previous_slide() | `src/actions/keynote.rs` | 30min |
| S2.5.5 | Créer ModeDetector | `src/modes/detector.rs` | 1h |
| S2.5.6 | Auto-switch mode quand Keynote actif | `src/modes/mod.rs` | 1h |
| S2.5.7 | Test: swipe change slides dans Keynote | - | 30min |

**Critère de succès:** Swipe gauche/droite navigue les slides Keynote

---

## 11.4 Sprint 3: Polish & Ship (Semaine 5-6)

### S3.1 Menubar App (Jour 1-2)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S3.1.1 | Setup tray-icon + muda | `Cargo.toml` | 30min |
| S3.1.2 | Créer icône menubar (SF Symbol) | `assets/` | 1h |
| S3.1.3 | Implémenter MenubarApp | `src/app/menubar.rs` | 3h |
| S3.1.4 | Construire menu items | `src/app/menubar.rs` | 1h |
| S3.1.5 | Connecter toggle tracking | `src/app/menubar.rs` | 1h |
| S3.1.6 | Update statut temps réel | `src/app/menubar.rs` | 1h |
| S3.1.7 | Masquer icône Dock (LSUIElement) | `Info.plist` | 30min |

**Critère de succès:** App visible dans menubar, menu fonctionnel

### S3.2 Config System (Jour 2-3)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S3.2.1 | Définir structs Config (serde) | `src/config/schema.rs` | 1h |
| S3.2.2 | Implémenter defaults | `src/config/defaults.rs` | 30min |
| S3.2.3 | Implémenter load_config() | `src/config/loader.rs` | 1h |
| S3.2.4 | Implémenter save_config() | `src/config/loader.rs` | 30min |
| S3.2.5 | Créer fichier default.toml | `config/default.toml` | 30min |
| S3.2.6 | Intégrer config dans app | `src/main.rs` | 1h |
| S3.2.7 | Menu "Ouvrir config" | `src/app/menubar.rs` | 30min |

**Critère de succès:** Config TOML chargée au démarrage, modifiable

### S3.3 Global Hotkeys (Jour 3-4)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S3.3.1 | Setup global-hotkey | `Cargo.toml` | 30min |
| S3.3.2 | Implémenter HotkeyManager | `src/app/hotkeys.rs` | 2h |
| S3.3.3 | Parser raccourcis depuis config | `src/app/hotkeys.rs` | 1h |
| S3.3.4 | Connecter Cmd+Shift+H → toggle | `src/app/hotkeys.rs` | 1h |
| S3.3.5 | Connecter Cmd+Shift+O → overlay | `src/app/hotkeys.rs` | 30min |
| S3.3.6 | Connecter Cmd+Shift+M → mode switch | `src/app/hotkeys.rs` | 30min |

**Critère de succès:** Raccourcis clavier fonctionnent globalement

### S3.4 Overlay Polish (Jour 4-5)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S3.4.1 | Fenêtre transparente click-through | `src/overlay/window.rs` | 2h |
| S3.4.2 | Position configurable (coins) | `src/overlay/window.rs` | 1h |
| S3.4.3 | Afficher geste détecté | `src/overlay/renderer.rs` | 1h |
| S3.4.4 | Feedback visuel pinch (animation) | `src/overlay/hand_viz.rs` | 2h |
| S3.4.5 | Toggle via menu et hotkey | `src/overlay/mod.rs` | 1h |

**Critère de succès:** Overlay élégant, informatif, non-intrusif

### S3.5 Testing & Bugs (Jour 5-6)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S3.5.1 | Test 1h usage continu | - | 1h |
| S3.5.2 | Test différentes luminosités | - | 1h |
| S3.5.3 | Test distances variées | - | 1h |
| S3.5.4 | Fix bugs détectés | `*` | 4h |
| S3.5.5 | Optimiser performance si nécessaire | `*` | 2h |

**Critère de succès:** Pas de crash, CPU <15%, latence <30ms

### S3.6 Documentation (Jour 6-7)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S3.6.1 | README complet avec GIFs | `README.md` | 2h |
| S3.6.2 | Guide d'installation | `docs/INSTALL.md` | 1h |
| S3.6.3 | Documentation des gestes | `docs/GESTURES.md` | 1h |
| S3.6.4 | Troubleshooting | `docs/TROUBLESHOOTING.md` | 1h |
| S3.6.5 | CONTRIBUTING.md | `CONTRIBUTING.md` | 30min |
| S3.6.6 | LICENSE | `LICENSE` | 10min |

### S3.7 Release Build (Jour 7)

| Tâche | Description | Fichiers | Estimation |
|-------|-------------|----------|------------|
| S3.7.1 | Build release optimisé | - | 30min |
| S3.7.2 | Créer app bundle (.app) | `scripts/bundle.sh` | 2h |
| S3.7.3 | Signer l'application (optionnel) | - | 1h |
| S3.7.4 | Créer DMG ou ZIP | `scripts/package.sh` | 1h |
| S3.7.5 | Tester sur Mac propre | - | 1h |
| S3.7.6 | Push tag v0.1.0 | - | 30min |
| S3.7.7 | Créer GitHub Release | - | 30min |

**Critère de succès:** v0.1.0 disponible en téléchargement sur GitHub

---

# 12. Critères d'Acceptance MVP

## 12.1 Checklist Fonctionnelle

### Tracking & Détection

- [ ] L'application détecte une main dans le champ de la webcam
- [ ] La détection fonctionne à distance variable (50cm - 2m)
- [ ] La détection est fiable à >95% avec bonne luminosité
- [ ] Le FPS de détection est ≥25
- [ ] La latence totale est <50ms

### Gestes

- [ ] **Point**: Index levé → curseur suit la position
- [ ] **Pinch Index**: Pouce+Index → clic gauche
- [ ] **Pinch Majeur**: Pouce+Majeur → clic droit
- [ ] **Scroll**: 2 doigts + mouvement Y → scroll page
- [ ] **Swipe Left**: Balayage vers la gauche → slide suivant (Keynote)
- [ ] **Swipe Right**: Balayage vers la droite → slide précédent (Keynote)
- [ ] **Grab/Release**: Poing fermé → drag, main ouverte → drop

### Modes

- [ ] Mode Desktop fonctionne par défaut
- [ ] Mode Présentation s'active automatiquement avec Keynote
- [ ] Swipes sont ignorés en mode Desktop
- [ ] Swipes fonctionnent uniquement en mode Présentation

### Interface

- [ ] Icône visible dans la menubar
- [ ] Menu affiche statut (actif/pause, mode, main détectée)
- [ ] Toggle On/Off fonctionne depuis le menu
- [ ] Overlay affiche le skeleton de la main
- [ ] Overlay affiche le geste détecté
- [ ] Overlay peut être activé/désactivé

### Système

- [ ] Raccourci Cmd+Shift+H toggle le tracking
- [ ] L'app charge la config depuis ~/.config/handflow/config.toml
- [ ] L'app crée une config par défaut si absente
- [ ] L'app demande les permissions (Caméra, Accessibilité)
- [ ] L'app ne crash pas après 1h d'utilisation continue

### Performance

- [ ] CPU usage <15% en fonctionnement normal
- [ ] RAM usage <300MB
- [ ] Pas de memory leak détectable sur 1h

## 12.2 Critères Non-Fonctionnels

| Critère | Seuil Acceptable | Seuil Idéal |
|---------|------------------|-------------|
| Temps de démarrage | <5s | <2s |
| Taille du binaire | <50MB | <30MB |
| Compatibilité | macOS 13+ | macOS 12+ |
| Architectures | ARM64 (M1+) | ARM64 + x86_64 |

## 12.3 Scénarios de Test

### Scénario 1: Usage Desktop Basique

```
1. Lancer HandFlow
2. Vérifier icône menubar présente
3. Lever la main devant la webcam
4. Vérifier que le curseur suit l'index
5. Faire un pinch index → vérifier clic
6. Faire un pinch majeur → vérifier clic droit
7. Faire le geste scroll → vérifier scroll page
8. Cmd+Shift+H → vérifier tracking désactivé
9. Cmd+Shift+H → vérifier tracking réactivé
```

### Scénario 2: Présentation Keynote

```
1. Ouvrir une présentation Keynote
2. Démarrer le diaporama (Cmd+Shift+P)
3. Vérifier que HandFlow passe en mode Présentation
4. Swipe gauche → vérifier slide suivant
5. Swipe droite → vérifier slide précédent
6. Quitter le diaporama
7. Vérifier retour en mode Desktop
```

### Scénario 3: Drag & Drop

```
1. Ouvrir le Finder avec des fichiers
2. Faire le geste Point sur un fichier
3. Faire le geste Grab (poing fermé)
4. Déplacer la main vers un autre emplacement
5. Faire le geste Release (main ouverte)
6. Vérifier que le fichier a été déplacé
```

---

# 13. Roadmap Post-MVP

## 13.1 Version 0.2.0 - Configuration & Stabilité

**Durée estimée:** 2-3 semaines

### Fonctionnalités

- [ ] Interface de configuration graphique (egui)
- [ ] Sélection de caméra dans l'UI
- [ ] Calibration de zone de tracking
- [ ] Profils de sensibilité (Low/Medium/High)
- [ ] Auto-start at login
- [ ] Meilleure gestion des erreurs/permissions

### Améliorations

- [ ] Support multi-écrans basique
- [ ] Meilleure détection dans conditions de faible luminosité
- [ ] Logs et diagnostics exportables

## 13.2 Version 0.3.0 - Présentation Avancée

**Durée estimée:** 3-4 semaines

### Fonctionnalités

- [ ] Pointeur laser virtuel (overlay)
- [ ] Support 2 mains (zoom pinch)
- [ ] Annotations basiques (dessiner sur l'écran)
- [ ] Support PowerPoint (via AppleScript/Shortcuts)
- [ ] Start/Stop présentation par geste

### Améliorations

- [ ] Mode présentation amélioré (moins de sensibilité aux faux positifs)
- [ ] Geste de "pause" pour désactiver temporairement

## 13.3 Version 1.0.0 - Feature Complete

**Durée estimée:** 4-6 semaines

### Fonctionnalités

- [ ] Éditeur de gestes personnalisés
- [ ] Profils par application
- [ ] Macros et séquences d'actions
- [ ] Export/Import de configurations
- [ ] Auto-update
- [ ] Tutoriel interactif (onboarding)

### Améliorations

- [ ] Performance optimisée (<10ms latence)
- [ ] Support Intel Macs complet
- [ ] Documentation complète
- [ ] Tests automatisés (CI/CD)

## 13.4 Vision Long Terme (v2.0+)

- Support Linux (X11/Wayland)
- Support Windows
- API pour développeurs (plugins)
- Marketplace de gestes communautaires
- Intégration domotique (HomeKit, etc.)
- Reconnaissance vocale combinée

---

# 14. Risques & Mitigations

## 14.1 Risques Techniques

| Risque | Probabilité | Impact | Mitigation |
|--------|-------------|--------|------------|
| **Performance insuffisante sur Intel** | Moyenne | Moyen | Focus ARM d'abord, optimiser plus tard |
| **Modèles ONNX incompatibles** | Faible | Élevé | Tester early, avoir backup models |
| **Permissions macOS bloquantes** | Moyenne | Élevé | Guide utilisateur clair, check au démarrage |
| **nokhwa bugs sur macOS** | Moyenne | Moyen | Fallback vers AVFoundation direct |
| **Latence réseau Neural Engine** | Faible | Moyen | Fallback CPU, profiling |

## 14.2 Risques Produit

| Risque | Probabilité | Impact | Mitigation |
|--------|-------------|--------|------------|
| **Faux positifs gestes frustrants** | Moyenne | Élevé | Seuils conservateurs, cooldowns |
| **Courbe d'apprentissage élevée** | Moyenne | Moyen | Gestes intuitifs, feedback visuel |
| **Fatigue bras (gorilla arm)** | Moyenne | Moyen | Usage ponctuel recommandé, pas continu |
| **Mauvaise adoption** | Moyenne | Moyen | Open source, écouter la communauté |

## 14.3 Risques Légaux/Conformité

| Risque | Probabilité | Impact | Mitigation |
|--------|-------------|--------|------------|
| **Licences dépendances incompatibles** | Faible | Moyen | Audit licences, tout MIT/Apache |
| **Brevets gestes (Apple, etc.)** | Très faible | Élevé | Gestes génériques, pas de copie |
| **RGPD (caméra/données)** | Faible | Moyen | Pas de stockage, traitement local |

---

# 15. Métriques de Succès

## 15.1 Métriques Techniques

| Métrique | Cible MVP | Méthode de Mesure |
|----------|-----------|-------------------|
| Latence détection | <30ms | Benchmark interne |
| FPS stable | ≥30 | Compteur overlay |
| CPU usage | <15% | Activity Monitor |
| Crash rate | 0 sur 1h | Test manuel |
| Précision gestes | >95% | Test manuel 100 gestes |

## 15.2 Métriques Adoption (Post-Launch)

| Métrique | Cible 3 mois | Méthode de Mesure |
|----------|--------------|-------------------|
| GitHub Stars | 100+ | GitHub |
| Downloads | 500+ | GitHub Releases |
| Issues ouvertes | <20 actives | GitHub Issues |
| Contributors | 3+ | GitHub |
| Forks | 10+ | GitHub |

## 15.3 Feedback Qualitatif

- Recueillir avis via GitHub Discussions
- Survey utilisateurs après 1 mois
- Interviews avec power users

---

# 16. Annexes

## 16.1 Glossaire

| Terme | Définition |
|-------|------------|
| **Landmark** | Point de repère sur la main (21 au total dans MediaPipe) |
| **Pinch** | Geste de pincement entre le pouce et un autre doigt |
| **Swipe** | Mouvement de balayage horizontal de la main |
| **One Euro Filter** | Algorithme de lissage adaptatif (stable au repos, réactif en mouvement) |
| **ONNX** | Open Neural Network Exchange - format standard pour modèles ML |
| **CoreML** | Framework Apple pour l'inférence ML optimisée |
| **Neural Engine** | Accélérateur ML dédié dans les puces Apple Silicon |
| **Menubar** | Barre de menus macOS (en haut de l'écran) |
| **Tray icon** | Icône d'application dans la barre de menus système |

## 16.2 Références

### Documentation Technique

- [MediaPipe Hands](https://developers.google.com/mediapipe/solutions/vision/hand_landmarker)
- [ONNX Runtime](https://onnxruntime.ai/)
- [nokhwa (Rust camera)](https://docs.rs/nokhwa/)
- [enigo (Rust input simulation)](https://docs.rs/enigo/)
- [egui (Rust GUI)](https://docs.rs/egui/)
- [One Euro Filter Paper](https://cristal.univ-lille.fr/~casiez/1euro/)

### Projets Similaires (Inspiration)

- [handTrack](https://github.com/small-cactus/handTrack) - Python
- [Virtual-Mouse](https://github.com/whitehatboy005/Virtual-Mouse) - Python
- [rustytracker](https://github.com/nbr0wn/rustytracker) - Rust + OpenCV

## 16.3 Ressources Modèles

### Téléchargement Modèles ONNX

```bash
# Palm Detection
wget https://github.com/PINTO0309/PINTO_model_zoo/raw/main/053_BlazePalm/saved_model/palm_detection_full.onnx

# Hand Landmark
wget https://github.com/PINTO0309/PINTO_model_zoo/raw/main/033_Hand_Detection_and_Tracking/hand_landmark_full.onnx
```

## 16.4 Commandes Utiles

### Build & Run

```bash
# Development
cargo run

# Release
cargo build --release

# Avec logs debug
RUST_LOG=debug cargo run

# Profiling
cargo build --release && instruments -t "Time Profiler" ./target/release/handflow
```

### Testing

```bash
# Run tests
cargo test

# Run specific test
cargo test gesture_tests

# Run with output
cargo test -- --nocapture
```

### Packaging

```bash
# Créer app bundle
./scripts/bundle.sh

# Créer DMG
./scripts/create_dmg.sh
```

---

## 16.5 Changelog Template

```markdown
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - YYYY-MM-DD

### Added
- Initial release
- Hand detection using MediaPipe ONNX models
- Mouse cursor control via hand tracking
- Basic gestures: point, pinch, scroll, swipe, grab/release
- Keynote presentation control (next/previous slide)
- Menubar application with status menu
- Debug overlay showing hand skeleton
- Global hotkey (Cmd+Shift+H) to toggle tracking
- TOML configuration file support
- One Euro Filter for smooth cursor movement

### Known Issues
- Intel Mac support not tested
- Multi-monitor support limited
```

---

# Fin du Document

---

**Document maintenu par:** [Ton Nom]
**Dernière mise à jour:** 2025-01-19
**Version du document:** 1.0.0

---

> 💡 **Note**: Ce PRD est un document vivant. Il sera mis à jour au fur et à mesure de l'avancement du projet et des retours utilisateurs.
