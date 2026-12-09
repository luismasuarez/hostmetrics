//! Pairing rate limiting.

use std::net::IpAddr;
use std::num::NonZeroU32;

use governor::clock::DefaultClock;
use governor::state::keyed::DefaultKeyedStateStore;
use governor::{Quota, RateLimiter};

/// Pairing attempts allowed per client IP and minute.
pub const PAIR_ATTEMPTS_PER_MINUTE: u32 = 5;

/// Per-IP rate limiter for the unauthenticated pairing endpoint.
pub struct PairRateLimiter {
    limiter: RateLimiter<IpAddr, DefaultKeyedStateStore<IpAddr>, DefaultClock>,
}

impl PairRateLimiter {
    /// Creates a limiter allowing [`PAIR_ATTEMPTS_PER_MINUTE`] attempts per IP.
    pub fn new() -> Self {
        let burst = NonZeroU32::new(PAIR_ATTEMPTS_PER_MINUTE).unwrap_or(NonZeroU32::MIN);
        Self {
            limiter: RateLimiter::keyed(Quota::per_minute(burst)),
        }
    }

    /// Returns whether `ip` may attempt to pair now.
    pub fn check(&self, ip: IpAddr) -> bool {
        self.limiter.check_key(&ip).is_ok()
    }
}

impl Default for PairRateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    #[test]
    fn allows_the_burst_then_rejects() {
        let limiter = PairRateLimiter::new();
        let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
        for _ in 0..PAIR_ATTEMPTS_PER_MINUTE {
            assert!(limiter.check(ip));
        }
        assert!(!limiter.check(ip));
    }

    #[test]
    fn tracks_addresses_independently() {
        let limiter = PairRateLimiter::new();
        let first = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));
        let second = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 2));
        for _ in 0..PAIR_ATTEMPTS_PER_MINUTE {
            assert!(limiter.check(first));
        }
        assert!(!limiter.check(first));
        assert!(limiter.check(second));
    }
}
