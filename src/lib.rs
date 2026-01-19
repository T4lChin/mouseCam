//! # HandFlow Library
//!
//! Core library for hand gesture detection and control.

pub mod app;
pub mod camera;
pub mod detection;
pub mod tracking;
pub mod gestures;
pub mod actions;
pub mod modes;
pub mod overlay;
pub mod config;
pub mod utils;

/// Re-export commonly used types
pub use config::Config;
pub use gestures::GestureType;
pub use tracking::HandLandmarks;
pub use actions::Action;
pub use modes::AppMode;
