//! # HandFlow
//!
//! Hand gesture control for macOS.
//!
//! This is the main entry point of the application.

mod app;
mod camera;
mod detection;
mod tracking;
mod gestures;
mod actions;
mod modes;
mod overlay;
mod config;
mod utils;

use anyhow::Result;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

fn main() -> Result<()> {
    // Initialize logging
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_target(false)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false)
        .init();

    info!("🖐️ HandFlow v{} starting...", env!("CARGO_PKG_VERSION"));

    // Load configuration
    let config = config::load_or_create_default()?;
    info!("Configuration loaded");

    // TODO: Initialize components
    // 1. Camera capture
    // 2. ML detection pipeline
    // 3. Gesture recognizer
    // 4. Action dispatcher
    // 5. Menubar app
    // 6. Overlay window (if enabled)

    info!("HandFlow initialized successfully");
    info!("Press Cmd+Shift+H to toggle tracking");

    // TODO: Run main event loop
    // For now, just print a message
    println!("\n✅ HandFlow MVP - Project structure ready!");
    println!("📋 See PRD.md for full specifications");
    println!("🚀 Start implementing Sprint 1 tasks\n");

    Ok(())
}
