//! Default configuration values.

// Default values are defined in schema.rs using serde defaults
// This file is reserved for additional default-related utilities

/// Default TOML configuration as a string
pub const DEFAULT_CONFIG_TOML: &str = include_str!("../../config/default.toml");
