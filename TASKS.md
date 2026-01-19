# HandFlow MVP Tasks

> Check off tasks as you complete them: `[ ]` → `[x]`
> Work on tasks IN ORDER within each sprint.

---

## Sprint 1: Foundation (Semaine 1-2)

### S1.1 Project Setup

- [ ] **S1.1.1** Verify all Cargo.toml dependencies compile correctly
  - Run `cargo build` and fix any dependency issues
  - Expected: Clean compilation with warnings only

- [ ] **S1.1.2** Initialize git repository and make first commit
  - `git init && git add . && git commit -m "Initial project structure"`

- [ ] **S1.1.3** Create build.rs if needed for native dependencies
  - Check if any crates need build scripts

- [ ] **S1.1.4** Test basic logging works
  - Add test log in main.rs, verify output with `RUST_LOG=info cargo run`

### S1.2 Camera Capture

- [ ] **S1.2.1** Implement camera device enumeration in `src/camera/device.rs`
  - List available cameras using nokhwa
  - Return Vec of camera info (name, index)

- [ ] **S1.2.2** Implement CameraCapture::new() in `src/camera/capture.rs`
  - Initialize nokhwa Camera with AVFoundation backend
  - Request 1280x720 @ 30fps
  - Handle permission errors gracefully

- [ ] **S1.2.3** Implement CameraCapture::capture() to get frames
  - Return CameraFrame with RGB data
  - Handle frame capture errors

- [ ] **S1.2.4** Add camera thread with channel communication
  - Spawn thread that captures continuously
  - Send frames via crossbeam channel
  - Add frame_tx/frame_rx in camera module

- [ ] **S1.2.5** Test camera capture standalone
  - Create test in main.rs that captures 100 frames
  - Print FPS achieved

- [ ] **S1.2.6** Add graceful camera shutdown
  - Implement Drop for CameraCapture
  - Close stream properly

### S1.3 ONNX Pipeline

- [ ] **S1.3.1** Download ONNX models to assets/models/
  - palm_detection_full.onnx
  - hand_landmark_full.onnx
  - Add download script or instructions

- [ ] **S1.3.2** Implement OnnxRuntime wrapper in `src/detection/onnx.rs`
  - Create Environment with CoreML execution provider
  - Add fallback to CPU if CoreML fails
  - Log which backend is being used

- [ ] **S1.3.3** Implement model loading in onnx.rs
  - load_model(path) -> Session
  - Use optimization level 3
  - Handle model not found errors

- [ ] **S1.3.4** Implement preprocessing in `src/detection/preprocess.rs`
  - resize_image(frame, width, height) -> Vec<f32>
  - Normalize to 0-1 range
  - Convert RGB to tensor format [1, 3, H, W]

- [ ] **S1.3.5** Implement PalmDetector in `src/detection/palm_detector.rs`
  - Load palm detection model
  - Run inference on preprocessed image
  - Return bounding box if palm detected

- [ ] **S1.3.6** Implement HandLandmark in `src/detection/hand_landmark.rs`
  - Load hand landmark model
  - Run inference on cropped hand region
  - Return 21 landmarks as Point3D array

- [ ] **S1.3.7** Implement DetectionPipeline in `src/detection/pipeline.rs`
  - Chain palm detection → hand landmark
  - Return Option<HandLandmarks>
  - Measure and log inference time

- [ ] **S1.3.8** Test detection pipeline standalone
  - Load sample image or use camera frame
  - Verify landmarks are detected
  - Print landmark positions

### S1.4 Basic Mouse Control

- [ ] **S1.4.1** Implement MouseController in `src/actions/mouse.rs`
  - Use enigo for cross-platform control
  - Get screen dimensions from CoreGraphics

- [ ] **S1.4.2** Implement move_to_normalized(x, y)
  - Map normalized coords (0-1) to screen pixels
  - Apply mirror effect (invert X)
  - Move cursor to absolute position

- [ ] **S1.4.3** Implement left_click() and right_click()
  - Use enigo button press/release
  - Add small delay if needed

- [ ] **S1.4.4** Implement scroll(delta_y)
  - Scroll vertically by delta amount
  - Positive = scroll down, negative = scroll up

- [ ] **S1.4.5** Implement coordinate mapper in `src/tracking/mapper.rs`
  - Map hand position to screen position
  - Apply dead zone in center
  - Apply acceleration curve

- [ ] **S1.4.6** Connect pipeline to mouse control in main.rs
  - Camera → Detection → Mouse movement
  - Basic loop without gestures (just pointing)

### S1.5 Debug Window

- [ ] **S1.5.1** Create basic egui window in `src/overlay/window.rs`
  - Use eframe for windowing
  - Transparent, always-on-top window
  - Position in bottom-right corner

- [ ] **S1.5.2** Implement hand skeleton drawing in `src/overlay/hand_viz.rs`
  - Draw 21 landmark points as circles
  - Connect with lines per finger
  - Color-code each finger differently

- [ ] **S1.5.3** Display camera preview in overlay
  - Convert frame to egui texture
  - Show scaled preview

- [ ] **S1.5.4** Add stats display (FPS, latency)
  - Calculate FPS from frame timestamps
  - Show detection latency
  - Display current gesture name

- [ ] **S1.5.5** Implement toggle visibility
  - Track overlay_visible state
  - Hide/show window on command

---

## Sprint 2: Core Features (Semaine 3-4)

### S2.1 Smoothing

- [ ] **S2.1.1** Verify One Euro Filter implementation
  - Run tests: `cargo test one_euro`
  - Adjust default parameters if needed

- [ ] **S2.1.2** Integrate Smoother into tracking pipeline
  - Create Smoother instance in main loop
  - Filter index tip position before mouse move

- [ ] **S2.1.3** Add reset on hand lost
  - Reset filter when hand not detected for N frames
  - Prevents jump when hand reappears

- [ ] **S2.1.4** Make smoothing parameters configurable
  - Read from Config
  - Allow runtime adjustment

- [ ] **S2.1.5** Test smoothing quality
  - Compare with/without smoothing
  - Verify stable at rest, responsive when moving

### S2.2 Gesture Detection

- [ ] **S2.2.1** Verify gesture primitives work
  - Test is_pointing() with sample landmarks
  - Test is_pinching_index() etc.

- [ ] **S2.2.2** Implement GestureDetector.detect()
  - Check all gestures in priority order
  - Return most specific match

- [ ] **S2.2.3** Add swipe history tracking
  - Store last N wrist positions
  - Calculate velocity for swipe detection

- [ ] **S2.2.4** Implement detect_swipe() with history
  - Call from GestureDetector
  - Return SwipeLeft/SwipeRight/None

- [ ] **S2.2.5** Test gesture detection standalone
  - Create test landmarks for each gesture
  - Verify correct detection

- [ ] **S2.2.6** Add gesture confidence scoring
  - Return confidence with gesture type
  - Use for filtering

### S2.3 State Machine

- [ ] **S2.3.1** Verify state machine transitions
  - Write tests for Idle → Detecting → Triggered
  - Test cooldown behavior

- [ ] **S2.3.2** Integrate state machine in main loop
  - Feed detected gesture to state machine
  - Get GestureEvent output

- [ ] **S2.3.3** Handle continuous gestures (Point, Grab)
  - Emit Continued events while holding
  - Track holding duration

- [ ] **S2.3.4** Implement swipe detection in state machine
  - Accumulate position history
  - Trigger swipe on velocity threshold

- [ ] **S2.3.5** Add double-tap detection
  - Track time between PinchIndex events
  - Trigger DoubleClick if fast enough

- [ ] **S2.3.6** Make timing configurable
  - Read hold_duration from config
  - Read cooldown from config

### S2.4 All Actions

- [ ] **S2.4.1** Implement double_click in mouse.rs
  - Two clicks with short delay

- [ ] **S2.4.2** Implement drag_start/drag_end
  - Mouse down on start
  - Mouse up on end

- [ ] **S2.4.3** Implement drag_move
  - Move while button held

- [ ] **S2.4.4** Integrate ActionDispatcher in main loop
  - Convert GestureEvent to Action
  - Execute Action

- [ ] **S2.4.5** Test all mouse actions
  - Click on desktop icon
  - Drag file
  - Scroll page

### S2.5 Keynote Integration

- [ ] **S2.5.1** Test KeynoteController.is_keynote_active()
  - Open Keynote, verify returns true
  - Close Keynote, verify returns false

- [ ] **S2.5.2** Test next_slide/previous_slide
  - Start presentation manually
  - Call functions, verify slides change

- [ ] **S2.5.3** Implement ModeDetector
  - Check active app periodically
  - Switch mode when Keynote presenting

- [ ] **S2.5.4** Connect swipes to Keynote in Presentation mode
  - SwipeLeft → next_slide()
  - SwipeRight → previous_slide()

- [ ] **S2.5.5** Test full Keynote workflow
  - Open Keynote, start presentation
  - Navigate with hand swipes
  - Verify auto mode switch

---

## Sprint 3: Polish & Ship (Semaine 5-6)

### S3.1 Menubar App

- [ ] **S3.1.1** Create menubar icon using tray-icon
  - Load icon from assets
  - Show in system tray

- [ ] **S3.1.2** Build menu using muda
  - Add "Tracking: Active/Paused" toggle
  - Add "Mode: Desktop/Presentation"
  - Add separator
  - Add "Show Overlay" toggle
  - Add "Preferences..." (opens config folder)
  - Add "Quit"

- [ ] **S3.1.3** Connect menu actions to app state
  - Toggle tracking on/off
  - Update menu item state

- [ ] **S3.1.4** Update menu in real-time
  - Show current mode
  - Show hand detected status

- [ ] **S3.1.5** Hide dock icon (LSUIElement)
  - Add to Info.plist
  - Test menubar-only mode

- [ ] **S3.1.6** Add app icon
  - Create or use placeholder icon
  - Set in Cargo.toml/Info.plist

### S3.2 Configuration

- [ ] **S3.2.1** Verify config loading works
  - Run app, check config loaded
  - Modify config, restart, verify changes

- [ ] **S3.2.2** Apply tracking config
  - Use detection_confidence
  - Use tracking_confidence

- [ ] **S3.2.3** Apply smoothing config
  - Use min_cutoff, beta, d_cutoff

- [ ] **S3.2.4** Apply gesture config
  - Use pinch_threshold
  - Use swipe_velocity
  - Use hold_duration, cooldown

- [ ] **S3.2.5** Apply cursor config
  - Use speed multiplier
  - Use acceleration
  - Use dead_zone

- [ ] **S3.2.6** Apply overlay config
  - Use enabled, show_skeleton, etc.
  - Use position, size, opacity

- [ ] **S3.2.7** Add "Preferences" menu item
  - Open config folder in Finder
  - Or open config file in editor

### S3.3 Global Hotkeys

- [ ] **S3.3.1** Setup global-hotkey listener
  - Initialize in main
  - Register shortcuts from config

- [ ] **S3.3.2** Implement toggle shortcut (Cmd+Shift+H)
  - Parse shortcut string
  - Toggle tracking on/off

- [ ] **S3.3.3** Implement overlay shortcut (Cmd+Shift+O)
  - Toggle overlay visibility

- [ ] **S3.3.4** Implement mode switch (Cmd+Shift+M)
  - Toggle Desktop/Presentation

- [ ] **S3.3.5** Handle shortcut conflicts gracefully
  - Log warning if registration fails
  - Continue without hotkey

- [ ] **S3.3.6** Test all hotkeys work globally
  - In different apps
  - When HandFlow not focused

### S3.4 Overlay Polish

- [ ] **S3.4.1** Make overlay click-through
  - Set window level to floating
  - Ignore mouse events

- [ ] **S3.4.2** Add gesture feedback animation
  - Highlight on pinch detected
  - Flash on click triggered

- [ ] **S3.4.3** Position overlay correctly on all screen sizes
  - Get screen dimensions
  - Position in corner with margin

- [ ] **S3.4.4** Add opacity and styling
  - Semi-transparent background
  - Nice colors and fonts

- [ ] **S3.4.5** Memory optimize texture updates
  - Don't recreate texture every frame
  - Reuse buffers

### S3.5 Testing & Bugs

- [ ] **S3.5.1** Test 1 hour continuous usage
  - Monitor CPU, memory
  - Check for crashes

- [ ] **S3.5.2** Test in different lighting conditions
  - Bright, dim, backlit
  - Verify detection works

- [ ] **S3.5.3** Test at different distances
  - 50cm, 1m, 2m
  - Verify detection range

- [ ] **S3.5.4** Fix any crashes or panics
  - Add error handling where needed
  - Use anyhow for error propagation

- [ ] **S3.5.5** Fix memory leaks if any
  - Check Drop implementations
  - Use memory profiler if needed

### S3.6 Documentation

- [ ] **S3.6.1** Complete README with usage instructions
  - Installation steps
  - Usage guide
  - Screenshots/GIFs

- [ ] **S3.6.2** Create INSTALL.md
  - Prerequisites
  - Build from source
  - Download release

- [ ] **S3.6.3** Create GESTURES.md
  - Visual guide to all gestures
  - Troubleshooting tips

- [ ] **S3.6.4** Create TROUBLESHOOTING.md
  - Common issues
  - Permission problems
  - Performance tips

- [ ] **S3.6.5** Add doc comments to public APIs
  - All pub functions documented
  - Examples where helpful

- [ ] **S3.6.6** Create CONTRIBUTING.md
  - How to contribute
  - Code style
  - PR process

### S3.7 Release Build

- [ ] **S3.7.1** Build optimized release binary
  - `cargo build --release`
  - Verify size and performance

- [ ] **S3.7.2** Create .app bundle structure
  - Create Contents/MacOS, Contents/Resources
  - Copy binary and assets

- [ ] **S3.7.3** Create Info.plist
  - Bundle identifier
  - Permissions descriptions
  - LSUIElement

- [ ] **S3.7.4** Test .app bundle launches correctly
  - Double-click to launch
  - Verify permissions prompt

- [ ] **S3.7.5** Create DMG or ZIP for distribution
  - Use create-dmg or zip
  - Include README

- [ ] **S3.7.6** Test on clean Mac (if possible)
  - Fresh install experience
  - Permission flow

- [ ] **S3.7.7** Create GitHub Release
  - Tag v0.1.0
  - Upload binary
  - Write release notes

---

## Summary

| Sprint | Total Tasks | Status |
|--------|-------------|--------|
| Sprint 1 | 30 | ⬜ 0/30 |
| Sprint 2 | 32 | ⬜ 0/32 |
| Sprint 3 | 43 | ⬜ 0/43 |
| **Total** | **105** | **0/105** |

---

## Notes

- Tasks should be completed IN ORDER within each section
- Each task should result in compilable code
- Update PROGRESS.md after each task
- Run `cargo build` to verify after each change
