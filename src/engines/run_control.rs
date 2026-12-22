//! Run control shared by the island and NSGA-II run loops.
//!
//! [`RunClock`] holds the wall-clock limit (`max_duration_secs`) and is the only
//! place in these engines that reads the clock, so the `wasm32` gate lives in one
//! file.

#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

/// Wall-clock limit of one run, checked once per generation boundary.
///
/// On `wasm32` there is no clock: the limit is ignored (with a warning when one is
/// set) and [`expired`](Self::expired) is always `false`.
pub(crate) struct RunClock {
    #[cfg(not(target_arch = "wasm32"))]
    start: Instant,
    #[cfg(not(target_arch = "wasm32"))]
    limit_secs: Option<f64>,
}

impl RunClock {
    /// Starts the clock now. `limit_secs` is `GaConfiguration::max_duration_secs`.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn start(limit_secs: Option<f64>) -> Self {
        RunClock {
            start: Instant::now(),
            limit_secs,
        }
    }

    /// Starts the clock; on `wasm32` only logs that the limit is ignored.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn start(limit_secs: Option<f64>) -> Self {
        if limit_secs.is_some() {
            crate::log_warn!(target: "ga_events", "max_duration_secs is not supported on wasm32 — time limit will be ignored");
        }
        RunClock {}
    }

    /// `true` once the elapsed seconds are at least the limit, with the comparison
    /// `Ga` uses: no limit or a NaN limit never expires, a zero or negative limit
    /// expires on the first check.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn expired(&self) -> bool {
        match self.limit_secs {
            Some(max_secs) => self.start.elapsed().as_secs_f64() >= max_secs,
            None => false,
        }
    }

    /// Always `false` on `wasm32`.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn expired(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn no_limit_never_expires() {
        assert!(!RunClock::start(None).expired());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn zero_and_negative_limits_expire_at_once() {
        assert!(RunClock::start(Some(0.0)).expired());
        assert!(RunClock::start(Some(-1.0)).expired());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn nan_limit_never_expires() {
        assert!(!RunClock::start(Some(f64::NAN)).expired());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn long_limit_does_not_expire() {
        assert!(!RunClock::start(Some(3600.0)).expired());
    }
}
