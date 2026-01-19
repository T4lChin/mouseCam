//! Operation modes (Desktop, Presentation).

pub mod desktop;
pub mod presentation;
pub mod detector;

/// Application operating mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    /// Normal desktop usage
    Desktop,

    /// Presentation mode (Keynote active)
    Presentation,
}

impl Default for AppMode {
    fn default() -> Self {
        AppMode::Desktop
    }
}

impl AppMode {
    /// Get mode name
    pub fn name(&self) -> &'static str {
        match self {
            AppMode::Desktop => "Desktop",
            AppMode::Presentation => "Presentation",
        }
    }

    /// Toggle to the other mode
    pub fn toggle(&self) -> AppMode {
        match self {
            AppMode::Desktop => AppMode::Presentation,
            AppMode::Presentation => AppMode::Desktop,
        }
    }
}

impl std::fmt::Display for AppMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}
