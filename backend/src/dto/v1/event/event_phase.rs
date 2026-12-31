//! Event lifecycle phase enum derived from `start_at` and `end_at`.

use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

/// Current lifecycle phase of the hackathon event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EventPhase {
    /// Before `start_at`: team and submission writes are closed.
    Upcoming,
    /// In `[start_at, end_at)`: team and submission writes are open.
    Active,
    /// At or after `end_at`: team and submission writes are locked.
    Ended,
}

impl EventPhase {
    /// Computes the event phase for `now` relative to `[start_at, end_at)`.
    pub fn from_window(
        now: DateTime<FixedOffset>,
        start_at: DateTime<FixedOffset>,
        end_at: DateTime<FixedOffset>,
    ) -> Self {
        if now < start_at {
            Self::Upcoming
        } else if now < end_at {
            Self::Active
        } else {
            Self::Ended
        }
    }
}
