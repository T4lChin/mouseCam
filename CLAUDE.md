# Claude Instructions for HandFlow Development

> This file contains context and instructions for Claude when working on this project.

## Project Overview

**HandFlow** is a native macOS Rust application that enables hand gesture control via webcam.

### Tech Stack
- **Language:** Rust 1.75+
- **ML Runtime:** ONNX Runtime with CoreML (Apple Silicon optimized)
- **Camera:** nokhwa with AVFoundation backend
- **Mouse Control:** enigo
- **UI:** egui/eframe for overlay
- **Menubar:** tray-icon + muda
- **Hotkeys:** global-hotkey

### Target Platform
- macOS 13+ (Ventura and later)
- Apple Silicon (M1/M2/M3/M4) primary target
- Intel Mac secondary support

## File Structure

```
mouseCam/
├── PROMPT.md          # Main prompt for Ralph Loop
├── PROGRESS.md        # Track iteration progress
├── TASKS.md           # Checklist of all tasks
├── CLAUDE.md          # This file - context for Claude
├── PRD.md             # Full specifications
├── Cargo.toml         # Rust dependencies
├── src/               # Source code
│   ├── main.rs
│   ├── app/           # State, menubar, hotkeys
│   ├── camera/        # Webcam capture
│   ├── detection/     # ONNX ML pipeline
│   ├── tracking/      # Hand tracking, smoothing
│   ├── gestures/      # Gesture recognition
│   ├── actions/       # Mouse, keyboard, Keynote
│   ├── modes/         # Desktop/Presentation
│   ├── overlay/       # Debug overlay
│   ├── config/        # Configuration
│   └── utils/         # Utilities (One Euro Filter)
└── assets/models/     # ONNX models (to download)
```

## Development Workflow

### Per Iteration

1. **Read** `TASKS.md` - find next `[ ]` unchecked task
2. **Read** `PROGRESS.md` - understand what was done before
3. **Implement** the task - write code
4. **Test** - run `cargo build` (and `cargo test` if tests exist)
5. **Update** `TASKS.md` - mark task `[x]`
6. **Update** `PROGRESS.md` - log what you did
7. **Commit** (optional) - if git is initialized

### Code Guidelines

```rust
// DO: Use anyhow for errors
pub fn capture(&mut self) -> anyhow::Result<CameraFrame> { ... }

// DO: Use tracing for logging
use tracing::{info, warn, error, debug};
info!("Camera initialized");

// DO: Add doc comments
/// Capture a single frame from the camera.
///
/// Returns `None` if no frame is available.
pub fn capture(&mut self) -> Result<Option<CameraFrame>> { ... }

// DON'T: Use println! for logging
println!("Debug message"); // BAD

// DON'T: Panic on recoverable errors
panic!("Camera not found"); // BAD
```

### Important Patterns

#### Error Handling
```rust
use anyhow::{Result, Context};

fn load_model(path: &str) -> Result<Session> {
    let session = Session::builder()?
        .with_model_from_file(path)
        .context("Failed to load ONNX model")?;
    Ok(session)
}
```

#### Thread Communication
```rust
use crossbeam_channel::{bounded, Sender, Receiver};

// Bounded channel to prevent memory buildup
let (tx, rx) = bounded::<CameraFrame>(2);
```

#### Configuration Access
```rust
use crate::config::Config;

fn process(config: &Config) {
    let threshold = config.gestures.pinch_threshold;
}
```

## Key Implementation Notes

### Camera (nokhwa + AVFoundation)
- Use `CameraIndex::Index(0)` for default camera
- Request format with `RequestedFormatType::Closest`
- macOS requires camera permission - will prompt user

### ONNX Runtime
- Use CoreML execution provider for Apple Silicon
- Fallback to CPU if CoreML fails
- Models are ~4MB total, not included in repo

### Mouse Control (enigo)
- macOS requires Accessibility permission
- Use `Coordinate::Abs` for absolute positioning
- Mirror X axis for intuitive control (hand right = cursor right)

### Gestures
- Detection order matters: most specific first
- Pinch before Point (pinch is a subset of hand positions)
- Swipe requires position history (10+ frames)

### One Euro Filter
- `min_cutoff=1.0` - good default for stability
- `beta=0.007` - responsive but not jittery
- Reset filter when hand is lost

## ONNX Models

Download from PINTO Model Zoo:
```bash
cd assets/models
# Palm Detection
wget https://github.com/PINTO0309/PINTO_model_zoo/raw/main/053_BlazePalm/saved_model/palm_detection_full.onnx

# Hand Landmark
wget https://github.com/PINTO0309/PINTO_model_zoo/raw/main/033_Hand_Detection_and_Tracking/hand_landmark_full.onnx
```

Model input/output:
- Palm Detection: 192x192x3 RGB → bounding boxes
- Hand Landmark: 224x224x3 RGB → 21 landmarks × (x,y,z)

## Common Issues

### "Camera permission denied"
→ Grant permission in System Settings > Privacy > Camera

### "Accessibility permission required"
→ Grant permission in System Settings > Privacy > Accessibility

### "Model not found"
→ Download ONNX models to assets/models/

### "CoreML not available"
→ Falls back to CPU, check logs for backend used

## Completion Signals

When Sprint 1 is complete:
```
<promise>SPRINT 1 COMPLETE</promise>
```

When all sprints are complete:
```
<promise>MVP COMPLETE</promise>
```

## Quick Reference

### Build Commands
```bash
cargo build              # Debug build
cargo build --release    # Release build
cargo test               # Run tests
cargo run                # Run debug build
RUST_LOG=debug cargo run # Run with debug logging
```

### Key Crates Documentation
- nokhwa: https://docs.rs/nokhwa/
- ort (ONNX): https://docs.rs/ort/
- enigo: https://docs.rs/enigo/
- egui: https://docs.rs/egui/
- tray-icon: https://docs.rs/tray-icon/
- global-hotkey: https://docs.rs/global-hotkey/
