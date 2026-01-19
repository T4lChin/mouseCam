# 🖐️ HandFlow

> **Control your Mac with hand gestures via your webcam**

HandFlow is a native macOS application written in Rust that transforms your webcam into a gesture controller. Navigate presentations, control your cursor, scroll pages, and more — all without touching your keyboard or mouse.

![macOS](https://img.shields.io/badge/macOS-13%2B-blue)
![Apple Silicon](https://img.shields.io/badge/Apple%20Silicon-M1%2FM2%2FM3%2FM4-green)
![License](https://img.shields.io/badge/license-MIT-blue)
![Rust](https://img.shields.io/badge/rust-1.75%2B-orange)

## ✨ Features

### MVP (v0.1.0)
- 🖱️ **Cursor Control** — Move your mouse cursor with your index finger
- 👆 **Click Gestures** — Pinch thumb+index for left click, thumb+middle for right click
- 📜 **Scroll** — Two fingers up for smooth scrolling
- 🎯 **Drag & Drop** — Grab with a fist, release to drop
- 🎬 **Keynote Control** — Swipe left/right to navigate slides
- 📊 **Low Latency** — <30ms detection latency on Apple Silicon
- 🎚️ **Menubar App** — Discreet system tray icon
- ⚙️ **Configurable** — TOML configuration file

## 🎮 Supported Gestures

| Gesture | Action (Desktop) | Action (Presentation) |
|---------|-----------------|----------------------|
| ☝️ Point (index up) | Move cursor | Move cursor |
| 🤏 Pinch (thumb + index) | Left click | Left click |
| 🤏 Pinch (thumb + middle) | Right click | — |
| ✌️ Two fingers + move | Scroll | — |
| 👈 Swipe left | — | Next slide |
| 👉 Swipe right | — | Previous slide |
| ✊ Fist | Start drag | — |
| 🖐️ Open hand | End drag | — |

## 🚀 Installation

### Requirements
- macOS 13 (Ventura) or later
- Apple Silicon (M1/M2/M3/M4) recommended
- Webcam (built-in or external)
- Rust 1.75+ (for building from source)

### From Source

```bash
# Clone the repository
git clone https://github.com/[username]/handflow.git
cd handflow

# Build and run
cargo run --release
```

### Download

Download the latest release from [GitHub Releases](https://github.com/[username]/handflow/releases).

## ⚙️ Configuration

HandFlow uses a TOML configuration file located at `~/.config/handflow/config.toml`.

A default configuration is created on first launch. See [docs/CONFIG.md](docs/CONFIG.md) for all options.

### Quick Config Example

```toml
[tracking]
detection_confidence = 0.7
preferred_hand = "right"

[gestures]
pinch_threshold = 0.05
swipe_velocity = 0.5

[cursor]
speed = 1.2
acceleration = 1.5

[shortcuts]
toggle = "cmd+shift+h"
```

## 🔒 Permissions

HandFlow requires the following macOS permissions:

1. **Camera** — To capture webcam feed for hand detection
2. **Accessibility** — To control mouse cursor and simulate clicks

Grant these permissions in **System Settings → Privacy & Security**.

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Cmd+Shift+H` | Toggle hand tracking on/off |
| `Cmd+Shift+O` | Toggle debug overlay |
| `Cmd+Shift+M` | Switch mode (Desktop/Presentation) |

## 🛠️ Development

### Project Structure

```
handflow/
├── src/
│   ├── app/          # Application lifecycle, menubar
│   ├── camera/       # Webcam capture (AVFoundation)
│   ├── detection/    # ML inference (ONNX + CoreML)
│   ├── tracking/     # Hand tracking, smoothing
│   ├── gestures/     # Gesture recognition
│   ├── actions/      # Mouse/keyboard/Keynote control
│   ├── modes/        # Desktop/Presentation modes
│   ├── overlay/      # Debug overlay window
│   ├── config/       # Configuration management
│   └── utils/        # Utilities (One Euro Filter, etc.)
├── assets/models/    # ONNX models
├── config/           # Default configuration
└── docs/             # Documentation
```

### Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run with debug logging
RUST_LOG=debug cargo run
```

### Testing

```bash
cargo test
```

## 🤝 Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## 📝 License

MIT License — see [LICENSE](LICENSE) for details.

## 🙏 Acknowledgments

- [MediaPipe](https://mediapipe.dev/) for hand landmark models
- [ONNX Runtime](https://onnxruntime.ai/) for ML inference
- [egui](https://github.com/emilk/egui) for the overlay UI
- [PINTO Model Zoo](https://github.com/PINTO0309/PINTO_model_zoo) for ONNX model conversions

---

Made with ❤️ and 🦀
