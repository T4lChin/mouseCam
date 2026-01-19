//! One Euro Filter implementation for smooth cursor movement.
//!
//! The One Euro Filter is a simple low-pass filter with adaptive cutoff frequency.
//! It provides smooth output when the signal is stable, and quick response when
//! the signal is changing rapidly.
//!
//! Reference: https://cristal.univ-lille.fr/~casiez/1euro/

use std::f32::consts::PI;

/// Low-pass filter with configurable alpha
struct LowPassFilter {
    /// Previous filtered value
    y: Option<f32>,
    /// Smoothing factor (0.0 - 1.0)
    alpha: f32,
}

impl LowPassFilter {
    fn new() -> Self {
        Self { y: None, alpha: 1.0 }
    }

    fn filter(&mut self, x: f32, alpha: f32) -> f32 {
        self.alpha = alpha;

        match self.y {
            Some(y) => {
                let result = alpha * x + (1.0 - alpha) * y;
                self.y = Some(result);
                result
            }
            None => {
                self.y = Some(x);
                x
            }
        }
    }

    fn reset(&mut self) {
        self.y = None;
    }

    fn last_value(&self) -> Option<f32> {
        self.y
    }
}

/// One Euro Filter for 1D signals
pub struct OneEuroFilter {
    /// Minimum cutoff frequency (stability when still)
    min_cutoff: f32,
    /// Speed coefficient (responsiveness when moving)
    beta: f32,
    /// Derivative cutoff frequency
    d_cutoff: f32,
    /// Filter for the signal
    x_filter: LowPassFilter,
    /// Filter for the derivative
    dx_filter: LowPassFilter,
    /// Last timestamp
    last_time: Option<f64>,
}

impl OneEuroFilter {
    /// Create a new One Euro Filter
    ///
    /// # Arguments
    /// * `min_cutoff` - Minimum cutoff frequency (Hz). Lower = more stable, more lag.
    /// * `beta` - Speed coefficient. Higher = more reactive to fast movements.
    /// * `d_cutoff` - Derivative cutoff frequency (Hz). Usually same as min_cutoff.
    pub fn new(min_cutoff: f32, beta: f32, d_cutoff: f32) -> Self {
        Self {
            min_cutoff,
            beta,
            d_cutoff,
            x_filter: LowPassFilter::new(),
            dx_filter: LowPassFilter::new(),
            last_time: None,
        }
    }

    /// Calculate alpha from cutoff frequency and time delta
    fn alpha(cutoff: f32, dt: f32) -> f32 {
        let tau = 1.0 / (2.0 * PI * cutoff);
        1.0 / (1.0 + tau / dt)
    }

    /// Filter a value
    ///
    /// # Arguments
    /// * `x` - Input value
    /// * `timestamp` - Current timestamp (seconds)
    ///
    /// # Returns
    /// Filtered value
    pub fn filter(&mut self, x: f32, timestamp: f64) -> f32 {
        // Calculate time delta
        let dt = match self.last_time {
            Some(last) => (timestamp - last) as f32,
            None => 1.0 / 60.0, // Assume 60fps initially
        };
        self.last_time = Some(timestamp);

        // Clamp dt to reasonable range
        let dt = dt.max(0.001).min(0.1);

        // Estimate derivative
        let dx = match self.x_filter.last_value() {
            Some(prev_x) => (x - prev_x) / dt,
            None => 0.0,
        };

        // Filter the derivative
        let edx = self.dx_filter.filter(dx, Self::alpha(self.d_cutoff, dt));

        // Compute adaptive cutoff based on speed
        let cutoff = self.min_cutoff + self.beta * edx.abs();

        // Filter the signal with adaptive cutoff
        self.x_filter.filter(x, Self::alpha(cutoff, dt))
    }

    /// Reset the filter state
    pub fn reset(&mut self) {
        self.x_filter.reset();
        self.dx_filter.reset();
        self.last_time = None;
    }

    /// Get the minimum cutoff frequency
    pub fn min_cutoff(&self) -> f32 {
        self.min_cutoff
    }

    /// Get the beta (speed coefficient)
    pub fn beta(&self) -> f32 {
        self.beta
    }

    /// Get the derivative cutoff frequency
    pub fn d_cutoff(&self) -> f32 {
        self.d_cutoff
    }
}

/// One Euro Filter for 2D points
pub struct OneEuroFilter2D {
    x_filter: OneEuroFilter,
    y_filter: OneEuroFilter,
}

impl OneEuroFilter2D {
    /// Create a new 2D One Euro Filter
    pub fn new(min_cutoff: f32, beta: f32, d_cutoff: f32) -> Self {
        Self {
            x_filter: OneEuroFilter::new(min_cutoff, beta, d_cutoff),
            y_filter: OneEuroFilter::new(min_cutoff, beta, d_cutoff),
        }
    }

    /// Filter a 2D point
    pub fn filter(&mut self, point: (f32, f32), timestamp: f64) -> (f32, f32) {
        (
            self.x_filter.filter(point.0, timestamp),
            self.y_filter.filter(point.1, timestamp),
        )
    }

    /// Reset the filter state
    pub fn reset(&mut self) {
        self.x_filter.reset();
        self.y_filter.reset();
    }

    /// Get the minimum cutoff frequency
    pub fn min_cutoff(&self) -> f32 {
        self.x_filter.min_cutoff()
    }

    /// Get the beta (speed coefficient)
    pub fn beta(&self) -> f32 {
        self.x_filter.beta()
    }

    /// Get the derivative cutoff frequency
    pub fn d_cutoff(&self) -> f32 {
        self.x_filter.d_cutoff()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_one_euro_filter_stability() {
        let mut filter = OneEuroFilter::new(1.0, 0.007, 1.0);

        // Feed constant values - output should converge to input
        let mut timestamp = 0.0;
        for _ in 0..100 {
            filter.filter(0.5, timestamp);
            timestamp += 1.0 / 60.0;
        }

        let result = filter.filter(0.5, timestamp);
        assert!((result - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_one_euro_filter_responsiveness() {
        let mut filter = OneEuroFilter::new(1.0, 0.5, 1.0);

        // Initialize
        let mut timestamp = 0.0;
        for _ in 0..10 {
            filter.filter(0.0, timestamp);
            timestamp += 1.0 / 60.0;
        }

        // Sudden jump - should respond quickly due to high beta
        let result = filter.filter(1.0, timestamp);
        assert!(result > 0.1); // Should have started moving towards 1.0
    }

    #[test]
    fn test_2d_filter() {
        let mut filter = OneEuroFilter2D::new(1.0, 0.007, 1.0);

        let timestamp = 0.0;
        let (x, y) = filter.filter((0.5, 0.5), timestamp);

        assert!((x - 0.5).abs() < 0.01);
        assert!((y - 0.5).abs() < 0.01);
    }
}
