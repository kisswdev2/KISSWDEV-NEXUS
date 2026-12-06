param(
    [Parameter(Mandatory)][string]$GameExe,
    [ValidateSet('baseline','adaptive','stable30','maxfps','gpu30','gpu30max','stream30','light30','boost30','mem30','turbo30','trace30','smooth60','rtx4070','rtx4070max','beta30','betaturbo','betareference','beta8gb')][string]$Profile = 'beta30',
    [ValidateSet('release','fast')][string]$Build = 'release',
    [string]$StreamlineDir,
    [switch]$Preload,
    [switch]$ResetProfile
)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$runner = Join-Path $root "target\$Build\darner.exe"
if (!(Test-Path -LiteralPath $runner -PathType Leaf)) { throw 'Build NEXUS first (BUILD-NEXUS.cmd).' }
$game = (Resolve-Path -LiteralPath $GameExe).Path
if (!(Test-Path -LiteralPath $game -PathType Leaf)) { throw 'Choose the game executable, not a directory.' }
$homeDir = Join-Path $env:LOCALAPPDATA 'KISSWDEV-NEXUS'
New-Item -ItemType Directory -Force -Path $homeDir | Out-Null
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss-fff'
$settings = Join-Path $homeDir 'darner-settings.txt'
# Preserve F1 edits when repeating the same v1.1 profile. Switching profiles
# or -ResetProfile restores its exact settings. Existing v1.0 settings are backed up.
$marker = Join-Path $homeDir 'nexus-profile-1.5.txt'
$profileFile = Join-Path $root "nexus\profiles\$Profile.txt"
$previous = if (Test-Path -LiteralPath $marker) { (Get-Content -LiteralPath $marker -Raw).Trim() } else { '' }
if ($ResetProfile -or $previous -ne $Profile -or !(Test-Path -LiteralPath $settings)) {
    if (Test-Path -LiteralPath $settings) { Copy-Item -LiteralPath $settings -Destination "$settings.$stamp.bak" }
    Copy-Item -LiteralPath $profileFile -Destination $settings -Force
    Set-Content -LiteralPath $marker -Value $Profile -Encoding ASCII
}
# Snapshot settings for reproducibility; keep the original cache and SDKs.

$oldHome = $env:DARNER_HOME
$oldCache = $env:DARNER_CACHE_DIR
$oldData = $env:DARNER_DATA_DIR
$oldStream = $env:DARNER_STREAMLINE_DIR
try {
    $env:DARNER_HOME = $homeDir
    $env:DARNER_CACHE_DIR = Join-Path $homeDir 'cache'
    $env:DARNER_DATA_DIR = Join-Path $homeDir 'data'
    if ($StreamlineDir) {
        $env:DARNER_STREAMLINE_DIR = (Resolve-Path -LiteralPath $StreamlineDir).Path
        if (!(Test-Path -LiteralPath (Join-Path $env:DARNER_STREAMLINE_DIR 'sl.interposer.dll'))) { throw 'Streamline folder must contain sl.interposer.dll' }
    }
    $benchDir = Join-Path $homeDir 'benchmarks'
    New-Item -ItemType Directory -Force -Path $benchDir | Out-Null
    $csv = Join-Path $benchDir "$Profile-$stamp.csv"
    Copy-Item -LiteralPath $settings -Destination "$csv.settings.txt"
    Copy-Item -LiteralPath $profileFile -Destination "$csv.profile.txt"
    $arguments = @('play', $game, '--series-s', '--fps', '30', '--set', "DARNER_BENCH_CSV=$csv", '--set', 'DARNER_UPDATE_CHECK=0')
    # Explicit overrides preserve NEXUS flags even if the original menu rewrites its saved settings.
    # F1 may rewrite its own settings file; read experimental switches from the profile template.
    Get-Content -LiteralPath $profileFile | Where-Object { $_ -match '^DARNER_(NEXUS_[A-Z0-9_]+|TEXSPK_PASS_MS|TEXTURE_CATCHUP|AMBIENT_ALPHA|RAM_TRIM|RAM_TRIM_SLICE_MB|RAM_TRIM_SET_MB|RAM_TRIM_FREE_MB|LONG_FRAMES|CARD_METER_PIPELINES)=' } | ForEach-Object { $arguments += @('--set', $_) }
    if ($Profile -eq 'beta8gb') { $arguments += @('--set', 'DARNER_VRAM_BUDGET_MB=6400') }
    if ($Preload) { $arguments += '--preload' }
    Write-Host "NEXUS 1.5 BETA $Profile | benchmark: $csv"
    Push-Location $root
    try { & $runner @arguments; if ($LASTEXITCODE -ne 0) { throw "Runner exited with $LASTEXITCODE" } }
    finally { Pop-Location }
} finally {
    $env:DARNER_HOME = $oldHome
    $env:DARNER_CACHE_DIR = $oldCache
    $env:DARNER_DATA_DIR = $oldData
    $env:DARNER_STREAMLINE_DIR = $oldStream
}
