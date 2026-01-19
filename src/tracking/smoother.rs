//! Cursor smoothing using One Euro Filter.

use crate::utils::one_euro::OneEuroFilter2D;
use super::Point3D;

/// Smoother for hand tracking data
pub struct Smoother {
    /// Filter for the cursor position (index tip)
    cursor_filter: OneEuroFilter2D,

    /// Whether smoothing is enabled
    enabled: bool,
}

impl Smoother {
    /// Create a new smoother with default parameters
    pub fn new() -> Self {
        Self::with_params(1.0, 0.007, 1.0)
    }

    /// Create a new smoother with custom One Euro Filter parameters
    ///
    /// # Arguments
    /// * `min_cutoff` - Minimum cutoff frequency (stability)
    /// * `beta` - Speed coefficient (responsiveness)
    /// * `d_cutoff` - Derivative cutoff frequency
    pub fn with_params(min_cutoff: f32, beta: f32, d_cutoff: f32) -> Self {
        Self {
            cursor_filter: OneEuroFilter2D::new(min_cutoff, beta, d_cutoff),
            enabled: true,
        }
    }

    /// Enable or disable smoothing
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Smooth a cursor position
    ///
    /// # Arguments
    /// * `point` - Raw point from detection
    /// * `timestamp` - Current timestamp
    ///
    /// # Returns
    /// Smoothed point
    pub fn smooth(&mut self, point: &Point3D, timestamp: f64) -> Point3D {
        if !self.enabled {
            return *point;
        }

        let (x, y) = self.cursor_filter.filter((point.x, point.y), timestamp);
        Point3D::new(x, y, point.z)
    }

    /// Reset the filter state (call when hand is lost)
    pub fn reset(&mut self) {
        self.cursor_filter = OneEuroFilter2D::new(
            self.cursor_filter.min_cutoff(),
            self.cursor_filter.beta(),
            self.cursor_filter.d_cutoff(),
        );
    }
}

impl Default for Smoother {
    fn default() -> Self {
        Self::new()
    }
}
