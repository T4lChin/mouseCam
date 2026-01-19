//! Configuration management.

pub mod schema;
pub mod loader;
pub mod defaults;

pub use schema::Config;
pub use loader::{load_config, load_or_create_default, save_config};
