//! NEXUS 1.1 upload admission policy, GPL-3.0-or-later.
//! Controls only optional first-upload COPY admission; rejected jobs use upstream path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Tier { #[default] Normal, Guarded, Critical }
#[derive(Default)]
pub(super) struct Controller { tier: Tier, quiet: u8 }
impl Controller {
    pub(super) fn update(&mut self, slow: bool, waited: bool, ram: bool, free_mib: Option<u64>, vram_pct: u64) -> Tier {
        let low = free_mib.is_some_and(|m| m <= 4096);
        let very_low = free_mib.is_some_and(|m| m <= 2048);
        // Physical RAM alone is not evidence that COPY traffic is the bottleneck.
        let wanted = if (ram && vram_pct >= 100) || (very_low && vram_pct >= 95) { Tier::Critical }
            else if (ram && waited) || (low && vram_pct >= 90) || vram_pct >= 95 || (slow && waited) { Tier::Guarded }
            else { Tier::Normal };
        if wanted as u8 > self.tier as u8 {
            self.tier = wanted; self.quiet = 0;
        } else if wanted == self.tier {
            self.quiet = 0;
        } else {
            self.quiet = self.quiet.saturating_add(1);
            if self.quiet >= 5 { self.tier = wanted; self.quiet = 0; }
        }
        self.tier
    }
}
impl Tier {
    pub(super) fn from_u8(x: u8) -> Self { match x { 1 => Self::Guarded, 2 => Self::Critical, _ => Self::Normal } }
    pub(super) fn backlog(self, normal: u64) -> u64 { match self { Self::Normal => normal, Self::Guarded => normal.min(12 << 20), Self::Critical => normal.min(8 << 20) } }
    pub(super) fn gap(self, normal: u64) -> u64 { match self { Self::Normal => normal, Self::Guarded => normal.max(20_000), Self::Critical => normal.max(33_000) } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ram_alone_does_not_throttle() { assert_eq!(Controller::default().update(true,false,true,Some(1500),80),Tier::Normal); }
    #[test] fn early_combined_pressure() { assert_eq!(Controller::default().update(false,false,false,Some(3500),92),Tier::Guarded); }
    #[test] fn missing_sample_is_not_zero_ram() { assert_eq!(Controller::default().update(false,false,false,None,92),Tier::Normal); }
    #[test] fn pressure_enters_immediately_and_recovers_slowly() {
        let mut c=Controller::default();
        assert_eq!(c.update(false,false,true,Some(1900),101),Tier::Critical);
        for _ in 0..4 { assert_eq!(c.update(false,false,false,Some(6000),80),Tier::Critical); }
        assert_eq!(c.update(false,false,false,Some(6000),80),Tier::Normal);
    }
    #[test] fn caps_never_raise_a_limit() { assert_eq!(Tier::Critical.backlog(4<<20),4<<20); assert_eq!(Tier::Guarded.backlog(64<<20),12<<20); }
    #[test] fn persistent_gpu_wait_guards() { assert_eq!(Controller::default().update(true,true,false,None,80),Tier::Guarded); }
}
