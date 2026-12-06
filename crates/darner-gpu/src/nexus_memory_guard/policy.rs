//! Pressure-only guard, independent of a single slow frame.
//! SPDX-License-Identifier: GPL-3.0-or-later
#[derive(Default)]
pub(super) struct Guard {
    high: u8,
    last_sample: Option<u64>,
    last_attempt: Option<u64>,
}
impl Guard {
    /// Called at roughly 1 Hz; three sustained samples and a 15s cooldown.
    pub(super) fn step(&mut self, now: u64, video: Option<[u64; 4]>, world: bool) -> bool {
        if self.last_sample.is_some_and(|t| now.saturating_sub(t) > 3000 || now <= t) {
            self.high = 0;
        }
        self.last_sample = Some(now);
        let high = world && video.is_some_and(|v| v[0] > 0 && u128::from(v[1])*100 >= u128::from(v[0])*90);
        self.high = if high { self.high.saturating_add(1) } else { 0 };
        if self.high < 3 || self.last_attempt.is_some_and(|t| now.saturating_sub(t) < 15_000) {
            return false;
        }
        self.last_attempt = Some(now);
        self.high = 0;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const HIGH: Option<[u64;4]> = Some([6400, 5900, 0, 0]);
    const LOW: Option<[u64;4]> = Some([6400, 5200, 0, 0]);
    #[test] fn sustained_pressure_only() {
        let mut g=Guard::default();
        assert!(!g.step(1000,HIGH,true)); assert!(!g.step(2000,HIGH,true));
        assert!(!g.step(3000,LOW,true)); assert!(!g.step(4000,HIGH,true));
        assert!(!g.step(5000,HIGH,true)); assert!(g.step(6000,HIGH,true));
    }
    #[test] fn cooldown() {
        let mut g=Guard::default();
        for i in 1..=3 { assert_eq!(g.step(i*1000,HIGH,true), i==3); }
        for i in 4..18 { assert!(!g.step(i*1000,HIGH,true)); }
        assert!(g.step(18000,HIGH,true));
    }
    #[test] fn invalid_or_loading_resets() {
        let mut g=Guard::default();
        assert!(!g.step(1000,HIGH,false)); assert!(!g.step(2000,None,true));
        assert!(!g.step(3000,Some([0,1,0,0]),true));
        assert!(!g.step(4000,HIGH,true)); assert!(!g.step(5000,HIGH,true));
        assert!(!g.step(10000,HIGH,true)); assert!(!g.step(11000,HIGH,true));
        assert!(g.step(12000,HIGH,true));
    }
}
