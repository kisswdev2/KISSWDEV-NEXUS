//! KISSWDEV NEXUS 1.5 Beta: closed-loop quality and streaming policy.
//! SPDX-License-Identifier: GPL-3.0-or-later
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Decision {
    pub rate: u8,     // 0: 1x1, 1: 1x2, 2: 2x2
    pub light: u8,    // 0: full, 1: omit optional volume augmentation, 2: omit diffuse too
    pub tex_ms: u8,   // optional indexed-texture pass budget, not a hard deadline
}
impl Default for Decision {
    fn default() -> Self { Self { rate: 1, light: 0, tex_ms: 12 } }
}
#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub mean_ms: f64, pub p95_ms: f64, pub busy: f64, pub texture_ms: f64,
    pub draws: f64, pub frames: u64, pub vrs: bool, pub diffuse: bool,
}
#[derive(Default)]
pub(super) struct Governor {
    pub decision: Decision,
    gpu_high: u8, tex_high: u8, quiet: u8, tex_quiet: u8,
}
impl Governor {
    pub fn step(&mut self, s: Sample, budget: f64) -> &'static str {
        if s.frames < 4 || s.draws < 500.0 || !s.mean_ms.is_finite()
            || !s.p95_ms.is_finite() || !s.busy.is_finite() || !s.texture_ms.is_finite()
            || s.mean_ms <= 0.0 || s.p95_ms <= 0.0 || s.texture_ms < 0.0 {
            self.gpu_high=0; self.tex_high=0; self.quiet=0; self.tex_quiet=0;
            return "WAIT_SAMPLE";
        }
        let slow = s.mean_ms > budget + 1.5 || s.p95_ms > budget + 8.0;
        let gpu_bound = s.busy >= 0.83 && s.mean_ms * s.busy > budget - 3.0;
        let gpu_over = slow && gpu_bound;
        let tex_over = slow && s.texture_ms >= 4.0;
        let quiet = s.mean_ms <= budget + 0.7 && s.p95_ms <= budget + 3.0
            && s.mean_ms * s.busy < budget - 5.0;
        self.gpu_high = if gpu_over { self.gpu_high.saturating_add(1) } else { 0 };
        self.tex_high = if tex_over { self.tex_high.saturating_add(1) } else { 0 };
        self.quiet = if quiet { self.quiet.saturating_add(1) } else { 0 };
        // Recover streaming independently of VRS. Never starve optional uploads indefinitely.
        self.tex_quiet = if !tex_over { self.tex_quiet.saturating_add(1) } else { 0 };
        if self.tex_high >= 2 {
            self.tex_high = 0;
            let next = match self.decision.tex_ms { 12 => 8, 8 => 6, _ => 6 };
            if next != self.decision.tex_ms { self.decision.tex_ms = next; return "STREAM_BUDGET_DOWN"; }
        }
        if self.gpu_high >= 2 {
            self.gpu_high = 0;
            if s.vrs && self.decision.rate < 2 {
                self.decision.rate += 1; return "VRS_UP";
            }
            let max_light = if s.diffuse { 2 } else { 1 };
            if self.decision.light < max_light {
                self.decision.light += 1; return "OPTIONAL_LIGHT_DOWN";
            }
        }
        if self.tex_quiet >= 6 && self.decision.tex_ms < 12 {
            self.tex_quiet = 0;
            self.decision.tex_ms = if self.decision.tex_ms <= 6 { 8 } else { 12 };
            return "STREAM_BUDGET_UP";
        }
        if self.quiet >= 10 {
            self.quiet = 0;
            if self.decision.light > 0 { self.decision.light -= 1; return "OPTIONAL_LIGHT_UP"; }
            if self.decision.rate > 0 { self.decision.rate -= 1; return "VRS_DOWN"; }
        }
        let max_light = if s.diffuse { 2 } else { 1 };
        if gpu_over && (!s.vrs || self.decision.rate == 2) && self.decision.light >= max_light { "GPU_LIMIT" }
        else if gpu_over { "GPU_PRESSURE" } else if tex_over { "STREAM_PRESSURE" }
        else if slow { "OTHER_LIMIT" } else { "HOLD" }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn gpu() -> Sample { Sample {mean_ms:43.7,p95_ms:55.0,busy:0.93,texture_ms:1.0,draws:3900.0,frames:23,vrs:true,diffuse:false} }
    #[test] fn gpu_ladder_then_saturates() {
        let mut g=Governor::default(); let s=gpu();
        assert_eq!(g.step(s,33.333),"GPU_PRESSURE"); assert_eq!(g.step(s,33.333),"VRS_UP");
        assert_eq!(g.decision.rate,2); g.step(s,33.333); assert_eq!(g.step(s,33.333),"OPTIONAL_LIGHT_DOWN");
        for _ in 0..20 { g.step(s,33.333); } assert_eq!(g.decision,Decision{rate:2,light:1,tex_ms:12});
    }
    #[test] fn streaming_pressure_not_gpu() {
        let mut g=Governor::default(); let s=Sample{busy:0.4,texture_ms:9.0,..gpu()};
        for _ in 0..20 { g.step(s,33.333); } assert_eq!(g.decision,Decision{rate:1,light:0,tex_ms:6});
    }
    #[test] fn restore_quality_with_hysteresis() {
        let mut g=Governor::default(); g.decision=Decision{rate:2,light:1,tex_ms:12};
        let s=Sample{mean_ms:33.3,p95_ms:34.0,busy:0.60,..gpu()};
        for _ in 0..9 {g.step(s,33.333);} assert_eq!(g.decision.light,1);
        assert_eq!(g.step(s,33.333),"OPTIONAL_LIGHT_UP");
        for _ in 0..10 {g.step(s,33.333);} assert_eq!(g.decision.rate,1);
    }
    #[test] fn menus_and_missing_data_do_not_change_quality() {
        let mut g=Governor::default(); for _ in 0..20 {g.step(Sample{draws:5.0,..gpu()},33.333); g.step(Sample{p95_ms:f64::NAN,..gpu()},33.333);}
        assert_eq!(g.decision,Decision::default());
    }
    #[test] fn unsupported_vrs_uses_only_optional_lighting() {
        let mut g=Governor::default(); let s=Sample{vrs:false,diffuse:true,..gpu()};
        for _ in 0..10 {g.step(s,33.333);} assert_eq!(g.decision.rate,1); assert_eq!(g.decision.light,2);
    }
    #[test] fn slow_cpu_without_stream_pressure_does_not_lower_graphics() {
        let mut g=Governor::default(); for _ in 0..20 {g.step(Sample{busy:0.4,..gpu()},33.333);} assert_eq!(g.decision,Decision::default());
    }
    #[test] fn streaming_budget_recovers() {
        let mut g=Governor::default(); g.decision.tex_ms=6;
        for _ in 0..12 {g.step(gpu(),33.333);} assert_eq!(g.decision.tex_ms,12);
    }
}
