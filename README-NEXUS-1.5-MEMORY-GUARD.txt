NEXUS 1.5 BETA - Memory Guard integration (experimental source)
Base: original 1.5 full archive. No automatic Gemini script is included or needed.
Use beta8gb to opt in; beta30 and betaturbo remain unchanged for comparison.
The guard samples effective DXGI local budget/usage on the existing host sweep.
Three consecutive samples >=90%, cooldown >=15 seconds, after first world frame.
Only low-water surplus in SPARE_CARD is eligible, keeping a 64 MiB warm floor.
An attempt may free zero bytes; the HUD shows attempts and cumulative MiB released,
not the instantaneous change in DXGI usage. No hard flush, no live mip-bias override.
Frame governor remains enabled. Original 6400 MiB budget, no frame generation.
TEST-NEXUS-GOVERNOR.cmd now includes three guard policy tests; then BUILD-NEXUS.cmd.
Compare beta30 and beta8gb along identical route with warmed shader cache, FG off.
Windows compilation and actual FPS not validated. Not a guarantee of stable 30 FPS.
