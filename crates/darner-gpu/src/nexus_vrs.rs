//! NEXUS 1.1 experimental Tier 1 VRS. Based on the host VRS approach in
//! VIctory-Hydra-main/crates/victory-gpu/src/vrs.rs (GPL-3.0-or-later).
//! No title offsets; no shading-rate image or extra GPU resources.
use std::sync::{OnceLock, atomic::{AtomicU8, AtomicU64, Ordering::Relaxed}};
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode { Off, Vertical, Horizontal, Coarse, Adaptive }
fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("DARNER_NEXUS_VRS").as_deref() {
        Ok("1x2") => Mode::Vertical, Ok("2x1") => Mode::Horizontal,
        Ok("2x2") => Mode::Coarse, Ok("auto") => Mode::Adaptive,
        _ => Mode::Off,
    })
}
// Adaptive mode starts with the conservative rate. Only the existing eligible
// passes are affected, and every scope still restores 1x1 on drop.
static ADAPTIVE_RATE: AtomicU8 = AtomicU8::new(1);
static CAPABILITY: AtomicU8 = AtomicU8::new(0); // 0 pending, 1 unsupported, 2 supported
static WINDOW_SCOPES: AtomicU64 = AtomicU64::new(0);
fn rate() -> Option<D3D12_SHADING_RATE> {
    match mode() {
        Mode::Off => None,
        Mode::Vertical => Some(D3D12_SHADING_RATE_1X2),
        Mode::Horizontal => Some(D3D12_SHADING_RATE_2X1),
        Mode::Coarse => Some(D3D12_SHADING_RATE_2X2),
        Mode::Adaptive => match ADAPTIVE_RATE.load(Relaxed) {
            0 => None, 1 => Some(D3D12_SHADING_RATE_1X2), _ => Some(D3D12_SHADING_RATE_2X2),
        },
    }
}
pub(crate) fn enabled() -> bool { rate().is_some() }
pub(crate) fn requested() -> bool { mode() != Mode::Off }
fn rate_name() -> &'static str {
    match rate() {
        None => "1x1", Some(r) if r == D3D12_SHADING_RATE_1X2 => "1x2",
        Some(r) if r == D3D12_SHADING_RATE_2X1 => "2x1", Some(_) => "2x2",
    }
}
pub(crate) fn hud() -> String {
    match CAPABILITY.load(Relaxed) {
        0 => "PENDING".into(), 1 => "UNSUPPORTED".into(),
        _ => format!("{} / {}", rate_name(), WINDOW_SCOPES.load(Relaxed)),
    }
}
// Pure hysteresis policy: change at most once per two high or five low windows.
// At a 30 FPS cap, a short/idle window restores quality instead of chasing FPS.
// The GPU busy value is the host queue-clock estimate, not a GPU hardware counter.
#[derive(Default)]
struct Control { high: u8, low: u8 }
impl Control {
    fn step(&mut self, current: u8, ms: f64, busy: f64, draws: f64) -> u8 {
        if !ms.is_finite() || !busy.is_finite() || draws < 100.0 {
            self.high = 0; self.low = 0; return current;
        }
        if ms > 35.0 && busy >= 0.85 {
            self.low = 0; self.high = self.high.saturating_add(1);
            if self.high >= 2 { self.high = 0; return (current + 1).min(2); }
        } else if ms <= 34.0 && busy <= 0.70 {
            self.high = 0; self.low = self.low.saturating_add(1);
            if self.low >= 5 { self.low = 0; return current.saturating_sub(1); }
        } else { self.high = 0; self.low = 0; }
        current
    }
}
/// Called by the existing once-per-second frame meter, independently of COPY admission.
pub(crate) fn observe(ms: f64, idle_ms: f64, draws: f64, frames: f64) {
    if !requested() && !crate::nexus_governor::enabled() { return; }
    static PREV: AtomicU64 = AtomicU64::new(0);
    static CONTROL: std::sync::Mutex<Control> = std::sync::Mutex::new(Control { high: 0, low: 0 });
    let count = scopes();
    let delta = count.saturating_sub(PREV.swap(count, Relaxed));
    WINDOW_SCOPES.store(delta, Relaxed);
    let busy = if ms > 0.0 { (1.0 - idle_ms / ms).clamp(0.0, 1.0) } else { 0.0 };
    if crate::nexus_governor::enabled() {
        if let Some(rate) = crate::nexus_governor::observe(ms, idle_ms, draws, frames,
            mode() == Mode::Adaptive, CAPABILITY.load(Relaxed), delta) {
            ADAPTIVE_RATE.store(rate, Relaxed);
        }
    } else if mode() == Mode::Adaptive && CAPABILITY.load(Relaxed) == 2 {
        if let Ok(mut c) = CONTROL.lock() {
            let old = ADAPTIVE_RATE.load(Relaxed);
            ADAPTIVE_RATE.store(c.step(old, ms, busy, draws), Relaxed);
        }
    }
    tracing::info!(rate = rate_name(), capability = CAPABILITY.load(Relaxed), scopes_window = delta,
        frame_ms = ms, busy_estimate = busy, draws_per_frame = draws, "NEXUS VRS window");
}
#[cfg(test)]
mod tests {
    use super::Control;
    #[test] fn raises_only_after_two_gpu_bound_windows() {
        let mut c=Control::default(); assert_eq!(c.step(1,44.0,0.93,3000.0),1);
        assert_eq!(c.step(1,44.0,0.93,3000.0),2);
    }
    #[test] fn cpu_bound_or_menu_does_not_raise() {
        let mut c=Control::default(); for _ in 0..10 { assert_eq!(c.step(1,50.0,0.4,3000.0),1); assert_eq!(c.step(1,50.0,0.99,10.0),1); }
    }
    #[test] fn restores_quality_slowly() {
        let mut c=Control::default(); for _ in 0..4 { assert_eq!(c.step(2,33.0,0.6,3000.0),2); }
        assert_eq!(c.step(2,33.0,0.6,3000.0),1);
    }
}
fn supported() -> bool {
    static SUPPORTED: OnceLock<bool> = OnceLock::new();
    let Some(host) = crate::host::host_made() else { return false };
    *SUPPORTED.get_or_init(|| {
        let mut o = D3D12_FEATURE_DATA_D3D12_OPTIONS6::default();
        // SAFETY: sized plain-data feature query on the current host device.
        let ok = unsafe { host.device.CheckFeatureSupport(
            D3D12_FEATURE_D3D12_OPTIONS6, (&raw mut o).cast(),
            size_of::<D3D12_FEATURE_DATA_D3D12_OPTIONS6>() as u32,
        ) }.is_ok() && o.VariableShadingRateTier.0 >= 1;
        CAPABILITY.store(if ok { 2 } else { 1 }, Relaxed);
        tracing::info!(supported = ok, tier = o.VariableShadingRateTier.0, "NEXUS VRS capability");
        ok
    })
}
static SCOPES: AtomicU64 = AtomicU64::new(0);
pub(crate) fn scopes() -> u64 { SCOPES.load(Relaxed) }

/// Restores full shading immediately after one eligible draw/indirect call.
/// Does not change the title's geometry, dispatches, or pipeline cache keys.
pub(crate) struct Scope(ID3D12GraphicsCommandList5);
impl Scope {
    pub(crate) fn begin(list: &crate::host::HostList) -> Option<Self> {
        let rate = rate()?;
        if !supported() { return None; }
        let l5 = list.list.cast::<ID3D12GraphicsCommandList5>().ok()?;
        // SAFETY: callers are recording an open direct graphics list, and
        // feature support was queried. Null combiners use the default.
        unsafe { l5.RSSetShadingRate(rate, None); }
        SCOPES.fetch_add(1, Relaxed);
        Some(Self(l5))
    }
}
impl Drop for Scope {
    fn drop(&mut self) {
        // SAFETY: the scope ends before any other draw, list close or reset.
        unsafe { self.0.RSSetShadingRate(D3D12_SHADING_RATE_1X1, None); }
    }
}
