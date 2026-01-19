//! Action execution module.

pub mod types;
pub mod dispatcher;
pub mod mouse;
pub mod keyboard;
pub mod keynote;

pub use types::Action;
pub use dispatcher::ActionDispatcher;
