//! Re-export shim over `cps_host::pacing` for SF1's 60 / 1 Hz board (ADR 0060).

pub use cps_host::pacing::{
    refresh_period, FrameRate, Pacing, PresentStats, EARLY_CREDIT, LOCK_TOLERANCE, MAX_CATCH_UP,
};

/// The 1987 SF1 board's refresh rate (`sf.cpp`: `set_refresh_hz(60)`).
pub const GAME_HZ: u32 = 60;
/// Exact rational refresh rate for SF1.
pub const BOARD_RATE: FrameRate = FrameRate::from_hz(GAME_HZ);

/// The whole multiple `n` of 60 Hz that `refresh_hz` is within
/// [`LOCK_TOLERANCE`] of, if any.
pub fn refresh_multiple(refresh_hz: f64) -> Option<u32> {
    cps_host::pacing::refresh_multiple(refresh_hz, BOARD_RATE)
}

/// SF1 wrapper around [`cps_host::pacing::Pacer`] locked to [`BOARD_RATE`].
#[derive(Clone, Debug)]
pub struct Pacer(cps_host::pacing::Pacer);

impl Pacer {
    pub fn new(pacing: Pacing) -> Self {
        Pacer(cps_host::pacing::Pacer::new(pacing, BOARD_RATE))
    }

    pub fn pacing(&self) -> Pacing {
        self.0.pacing()
    }

    pub fn for_display(vsync: bool, refresh_hz: Option<f64>) -> Self {
        Pacer(cps_host::pacing::Pacer::for_display(
            vsync, refresh_hz, BOARD_RATE,
        ))
    }

    pub fn steps(&mut self, now: std::time::Duration) -> u32 {
        self.0.steps(now)
    }
}

/// Choose pacing for SF1's [`BOARD_RATE`].
pub fn choose(vsync: bool, refresh_hz: Option<f64>) -> Pacing {
    Pacing::choose(vsync, refresh_hz, BOARD_RATE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn simulate(pacing: Pacing, hz: f64, seconds: f64, jitter: Duration) -> (Vec<u32>, u64, u32) {
        let mut pacer = Pacer::new(pacing);
        let period = 1.0 / hz;
        let presents = (seconds * hz).round() as u64;
        let (mut shown, mut frames, mut most) = (Vec::new(), 0, 0);
        for k in 0..presents {
            let mut now = Duration::from_secs_f64(k as f64 * period);
            if k % 2 == 1 {
                now += jitter;
            }
            let steps = pacer.steps(now);
            most = most.max(steps);
            frames += u64::from(steps);
            if steps > 0 {
                shown.push(0);
            }
            *shown.last_mut().expect("the first present steps a frame") += 1;
        }
        shown.pop();
        (shown, frames, most)
    }

    #[test]
    fn board_rate_is_exact_60_hz_and_uses_shared_lock_tolerance() {
        assert_eq!((BOARD_RATE.numerator(), BOARD_RATE.denominator()), (60, 1));
        assert_eq!(choose(true, Some(60.0)), Pacing::EveryNth(1));
        assert_eq!(choose(true, Some(59.94)), Pacing::EveryNth(1));
        assert_eq!(choose(true, Some(120.0)), Pacing::EveryNth(2));
        assert_eq!(choose(true, Some(119.88)), Pacing::EveryNth(2));
        assert_eq!(choose(true, Some(240.0)), Pacing::EveryNth(4));
        assert_eq!(choose(true, Some(144.0)), Pacing::Clock);
        assert_eq!(choose(true, Some(165.0)), Pacing::Clock);
        assert_eq!(choose(true, Some(75.0)), Pacing::Clock);
        assert_eq!(choose(true, Some(30.0)), Pacing::Clock);
        assert_eq!(choose(true, None), Pacing::Clock);
        assert_eq!(choose(false, Some(120.0)), Pacing::Clock);
        // The 0.2% edge, either side.
        assert_eq!(refresh_multiple(120.2), Some(2));
        assert_eq!(refresh_multiple(120.3), None);
        assert_eq!(refresh_multiple(59.94), Some(1));
        assert_eq!(refresh_multiple(59.85), None);
    }

    #[test]
    fn on_a_multiple_of_60_every_frame_is_shown_for_exactly_n_refreshes() {
        for (hz, n) in [(60.0, 1), (120.0, 2), (240.0, 4), (59.94, 1), (360.0, 6)] {
            let pacing = choose(true, Some(hz));
            assert_eq!(pacing, Pacing::EveryNth(n));
            let (shown, frames, most) = simulate(pacing, hz, 10.0, Duration::from_millis(1));
            assert!(shown.iter().all(|&s| s == n), "{hz} Hz: {shown:?}");
            assert_eq!(most, 1, "{hz} Hz");
            assert_eq!(frames, (10.0 * hz).round() as u64 / u64::from(n), "{hz} Hz");
        }
    }

    #[test]
    fn at_144_and_165_hz_the_clock_holds_60_fps() {
        for (hz, cadence) in [(144.0, [2, 3]), (165.0, [2, 3])] {
            let pacing = choose(true, Some(hz));
            assert_eq!(pacing, Pacing::Clock);
            let (shown, frames, most) = simulate(pacing, hz, 10.0, Duration::from_micros(500));
            assert!((599..=601).contains(&frames), "{hz} Hz: {frames} frames in 10 s");
            assert_eq!(most, 1, "{hz} Hz");
            assert!(shown.iter().all(|s| cadence.contains(s)), "{hz} Hz: {shown:?}");
        }
    }
}
