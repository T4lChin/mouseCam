//! Gesture state machine for temporal filtering.

use super::types::GestureType;
use std::time::{Duration, Instant};

/// States of the gesture state machine
#[derive(Debug, Clone)]
pub enum GestureState {
    /// Waiting for gesture input
    Idle,

    /// Gesture detected, waiting for confirmation
    Detecting {
        gesture: GestureType,
        started_at: Instant,
    },

    /// Gesture confirmed and triggered
    Triggered {
        gesture: GestureType,
    },

    /// Continuous gesture in progress (drag, scroll)
    Holding {
        gesture: GestureType,
        since: Instant,
    },

    /// Cooldown after gesture to prevent rapid-fire
    Cooldown {
        last_gesture: GestureType,
        until: Instant,
    },
}

/// Events emitted by the state machine
#[derive(Debug, Clone)]
pub enum GestureEvent {
    /// Gesture started
    Started(GestureType),

    /// Continuous gesture update
    Continued(GestureType),

    /// Gesture ended
    Ended(GestureType),
}

/// State machine for gesture recognition with temporal filtering
pub struct GestureStateMachine {
    state: GestureState,
    hold_duration: Duration,
    cooldown_duration: Duration,
}

impl GestureStateMachine {
    /// Create a new state machine with default timing
    pub fn new() -> Self {
        Self {
            state: GestureState::Idle,
            hold_duration: Duration::from_millis(100),
            cooldown_duration: Duration::from_millis(300),
        }
    }

    /// Create a new state machine with custom timing
    pub fn with_timing(hold_duration_ms: u64, cooldown_ms: u64) -> Self {
        Self {
            state: GestureState::Idle,
            hold_duration: Duration::from_millis(hold_duration_ms),
            cooldown_duration: Duration::from_millis(cooldown_ms),
        }
    }

    /// Update the state machine with a new detected gesture
    ///
    /// Returns an event if the state transition produces one
    pub fn update(&mut self, detected: GestureType) -> Option<GestureEvent> {
        let now = Instant::now();

        match &self.state {
            GestureState::Idle => {
                if detected != GestureType::None {
                    self.state = GestureState::Detecting {
                        gesture: detected,
                        started_at: now,
                    };
                }
                None
            }

            GestureState::Detecting { gesture, started_at } => {
                if detected == *gesture {
                    // Same gesture, check if hold duration passed
                    if now.duration_since(*started_at) >= self.hold_duration {
                        let g = *gesture;
                        self.state = GestureState::Triggered { gesture: g };
                        Some(GestureEvent::Started(g))
                    } else {
                        None
                    }
                } else {
                    // Different gesture or no gesture, reset
                    self.state = GestureState::Idle;
                    None
                }
            }

            GestureState::Triggered { gesture } => {
                let g = *gesture;
                if g.is_continuous() {
                    // Transition to holding for continuous gestures
                    self.state = GestureState::Holding {
                        gesture: g,
                        since: now,
                    };
                    None
                } else {
                    // Discrete gesture, go to cooldown
                    self.state = GestureState::Cooldown {
                        last_gesture: g,
                        until: now + self.cooldown_duration,
                    };
                    None
                }
            }

            GestureState::Holding { gesture, .. } => {
                let g = *gesture;
                if detected == g {
                    // Still holding, emit continued event
                    Some(GestureEvent::Continued(g))
                } else {
                    // Gesture ended
                    self.state = GestureState::Cooldown {
                        last_gesture: g,
                        until: now + self.cooldown_duration,
                    };
                    Some(GestureEvent::Ended(g))
                }
            }

            GestureState::Cooldown { until, .. } => {
                if now >= *until {
                    self.state = GestureState::Idle;
                }
                None
            }
        }
    }

    /// Get the current state
    pub fn state(&self) -> &GestureState {
        &self.state
    }

    /// Reset the state machine to idle
    pub fn reset(&mut self) {
        self.state = GestureState::Idle;
    }

    /// Check if currently in a holding state
    pub fn is_holding(&self) -> bool {
        matches!(self.state, GestureState::Holding { .. })
    }

    /// Get the currently active gesture (if any)
    pub fn active_gesture(&self) -> Option<GestureType> {
        match &self.state {
            GestureState::Triggered { gesture } => Some(*gesture),
            GestureState::Holding { gesture, .. } => Some(*gesture),
            _ => None,
        }
    }
}

impl Default for GestureStateMachine {
    fn default() -> Self {
        Self::new()
    }
}
