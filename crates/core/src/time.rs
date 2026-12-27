//! Simulated time.
//!
//! Whole milliseconds since the world began, in a `u64` (about 584 million
//! years of range). Never floating point, and never the wall clock
//! (invariant 02). Agreed for the world model on 2026-12-26
//! (`docs/research/build-gameplan.md`, section 8).

use std::fmt;

/// A moment in simulated time: milliseconds since the world began.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct SimTime(pub u64);

impl SimTime {
    pub const MS_PER_SECOND: u64 = 1_000;
    pub const MS_PER_MINUTE: u64 = 60 * Self::MS_PER_SECOND;
    pub const MS_PER_HOUR: u64 = 60 * Self::MS_PER_MINUTE;
    pub const MS_PER_DAY: u64 = 24 * Self::MS_PER_HOUR;

    pub const START: SimTime = SimTime(0);

    pub fn from_days(days: u64) -> SimTime {
        SimTime(days * Self::MS_PER_DAY)
    }

    /// Day number (0 is the first day) and milliseconds into that day.
    pub fn day_and_ms(self) -> (u64, u64) {
        (self.0 / Self::MS_PER_DAY, self.0 % Self::MS_PER_DAY)
    }

    /// This moment plus `ms`. Panics on overflow rather than wrapping silently.
    pub fn after_ms(self, ms: u64) -> SimTime {
        SimTime(
            self.0
                .checked_add(ms)
                .expect("simulated time overflowed u64 milliseconds"),
        )
    }
}

impl fmt::Display for SimTime {
    /// `day 12 14:10:00.000`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (day, ms) = self.day_and_ms();
        let h = ms / Self::MS_PER_HOUR;
        let m = (ms % Self::MS_PER_HOUR) / Self::MS_PER_MINUTE;
        let s = (ms % Self::MS_PER_MINUTE) / Self::MS_PER_SECOND;
        let rest = ms % Self::MS_PER_SECOND;
        write!(f, "day {day} {h:02}:{m:02}:{s:02}.{rest:03}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_86_400_000_ms() {
        assert_eq!(SimTime::MS_PER_DAY, 86_400_000);
        assert_eq!(SimTime::from_days(1).0, 86_400_000);
    }

    #[test]
    fn displays_day_and_clock() {
        let t = SimTime::from_days(12)
            .after_ms(14 * SimTime::MS_PER_HOUR + 10 * SimTime::MS_PER_MINUTE);
        assert_eq!(t.to_string(), "day 12 14:10:00.000");
    }

    #[test]
    fn a_million_years_fits() {
        let days = 1_000_000u64 * 365;
        assert!(SimTime::from_days(days).0 < u64::MAX);
    }

    #[test]
    fn orders_by_time() {
        assert!(SimTime(5) < SimTime(6));
    }
}
