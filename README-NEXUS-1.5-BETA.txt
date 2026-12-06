KISSWDEV NEXUS 1.5 BETA — FRAME GOVERNOR
=====================================
Full source, based on the supplied NEXUS 1.2 full source. This is not a Windows executable.

New code: crates/darner-gpu/src/nexus_governor.rs and nexus_governor/policy.rs.
Once per upstream frame-meter window (~1 second), read measured mean frame time, p95
of present intervals, host queue busy estimate, draw count and measured texture-pass CPU
work. The controller changes actual host renderer paths while the game runs:
  * VRS: 1x1 / 1x2 / 2x2 on existing eligible opaque depth-writing draws only;
  * optional indexed texture pass cap: 12 / 8 / 6 ms, based on slow frames and
    measured texture work. The cap is best-effort (does not interrupt a texture
    operation), not a hard deadline. Required bakes/synchronous passes keep their
    existing path; existing urgent handling is not removed. Catch-up multiplier
    cannot override the governor cap. Late textures or pop-in are possible.
  * optional host ambient augmentation: can omit Air/Alpha when GPU-bound and
    VRS exhausted. betaturbo also permits omitting Resolve/Radiance, potentially
    changing brightness. Original title dispatches are not deliberately skipped.
  * quality recovery after 10 quiet windows; texture cap recovery independently
    after 6 windows without texture pressure. Two bad windows before reductions.
    Menus/very small samples ignored; 3-second world warm-up. GPU_LIMIT means
    the configured GPU-side levers have reached their maximum, not a promise
    of extra FPS. OTHER_LIMIT means the controller has insufficient evidence
    that its two main signals explain the slow frames.

Profiles: beta30 (default), betaturbo (more aggressive lighting), betareference
(same settings as beta30 but new governor disabled), and prior profiles retained.
Frame generation off for all three beta profiles. Output 1080p and internal 540p,
30 FPS cap. Existing NEXUS upload controller retained. CPU affinity not restricted.
Title-specific graphics patches explicitly OFF in beta profiles: BUILD UNKNOWN
is not solved and no hash/byte check is bypassed. No dynamic render-target resize,
new culling system, or new SSD cache. No game assets or commercial DLLs included.

INSTALL
1. Keep working v1.2 directory and executable as backup. Extract this FULL archive.
2. Open KISSWDEV-NEXUS-1.5-BETA, run BUILD-NEXUS.cmd.
   For dependency reuse, alternatively copy the contents of the new source root
   onto a backup copy of the v1.2 source folder, retaining target, and build there.
3. Optional: run TEST-NEXUS-GOVERNOR.cmd from CMD to compile and run the 7 pure
   Rust policy tests independently of the Windows renderer.
4. In PowerShell at the source root, inspect PLAY-NEXUS.ps1 and unblock only if
   you trust it and it is marked as downloaded:
   Unblock-File -Path '.\PLAY-NEXUS.ps1'
   powershell -ExecutionPolicy RemoteSigned -File '.\PLAY-NEXUS.ps1' -GameExe 'C:\Games\Grand Theft Auto VI\game\game_scarlett_master.exe' -Profile beta30 -ResetProfile
5. Test with the same warmed cache, no FG, same unpaused route for 120 seconds.
   To compare, use betareference then beta30, and betaturbo only if acceptable.
   No rebuild between profiles. Do not delete the cache. If visuals break or
   textures become too late, switch to stable30 or the original working runner.

DIAGNOSTICS
F3 picture stats: NEXUS VRS (rate / applications in last window) and NEXUS 1.5
(reason, T = texture budget ms, L = lighting reduction level, P95 = ms).
PENDING / zero scopes do not prove any VRS gain. GPU busy is an estimate from
host queue clock. Log: NEXUS 1.5 governor window; includes measured texture work,
scopes, actual changes, light checks skipped, free physical RAM and p95.
CSV: %LOCALAPPDATA%\KISSWDEV-NEXUS\benchmarks. Existing frame_doctor.py reads it.
Send actual CSV + console log. Compare p95/p99, average FPS and 1% lows, not HUD
snapshots. No measured performance improvement or stability promised.

VALIDATION
Source review and static archive/profile consistency checks only. The creation
container lacks Rust/Cargo and Windows SDK/GPU; new Rust tests are included but
not executed, and Windows build and rendering are unverified. This is a beta.
GPL-3.0-or-later; upstream notices and license files retained.

RESEARCH (conceptual guidance; no copied code from these sites)
Microsoft Direct3D 12 VRS: https://learn.microsoft.com/en-us/windows/win32/direct3d12/vrs
NVIDIA Advanced API Performance VRS: https://developer.nvidia.com/blog/?p=36325
Epic dynamic resolution heuristic: https://dev.epicgames.com/documentation/en-us/unreal-engine/dynamic-resolution-in-unreal-engine
