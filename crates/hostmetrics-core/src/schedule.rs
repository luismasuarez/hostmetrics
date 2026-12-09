//! Backoff policy for collectors that keep failing.

use std::time::Duration;

/// Consecutive failures after which a collector is disabled until restart.
pub const DEFAULT_MAX_CONSECUTIVE_FAILURES: u32 = 10;
/// First retry delay.
pub const DEFAULT_BASE_DELAY: Duration = Duration::from_secs(1);
/// Upper bound for retry delays.
pub const DEFAULT_MAX_DELAY: Duration = Duration::from_secs(60);

/// Exponential backoff with a cap and a disable threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backoff {
    base: Duration,
    max: Duration,
    max_consecutive_failures: u32,
}

impl Backoff {
    /// Creates a backoff policy.
    ///
    /// A zero base delay is treated as one millisecond to keep the sampler
    /// loop from spinning.
    pub fn new(base: Duration, max: Duration, max_consecutive_failures: u32) -> Self {
        let base = if base.is_zero() {
            Duration::from_millis(1)
        } else {
            base
        };
        let max = max.max(base);
        Self {
            base,
            max,
            max_consecutive_failures: max_consecutive_failures.max(1),
        }
    }

    /// Returns the delay before the next attempt after `failures` consecutive
    /// failures (`failures` is at least one).
    pub fn delay(&self, failures: u32) -> Duration {
        let exponent = failures.saturating_sub(1).min(16);
        let factor = 1_u32 << exponent;
        self.base.saturating_mul(factor).min(self.max)
    }

    /// Returns whether failures reached the disable threshold.
    pub fn is_disabled(&self, failures: u32) -> bool {
        failures >= self.max_consecutive_failures
    }

    /// Returns the disable threshold.
    pub fn max_consecutive_failures(&self) -> u32 {
        self.max_consecutive_failures
    }
}

impl Default for Backoff {
    fn default() -> Self {
        Self::new(
            DEFAULT_BASE_DELAY,
            DEFAULT_MAX_DELAY,
            DEFAULT_MAX_CONSECUTIVE_FAILURES,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_from_the_base_and_caps() {
        let backoff = Backoff::default();
        assert_eq!(backoff.delay(1), Duration::from_secs(1));
        assert_eq!(backoff.delay(2), Duration::from_secs(2));
        assert_eq!(backoff.delay(3), Duration::from_secs(4));
        assert_eq!(backoff.delay(6), Duration::from_secs(32));
        assert_eq!(backoff.delay(7), Duration::from_secs(60));
        assert_eq!(backoff.delay(60), Duration::from_secs(60));
    }

    #[test]
    fn disables_after_the_threshold() {
        let backoff = Backoff::default();
        assert!(!backoff.is_disabled(9));
        assert!(backoff.is_disabled(10));
    }

    #[test]
    fn tolerates_degenerate_configuration() {
        let backoff = Backoff::new(Duration::ZERO, Duration::ZERO, 0);
        assert_eq!(backoff.delay(1), Duration::from_millis(1));
        assert!(backoff.is_disabled(1));
    }
}
