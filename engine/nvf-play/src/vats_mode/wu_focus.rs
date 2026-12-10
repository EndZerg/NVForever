//! Manual WU Bullet Time. The existing VATS clock hook reads the requested scale.

#[derive(Debug)]
pub(super) struct Focus {
    scale: f32,
    duration: f64,
    recovery: f64,
    remaining: f64,
    active: bool,
    travel_serial: Option<u64>,
}

impl Focus {
    /// Scale, seconds of slow motion from full, seconds to recover from empty.
    pub(super) fn parse(text: &str) -> Option<Self> {
        let mut fields = text.split(',').map(str::trim);
        let scale = fields.next()?.parse::<f32>().ok()?;
        let duration = fields.next()?.parse::<f64>().ok()?;
        let recovery = fields.next()?.parse::<f64>().ok()?;
        if fields.next().is_some() || scale <= 0.0 || scale >= 1.0 || !scale.is_finite()
            || duration <= 0.0 || !duration.is_finite() || recovery <= 0.0 || !recovery.is_finite()
        {
            return None;
        }
        Some(Self { scale, duration, recovery, remaining: 1.0, active: false, travel_serial: None })
    }

    pub(super) fn tick(&mut self, dt: f64, toggle: bool, allowed: bool, travel_serial: u64) {
        let travelled = self.travel_serial.replace(travel_serial).is_some_and(|old| old != travel_serial);
        if travelled || !allowed {
            self.active = false;
            return;
        }
        if toggle {
            self.active = !self.active && self.remaining > 0.0;
        }
        if dt > 0.0 && dt.is_finite() {
            if self.active {
                self.remaining = (self.remaining - dt / self.duration).max(0.0);
                self.active = self.remaining > 0.0;
            } else {
                self.remaining = (self.remaining + dt / self.recovery).min(1.0);
            }
        }
    }

    pub(super) fn active(&self) -> bool {
        self.active
    }

    pub(super) fn percent(&self) -> f64 {
        self.remaining * 100.0
    }

    pub(super) fn scale(&self) -> f32 {
        if self.active { self.scale } else { 1.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_uses_real_time_and_needs_a_new_press_after_exhaustion_or_travel() {
        // Test values only. Focus costs and speed are not established balance.
        let mut focus = Focus::parse("0.5, 2, 4").unwrap();
        focus.tick(1.0, true, true, 0);
        assert_eq!(focus.scale(), 0.5);
        assert_eq!(focus.percent(), 50.0);
        focus.tick(1.0, false, true, 0);
        assert!(!focus.active());
        assert_eq!(focus.percent(), 0.0);
        focus.tick(2.0, false, true, 0);
        assert_eq!(focus.scale(), 1.0);
        assert_eq!(focus.percent(), 50.0);
        focus.tick(0.0, true, true, 0);
        assert!(focus.active());
        focus.tick(0.0, true, true, 1);
        assert!(!focus.active());
        assert_eq!(focus.percent(), 50.0);
    }

    #[test]
    fn focus_cancels_without_draining_or_recharging_during_blocked_context() {
        let mut focus = Focus::parse("0.5,2,4").unwrap();
        focus.tick(1.0, true, true, 0);
        focus.tick(60.0, false, false, 0);
        assert!(!focus.active());
        assert_eq!(focus.percent(), 50.0);
        focus.tick(0.0, false, true, 0);
        assert!(!focus.active());
        for invalid in ["", "1,2,4", "0,2,4", "NaN,2,4", "0.5,inf,4", "0.5,2,-1", "0.5,2,4,0"] {
            assert!(Focus::parse(invalid).is_none());
        }
    }
}
