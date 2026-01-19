//! Mode auto-detection based on active application.

use super::AppMode;
use crate::actions::keynote::KeynoteController;

/// Detects the appropriate mode based on active application
pub struct ModeDetector {
    auto_switch: bool,
    last_mode: AppMode,
}

impl ModeDetector {
    /// Create a new mode detector
    pub fn new(auto_switch: bool) -> Self {
        Self {
            auto_switch,
            last_mode: AppMode::Desktop,
        }
    }

    /// Enable or disable auto-switching
    pub fn set_auto_switch(&mut self, enabled: bool) {
        self.auto_switch = enabled;
    }

    /// Detect the appropriate mode based on current context
    pub fn detect(&mut self) -> AppMode {
        if !self.auto_switch {
            return self.last_mode;
        }

        // Check if Keynote is active and presenting
        let mode = if KeynoteController::is_keynote_active() && KeynoteController::is_presenting() {
            AppMode::Presentation
        } else {
            AppMode::Desktop
        };

        self.last_mode = mode;
        mode
    }

    /// Get the last detected mode
    pub fn last_mode(&self) -> AppMode {
        self.last_mode
    }

    /// Manually set the mode (disables auto for this setting)
    pub fn set_mode(&mut self, mode: AppMode) {
        self.last_mode = mode;
    }
}

impl Default for ModeDetector {
    fn default() -> Self {
        Self::new(true)
    }
}
