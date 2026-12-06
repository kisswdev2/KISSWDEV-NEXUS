//! NEXUS 1.5 Beta: conservative card-spare guard.
//! SPDX-License-Identifier: GPL-3.0-or-later
mod policy;
use std::sync::{Mutex, OnceLock, atomic::{AtomicU64, Ordering::Relaxed}};
static STATE: OnceLock<Mutex<policy::Guard>> = OnceLock::new();
static ATTEMPTS: AtomicU64 = AtomicU64::new(0);
static FREED: AtomicU64 = AtomicU64::new(0);
static LAST_RATIO: AtomicU64 = AtomicU64::new(u64::MAX);
pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("DARNER_NEXUS_VRAM_GUARD").is_some_and(|v| v == "1"))
}
/// Existing host sweep, not per-frame, and no panel dependency.
pub(crate) fn tick(video: Option<[u64;4]>) {
    if !enabled() { return; }
    let ratio = video.filter(|v| v[0] > 0).map_or(u64::MAX, |v| {
        (u128::from(v[1])*100/u128::from(v[0])).min(9999) as u64
    });
    LAST_RATIO.store(ratio, Relaxed);
    let world = crate::world_since().is_some_and(|t| t.elapsed().as_secs() >= 3);
    let due = {
        let mut guard = STATE.get_or_init(|| Mutex::new(policy::Guard::default())).lock().unwrap_or_else(|e| e.into_inner());
        guard.step(crate::host::now_ms(), video, world)
    }; // no policy lock held during D3D resource release
    if !due { return; }
    let freed = crate::host::nexus_trim_idle_card_spares();
    ATTEMPTS.fetch_add(1, Relaxed);
    FREED.fetch_add(freed, Relaxed);
    tracing::info!(ratio_pct=ratio, freed_mib=freed >> 20, "NEXUS memory guard sweep");
}
pub(crate) fn hud() -> String {
    let r = LAST_RATIO.load(Relaxed);
    let pressure = if r == u64::MAX { "--".into() } else { format!("{r}%") };
    format!("{} A{} / {} MiB", pressure, ATTEMPTS.load(Relaxed), FREED.load(Relaxed) >> 20)
}
