//! Keynote control via AppleScript.

use anyhow::Result;
use std::process::Command;

/// Controller for Keynote application
pub struct KeynoteController;

impl KeynoteController {
    /// Check if Keynote is the active (frontmost) application
    pub fn is_keynote_active() -> bool {
        let script = r#"
            tell application "System Events"
                set frontApp to name of first application process whose frontmost is true
                return frontApp is "Keynote"
            end tell
        "#;

        Self::run_applescript(script)
            .map(|s| s.trim() == "true")
            .unwrap_or(false)
    }

    /// Check if Keynote is currently presenting
    pub fn is_presenting() -> bool {
        let script = r#"
            tell application "Keynote"
                if playing then
                    return true
                else
                    return false
                end if
            end tell
        "#;

        Self::run_applescript(script)
            .map(|s| s.trim() == "true")
            .unwrap_or(false)
    }

    /// Go to the next slide
    pub fn next_slide() -> Result<()> {
        Self::run_applescript(r#"tell application "Keynote" to show next"#)?;
        Ok(())
    }

    /// Go to the previous slide
    pub fn previous_slide() -> Result<()> {
        Self::run_applescript(r#"tell application "Keynote" to show previous"#)?;
        Ok(())
    }

    /// Start the presentation from the first slide
    pub fn start_presentation() -> Result<()> {
        let script = r#"
            tell application "Keynote"
                activate
                start front document from first slide of front document
            end tell
        "#;
        Self::run_applescript(script)?;
        Ok(())
    }

    /// Stop the current presentation
    pub fn stop_presentation() -> Result<()> {
        Self::run_applescript(r#"tell application "Keynote" to stop front document"#)?;
        Ok(())
    }

    /// Run an AppleScript and return the output
    fn run_applescript(script: &str) -> Result<String> {
        let output = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output()?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            let error = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("AppleScript error: {}", error)
        }
    }
}
