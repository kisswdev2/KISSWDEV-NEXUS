//! NEXUS 1.5 Beta real-time frame budget governor. GPL-3.0-or-later.
//! Host-only control: no title memory writes, no dropping original draw/dispatch calls.
mod policy;
use policy::{Governor, Sample};
use std::sync::{Mutex, OnceLock, atomic::{AtomicU8, AtomicU64, Ordering::Relaxed}};
static LIGHT: AtomicU8 = AtomicU8::new(0);
static TEX: AtomicU8 = AtomicU8::new(12);
static P95_US: AtomicU64 = AtomicU64::new(0);
static TEX_NS: AtomicU64 = AtomicU64::new(0);
static SHED: AtomicU64 = AtomicU64::new(0);
static LAST_P95: AtomicU64 = AtomicU64::new(0);
static LAST_REASON: OnceLock<Mutex<&'static str>> = OnceLock::new();
static CONTROL: OnceLock<Mutex<Governor>> = OnceLock::new();
pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("DARNER_NEXUS_GOVERNOR").is_some_and(|v| v == "1"))
}
fn diffuse() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("DARNER_NEXUS_SHED_DIFFUSE").is_some_and(|v| v == "1"))
}
fn budget() -> f64 { 1000.0 / 30.0 }
pub(crate) fn percentile(ms: f32) {
    if enabled() { P95_US.store(if ms.is_finite() && ms > 0.0 { (ms as f64 * 1000.0) as u64 } else { 0 }, Relaxed); }
}
pub(crate) fn texture_work(ns: u64) {
    if enabled() { TEX_NS.fetch_add(ns, Relaxed); }
}
pub(crate) fn texture_cap(base: Option<u64>) -> Option<u64> {
    if !enabled() { return base; }
    let cap = u64::from(TEX.load(Relaxed));
    Some(base.map_or(cap, |b| b.min(cap)))
}
/// Only optional host-provided lighting augmentation; the game's own dispatch remains.
/// Never suppress Role::Miss, which has other call-site dependencies.
pub(crate) fn allow_light(role: crate::ambient::Role) -> bool {
    use crate::ambient::Role;
    if !enabled() { return true; }
    let level = LIGHT.load(Relaxed);
    let omit = match role { Role::Air | Role::Alpha => level >= 1,
        Role::Resolve | Role::Radiance => level >= 2, Role::Miss => false };
    if omit { SHED.fetch_add(1, Relaxed); }
    !omit
}
/// Once per second, after the upstream queue-clock window and p95 calculation.
/// The queue busy fraction is an estimate, not hardware utilisation.
pub(crate) fn observe(mean_ms: f64, idle_ms: f64, draws: f64, frames: f64,
    vrs_adaptive: bool, capability: u8, scopes: u64) -> Option<u8> {
    if !enabled() { return None; }
    let p95_us = P95_US.swap(0, Relaxed);
    let texture_ms = TEX_NS.swap(0, Relaxed) as f64 / 1_000_000.0 / frames.max(1.0);
    let shed = SHED.swap(0, Relaxed);
    LAST_P95.store(p95_us, Relaxed);
    let busy = if mean_ms > 0.0 { (1.0 - idle_ms / mean_ms).clamp(0.0, 1.0) } else { 0.0 };
    let mut g = CONTROL.get_or_init(|| Mutex::new(Governor::default())).lock().unwrap_or_else(|e|e.into_inner());
    // Wait for gameplay. No quality adjustments in early loading screens.
    let world = crate::world_since().is_some_and(|t|t.elapsed().as_secs() >= 3);
    let s = Sample { mean_ms, p95_ms:p95_us as f64/1000.0, busy, texture_ms,
        draws: if world { draws } else { 0.0 }, frames:frames as u64,
        vrs:vrs_adaptive && capability != 1, diffuse:diffuse() };
    let reason = g.step(s, budget());
    let d = g.decision;
    LIGHT.store(d.light, Relaxed); TEX.store(d.tex_ms, Relaxed);
    *LAST_REASON.get_or_init(||Mutex::new("WARMUP")).lock().unwrap_or_else(|e|e.into_inner()) = reason;
    let free_mib = crate::host::available_physical_ram().map(|n|n >> 20);
    tracing::info!(target_ms=budget(), mean_ms, p95_ms=s.p95_ms, busy_estimate=busy, draws,
        texture_work_ms=texture_ms, texture_cap_ms=d.tex_ms, vrs_level=d.rate, vrs_capability=capability,
        vrs_scopes=scopes, light_level=d.light, optional_light_checks_skipped=shed, ?free_mib,
        reason, "NEXUS 1.5 governor window");
    vrs_adaptive.then_some(d.rate)
}
pub(crate) fn hud() -> String {
    let reason = *LAST_REASON.get_or_init(||Mutex::new("WARMUP")).lock().unwrap_or_else(|e|e.into_inner());
    format!("{} T{} L{} P95 {:.0}", reason, TEX.load(Relaxed), LIGHT.load(Relaxed), LAST_P95.load(Relaxed) as f64/1000.0)
}
