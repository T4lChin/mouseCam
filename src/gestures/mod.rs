//! Gesture recognition module.

pub mod types;
pub mod detector;
pub mod state_machine;
pub mod primitives;

pub use types::GestureType;
pub use detector::GestureDetector;
pub use state_machine::GestureStateMachine;
