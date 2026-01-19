//! Gesture type definitions.

/// Types of gestures recognized by HandFlow
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GestureType {
    /// No gesture detected
    None,

    /// Index finger pointing (cursor control)
    Point,

    /// Thumb + Index pinch (left click)
    PinchIndex,

    /// Thumb + Middle pinch (right click)
    PinchMiddle,

    /// Thumb + Ring pinch (double click)
    PinchRing,

    /// Closed fist (drag start)
    Grab,

    /// Open hand after grab (drag end)
    Release,

    /// Hand swipe to the left (next slide)
    SwipeLeft,

    /// Hand swipe to the right (previous slide)
    SwipeRight,

    /// Index + Middle up with vertical movement (scroll)
    Scroll,
}

impl GestureType {
    /// Check if this gesture is a continuous action (vs discrete)
    pub fn is_continuous(&self) -> bool {
        matches!(self, GestureType::Point | GestureType::Grab | GestureType::Scroll)
    }

    /// Check if this gesture is a click action
    pub fn is_click(&self) -> bool {
        matches!(self,
            GestureType::PinchIndex |
            GestureType::PinchMiddle |
            GestureType::PinchRing
        )
    }

    /// Check if this gesture is a swipe action
    pub fn is_swipe(&self) -> bool {
        matches!(self, GestureType::SwipeLeft | GestureType::SwipeRight)
    }

    /// Get a human-readable name for the gesture
    pub fn name(&self) -> &'static str {
        match self {
            GestureType::None => "None",
            GestureType::Point => "Point",
            GestureType::PinchIndex => "Pinch (Index)",
            GestureType::PinchMiddle => "Pinch (Middle)",
            GestureType::PinchRing => "Pinch (Ring)",
            GestureType::Grab => "Grab",
            GestureType::Release => "Release",
            GestureType::SwipeLeft => "Swipe Left",
            GestureType::SwipeRight => "Swipe Right",
            GestureType::Scroll => "Scroll",
        }
    }
}

impl Default for GestureType {
    fn default() -> Self {
        GestureType::None
    }
}

impl std::fmt::Display for GestureType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}
