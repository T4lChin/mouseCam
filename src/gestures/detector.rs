//! Gesture detection from hand landmarks.

use super::types::GestureType;
use super::primitives;
use crate::tracking::HandLandmarks;

/// Configuration for gesture detection
#[derive(Debug, Clone)]
pub struct GestureConfig {
    /// Distance threshold for pinch detection (normalized)
    pub pinch_threshold: f32,

    /// Velocity threshold for swipe detection
    pub swipe_velocity: f32,

    /// Minimum duration to confirm gesture (ms)
    pub hold_duration_ms: u64,

    /// Cooldown between same gesture triggers (ms)
    pub cooldown_ms: u64,
}

impl Default for GestureConfig {
    fn default() -> Self {
        Self {
            pinch_threshold: 0.05,
            swipe_velocity: 0.5,
            hold_duration_ms: 100,
            cooldown_ms: 300,
        }
    }
}

/// Gesture detector that recognizes gestures from landmarks
pub struct GestureDetector {
    config: GestureConfig,
}

impl GestureDetector {
    /// Create a new gesture detector with default config
    pub fn new() -> Self {
        Self {
            config: GestureConfig::default(),
        }
    }

    /// Create a new gesture detector with custom config
    pub fn with_config(config: GestureConfig) -> Self {
        Self { config }
    }

    /// Detect the current gesture from landmarks
    ///
    /// This performs instantaneous detection. For temporal
    /// filtering (hold duration, cooldown), use GestureStateMachine.
    pub fn detect(&self, landmarks: &HandLandmarks) -> GestureType {
        // Check pinch gestures first (most specific)
        if primitives::is_pinching_index(landmarks, self.config.pinch_threshold) {
            return GestureType::PinchIndex;
        }

        if primitives::is_pinching_middle(landmarks, self.config.pinch_threshold) {
            return GestureType::PinchMiddle;
        }

        if primitives::is_pinching_ring(landmarks, self.config.pinch_threshold) {
            return GestureType::PinchRing;
        }

        // Check grab (fist)
        if primitives::is_grabbing(landmarks) {
            return GestureType::Grab;
        }

        // Check scroll pose (index + middle extended)
        if primitives::is_scroll_pose(landmarks) {
            return GestureType::Scroll;
        }

        // Check point (index extended, others folded)
        if primitives::is_pointing(landmarks) {
            return GestureType::Point;
        }

        // Check if hand is open (potential release after grab)
        if primitives::is_open_hand(landmarks) {
            return GestureType::Release;
        }

        GestureType::None
    }

    /// Get the current configuration
    pub fn config(&self) -> &GestureConfig {
        &self.config
    }

    /// Update the configuration
    pub fn set_config(&mut self, config: GestureConfig) {
        self.config = config;
    }
}

impl Default for GestureDetector {
    fn default() -> Self {
        Self::new()
    }
}
