//! Configuration schema definitions.

use serde::{Deserialize, Serialize};

/// Complete HandFlow configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub general: GeneralConfig,

    #[serde(default)]
    pub tracking: TrackingConfig,

    #[serde(default)]
    pub smoothing: SmoothingConfig,

    #[serde(default)]
    pub gestures: GesturesConfig,

    #[serde(default)]
    pub cursor: CursorConfig,

    #[serde(default)]
    pub modes: ModesConfig,

    #[serde(default)]
    pub overlay: OverlayConfig,

    #[serde(default)]
    pub shortcuts: ShortcutsConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            tracking: TrackingConfig::default(),
            smoothing: SmoothingConfig::default(),
            gestures: GesturesConfig::default(),
            cursor: CursorConfig::default(),
            modes: ModesConfig::default(),
            overlay: OverlayConfig::default(),
            shortcuts: ShortcutsConfig::default(),
        }
    }
}

/// General application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    /// Language (fr, en)
    #[serde(default = "default_language")]
    pub language: String,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            language: default_language(),
        }
    }
}

fn default_language() -> String {
    "fr".to_string()
}

/// Hand tracking settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingConfig {
    /// Minimum confidence for hand detection
    #[serde(default = "default_detection_confidence")]
    pub detection_confidence: f32,

    /// Minimum confidence for hand tracking
    #[serde(default = "default_tracking_confidence")]
    pub tracking_confidence: f32,

    /// Preferred hand (left, right, any)
    #[serde(default = "default_preferred_hand")]
    pub preferred_hand: String,
}

impl Default for TrackingConfig {
    fn default() -> Self {
        Self {
            detection_confidence: default_detection_confidence(),
            tracking_confidence: default_tracking_confidence(),
            preferred_hand: default_preferred_hand(),
        }
    }
}

fn default_detection_confidence() -> f32 { 0.7 }
fn default_tracking_confidence() -> f32 { 0.5 }
fn default_preferred_hand() -> String { "any".to_string() }

/// One Euro Filter smoothing settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmoothingConfig {
    /// Enable smoothing
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Minimum cutoff frequency
    #[serde(default = "default_min_cutoff")]
    pub min_cutoff: f32,

    /// Speed coefficient
    #[serde(default = "default_beta")]
    pub beta: f32,

    /// Derivative cutoff frequency
    #[serde(default = "default_d_cutoff")]
    pub d_cutoff: f32,
}

impl Default for SmoothingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            min_cutoff: default_min_cutoff(),
            beta: default_beta(),
            d_cutoff: default_d_cutoff(),
        }
    }
}

fn default_min_cutoff() -> f32 { 1.0 }
fn default_beta() -> f32 { 0.007 }
fn default_d_cutoff() -> f32 { 1.0 }

/// Gesture detection settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GesturesConfig {
    /// Pinch detection threshold
    #[serde(default = "default_pinch_threshold")]
    pub pinch_threshold: f32,

    /// Swipe velocity threshold
    #[serde(default = "default_swipe_velocity")]
    pub swipe_velocity: f32,

    /// Hold duration to confirm gesture (ms)
    #[serde(default = "default_hold_duration")]
    pub hold_duration: u64,

    /// Cooldown between gestures (ms)
    #[serde(default = "default_cooldown")]
    pub cooldown: u64,
}

impl Default for GesturesConfig {
    fn default() -> Self {
        Self {
            pinch_threshold: default_pinch_threshold(),
            swipe_velocity: default_swipe_velocity(),
            hold_duration: default_hold_duration(),
            cooldown: default_cooldown(),
        }
    }
}

fn default_pinch_threshold() -> f32 { 0.05 }
fn default_swipe_velocity() -> f32 { 0.5 }
fn default_hold_duration() -> u64 { 100 }
fn default_cooldown() -> u64 { 300 }

/// Cursor control settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorConfig {
    /// Cursor speed multiplier
    #[serde(default = "default_speed")]
    pub speed: f32,

    /// Acceleration curve
    #[serde(default = "default_acceleration")]
    pub acceleration: f32,

    /// Dead zone size
    #[serde(default = "default_dead_zone")]
    pub dead_zone: f32,
}

impl Default for CursorConfig {
    fn default() -> Self {
        Self {
            speed: default_speed(),
            acceleration: default_acceleration(),
            dead_zone: default_dead_zone(),
        }
    }
}

fn default_speed() -> f32 { 1.0 }
fn default_acceleration() -> f32 { 1.5 }
fn default_dead_zone() -> f32 { 0.02 }

/// Mode settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModesConfig {
    /// Default mode (desktop, presentation)
    #[serde(default = "default_mode")]
    pub default: String,

    /// Auto-switch mode based on active app
    #[serde(default = "default_true")]
    pub auto_switch: bool,
}

impl Default for ModesConfig {
    fn default() -> Self {
        Self {
            default: default_mode(),
            auto_switch: true,
        }
    }
}

fn default_mode() -> String { "desktop".to_string() }

/// Overlay settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayConfig {
    /// Show overlay on startup
    #[serde(default = "default_false")]
    pub enabled: bool,

    /// Show hand skeleton
    #[serde(default = "default_true")]
    pub show_skeleton: bool,

    /// Show gesture name
    #[serde(default = "default_true")]
    pub show_gesture: bool,

    /// Show stats (FPS, latency)
    #[serde(default = "default_true")]
    pub show_stats: bool,

    /// Overlay opacity
    #[serde(default = "default_opacity")]
    pub opacity: f32,

    /// Position (top_left, top_right, bottom_left, bottom_right)
    #[serde(default = "default_position")]
    pub position: String,

    /// Size [width, height]
    #[serde(default = "default_size")]
    pub size: [u32; 2],
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            show_skeleton: true,
            show_gesture: true,
            show_stats: true,
            opacity: default_opacity(),
            position: default_position(),
            size: default_size(),
        }
    }
}

fn default_opacity() -> f32 { 0.8 }
fn default_position() -> String { "bottom_right".to_string() }
fn default_size() -> [u32; 2] { [320, 240] }

/// Keyboard shortcuts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutsConfig {
    /// Toggle tracking
    #[serde(default = "default_toggle_shortcut")]
    pub toggle: String,

    /// Toggle overlay
    #[serde(default = "default_overlay_shortcut")]
    pub overlay: String,

    /// Switch mode
    #[serde(default = "default_switch_mode_shortcut")]
    pub switch_mode: String,
}

impl Default for ShortcutsConfig {
    fn default() -> Self {
        Self {
            toggle: default_toggle_shortcut(),
            overlay: default_overlay_shortcut(),
            switch_mode: default_switch_mode_shortcut(),
        }
    }
}

fn default_toggle_shortcut() -> String { "cmd+shift+h".to_string() }
fn default_overlay_shortcut() -> String { "cmd+shift+o".to_string() }
fn default_switch_mode_shortcut() -> String { "cmd+shift+m".to_string() }

// Helper functions
fn default_true() -> bool { true }
fn default_false() -> bool { false }
