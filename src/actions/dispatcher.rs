//! Action dispatcher - routes gestures to actions.

use super::types::Action;
use crate::gestures::GestureType;
use crate::modes::AppMode;

/// Dispatches gestures to appropriate actions based on current mode
pub struct ActionDispatcher {
    current_mode: AppMode,
}

impl ActionDispatcher {
    /// Create a new action dispatcher
    pub fn new() -> Self {
        Self {
            current_mode: AppMode::Desktop,
        }
    }

    /// Set the current mode
    pub fn set_mode(&mut self, mode: AppMode) {
        self.current_mode = mode;
    }

    /// Get the current mode
    pub fn mode(&self) -> AppMode {
        self.current_mode
    }

    /// Map a gesture to an action based on current mode
    pub fn dispatch(&self, gesture: GestureType, cursor_pos: Option<(i32, i32)>) -> Action {
        match self.current_mode {
            AppMode::Desktop => self.dispatch_desktop(gesture, cursor_pos),
            AppMode::Presentation => self.dispatch_presentation(gesture, cursor_pos),
        }
    }

    /// Dispatch gestures in Desktop mode
    fn dispatch_desktop(&self, gesture: GestureType, cursor_pos: Option<(i32, i32)>) -> Action {
        match gesture {
            GestureType::None => Action::Noop,

            GestureType::Point => {
                if let Some((x, y)) = cursor_pos {
                    Action::MoveCursor { x, y }
                } else {
                    Action::Noop
                }
            }

            GestureType::PinchIndex => Action::LeftClick,

            GestureType::PinchMiddle => Action::RightClick,

            GestureType::PinchRing => Action::DoubleClick,

            GestureType::Grab => Action::DragStart,

            GestureType::Release => Action::DragEnd,

            GestureType::Scroll => {
                // Scroll amount would be calculated from movement
                Action::Scroll { delta_y: 0 }
            }

            // Swipes are ignored in Desktop mode
            GestureType::SwipeLeft | GestureType::SwipeRight => Action::Noop,
        }
    }

    /// Dispatch gestures in Presentation mode
    fn dispatch_presentation(&self, gesture: GestureType, cursor_pos: Option<(i32, i32)>) -> Action {
        match gesture {
            GestureType::None => Action::Noop,

            // Cursor control still works in presentation
            GestureType::Point => {
                if let Some((x, y)) = cursor_pos {
                    Action::MoveCursor { x, y }
                } else {
                    Action::Noop
                }
            }

            // Click for interaction
            GestureType::PinchIndex => Action::LeftClick,

            // Swipes for slide navigation
            GestureType::SwipeLeft => Action::KeynoteNextSlide,
            GestureType::SwipeRight => Action::KeynotePreviousSlide,

            // Other gestures are less common in presentation
            GestureType::PinchMiddle => Action::Noop,
            GestureType::PinchRing => Action::Noop,
            GestureType::Grab => Action::Noop,
            GestureType::Release => Action::Noop,
            GestureType::Scroll => Action::Noop,
        }
    }
}

impl Default for ActionDispatcher {
    fn default() -> Self {
        Self::new()
    }
}
