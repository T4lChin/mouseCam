//! Application state management.

use crate::modes::AppMode;
use crate::gestures::GestureType;

/// Global application state
#[derive(Debug, Clone)]
pub struct AppState {
    /// Whether hand tracking is currently enabled
    pub tracking_enabled: bool,

    /// Current operating mode
    pub current_mode: AppMode,

    /// Whether a hand is currently detected
    pub hand_detected: bool,

    /// Currently detected gesture
    pub current_gesture: GestureType,

    /// Last error message (if any)
    pub last_error: Option<String>,

    /// Performance metrics
    pub metrics: Metrics,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            tracking_enabled: true,
            current_mode: AppMode::Desktop,
            hand_detected: false,
            current_gesture: GestureType::None,
            last_error: None,
            metrics: Metrics::default(),
        }
    }
}

impl AppState {
    /// Create a new application state
    pub fn new() -> Self {
        Self::default()
    }

    /// Toggle tracking on/off
    pub fn toggle_tracking(&mut self) {
        self.tracking_enabled = !self.tracking_enabled;
    }

    /// Set the current mode
    pub fn set_mode(&mut self, mode: AppMode) {
        self.current_mode = mode;
    }

    /// Update hand detection status
    pub fn set_hand_detected(&mut self, detected: bool) {
        self.hand_detected = detected;
        if !detected {
            self.current_gesture = GestureType::None;
        }
    }

    /// Update the current gesture
    pub fn set_gesture(&mut self, gesture: GestureType) {
        self.current_gesture = gesture;
    }

    /// Record an error
    pub fn set_error(&mut self, error: String) {
        self.last_error = Some(error);
    }

    /// Clear the last error
    pub fn clear_error(&mut self) {
        self.last_error = None;
    }
}

/// Performance metrics
#[derive(Debug, Clone, Default)]
pub struct Metrics {
    /// Current frames per second
    pub fps: f32,

    /// Detection latency in milliseconds
    pub latency_ms: f32,

    /// Detection confidence (0.0-1.0)
    pub detection_confidence: f32,

    /// Total frames processed since start
    pub frames_processed: u64,
}

impl Metrics {
    /// Update FPS measurement
    pub fn update_fps(&mut self, fps: f32) {
        self.fps = fps;
    }

    /// Update latency measurement
    pub fn update_latency(&mut self, latency_ms: f32) {
        self.latency_ms = latency_ms;
    }

    /// Increment frame counter
    pub fn increment_frames(&mut self) {
        self.frames_processed += 1;
    }
}
