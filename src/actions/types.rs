//! Action type definitions.

/// Actions that can be executed by HandFlow
#[derive(Debug, Clone)]
pub enum Action {
    // ═══════════════════════════════════════════════════════════════════════════
    // MOUSE ACTIONS
    // ═══════════════════════════════════════════════════════════════════════════

    /// Move cursor to absolute position
    MoveCursor { x: i32, y: i32 },

    /// Left mouse click
    LeftClick,

    /// Right mouse click
    RightClick,

    /// Double left click
    DoubleClick,

    /// Start dragging (mouse down)
    DragStart,

    /// Move while dragging
    DragMove { x: i32, y: i32 },

    /// End dragging (mouse up)
    DragEnd,

    /// Scroll vertically
    Scroll { delta_y: i32 },

    // ═══════════════════════════════════════════════════════════════════════════
    // KEYBOARD ACTIONS
    // ═══════════════════════════════════════════════════════════════════════════

    /// Press a single key
    KeyPress { key: String },

    /// Release a key
    KeyRelease { key: String },

    /// Press a key combination (e.g., Cmd+Shift+H)
    KeyCombo { keys: Vec<String> },

    // ═══════════════════════════════════════════════════════════════════════════
    // KEYNOTE ACTIONS
    // ═══════════════════════════════════════════════════════════════════════════

    /// Go to next slide
    KeynoteNextSlide,

    /// Go to previous slide
    KeynotePreviousSlide,

    /// Start presentation
    KeynoteStartPresentation,

    /// Stop presentation
    KeynoteStopPresentation,

    // ═══════════════════════════════════════════════════════════════════════════
    // SYSTEM ACTIONS
    // ═══════════════════════════════════════════════════════════════════════════

    /// Toggle hand tracking on/off
    ToggleTracking,

    /// Switch between modes (Desktop/Presentation)
    SwitchMode,

    /// No operation
    Noop,
}

impl Action {
    /// Check if this action affects the mouse
    pub fn is_mouse_action(&self) -> bool {
        matches!(self,
            Action::MoveCursor { .. } |
            Action::LeftClick |
            Action::RightClick |
            Action::DoubleClick |
            Action::DragStart |
            Action::DragMove { .. } |
            Action::DragEnd |
            Action::Scroll { .. }
        )
    }

    /// Check if this action affects the keyboard
    pub fn is_keyboard_action(&self) -> bool {
        matches!(self,
            Action::KeyPress { .. } |
            Action::KeyRelease { .. } |
            Action::KeyCombo { .. }
        )
    }

    /// Check if this action is a Keynote action
    pub fn is_keynote_action(&self) -> bool {
        matches!(self,
            Action::KeynoteNextSlide |
            Action::KeynotePreviousSlide |
            Action::KeynoteStartPresentation |
            Action::KeynoteStopPresentation
        )
    }

    /// Check if this action is a system action
    pub fn is_system_action(&self) -> bool {
        matches!(self, Action::ToggleTracking | Action::SwitchMode)
    }

    /// Get a human-readable description
    pub fn description(&self) -> String {
        match self {
            Action::MoveCursor { x, y } => format!("Move cursor to ({}, {})", x, y),
            Action::LeftClick => "Left click".to_string(),
            Action::RightClick => "Right click".to_string(),
            Action::DoubleClick => "Double click".to_string(),
            Action::DragStart => "Start drag".to_string(),
            Action::DragMove { x, y } => format!("Drag to ({}, {})", x, y),
            Action::DragEnd => "End drag".to_string(),
            Action::Scroll { delta_y } => format!("Scroll by {}", delta_y),
            Action::KeyPress { key } => format!("Press key: {}", key),
            Action::KeyRelease { key } => format!("Release key: {}", key),
            Action::KeyCombo { keys } => format!("Key combo: {}", keys.join("+")),
            Action::KeynoteNextSlide => "Keynote: Next slide".to_string(),
            Action::KeynotePreviousSlide => "Keynote: Previous slide".to_string(),
            Action::KeynoteStartPresentation => "Keynote: Start presentation".to_string(),
            Action::KeynoteStopPresentation => "Keynote: Stop presentation".to_string(),
            Action::ToggleTracking => "Toggle tracking".to_string(),
            Action::SwitchMode => "Switch mode".to_string(),
            Action::Noop => "No operation".to_string(),
        }
    }
}
