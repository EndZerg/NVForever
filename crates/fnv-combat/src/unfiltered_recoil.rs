//! MW19-inspired single-player game-feel prototype. Original provisional values.
use crate::{data::WeaponStats, spread::ViewKick};

fn seed(w: &WeaponStats, form: u32) -> u32 {
    match w.edid.as_deref().filter(|s| !s.is_empty()) {
        Some(s) => s.bytes().fold(2_166_136_261u32, |h, b| {
            (h ^ u32::from(b.to_ascii_lowercase())).wrapping_mul(16_777_619)
        }),
        None => form,
    }
}

#[derive(Debug, Clone, Default)]
pub struct PatternState {
    weapon: Option<u32>,
    last_time: f32,
    shot: u32,
}

impl PatternState {
    pub fn reset(&mut self) { *self = Self::default(); }

    /// One actual fired shot; returns only the camera impulse, never damage or spread.
    pub fn next(&mut self, w: &WeaponStats, form: u32, time: f32, interval: f32, aiming: bool) -> ViewKick {
        let interval = if interval.is_finite() { interval.max(0.0) } else { 0.0 };
        if self.weapon != Some(form) || !time.is_finite() || time < self.last_time
            || time - self.last_time >= (interval + 0.16).max(0.28)
        {
            self.shot = 0;
        }
        self.weapon = Some(form);
        self.last_time = time;
        let s = seed(w, form);
        let phase = (s & 1023) as f32 * (std::f32::consts::TAU / 1024.0);
        let variation = 0.88 + ((s >> 10) & 255) as f32 * (0.24 / 255.0);
        let weight = if w.weight.is_finite() { w.weight.clamp(1.0, 30.0) } else { 5.0 };
        let base = if w.automatic { 0.70 } else { 1.15 };
        let heft = (1.0 + (weight - 5.0) * 0.012).clamp(0.90, 1.25);
        let index = self.shot.min(4096) as f32;
        let rise = 0.88 + 0.22 * (index / 6.0).min(1.0);
        let ads = if aiming { 0.75 } else { 1.0 };
        let pitch = base * variation * heft * rise * ads;
        let yaw = pitch * (0.16 * (phase + index * 0.44).sin()
            + 0.04 * (phase * 2.0 + index * 1.2).sin());
        self.shot = self.shot.saturating_add(1);
        ViewKick { pitch_deg: pitch, yaw_deg: yaw }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn gun(id: &str) -> WeaponStats {
        WeaponStats { edid: Some(id.into()), automatic: true, weight: 5.0, ..Default::default() }
    }
    #[test]
    fn repeatable_distinct_and_load_order_independent() {
        let w = gun("ExampleA");
        let run = |w: &WeaponStats, form| {
            let mut s = PatternState::default();
            (0..30).map(|i| s.next(w, form, i as f32 * 0.08, 0.08, true)).collect::<Vec<_>>()
        };
        let a = run(&w, 0x01000001);
        assert_eq!(a, run(&w, 0x02000001));
        assert_ne!(a, run(&gun("ExampleB"), 0x01000002));
        assert!(a.iter().all(|k| k.pitch_deg > 0.0 && k.yaw_deg.abs() <= k.pitch_deg * 0.201));
    }
    #[test]
    fn reset_after_rest_switch_and_explicit_reset() {
        let w = gun("ExampleA");
        let mut s = PatternState::default();
        let first = s.next(&w, 1, 0.0, 0.08, false);
        assert_ne!(first, s.next(&w, 1, 0.08, 0.08, false));
        assert_eq!(first, s.next(&w, 1, 1.0, 0.08, false));
        s.next(&gun("ExampleB"), 2, 1.08, 0.08, false);
        assert_eq!(first, s.next(&w, 1, 1.16, 0.08, false));
        s.reset();
        assert_eq!(first, s.next(&w, 1, 1.20, 0.08, false));
    }
    #[test]
    fn ads_reduces_camera_kick() {
        let w = gun("ExampleA");
        let hip = PatternState::default().next(&w, 1, 0.0, 0.08, false);
        let ads = PatternState::default().next(&w, 1, 0.0, 0.08, true);
        assert!((ads.pitch_deg / hip.pitch_deg - 0.75).abs() < 1e-5);
    }
}
