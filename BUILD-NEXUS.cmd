@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>&1 || (echo Install Rust with rustup and Visual Studio C++ Build Tools first. & pause & exit /b 1)
set "PROFILE=release"
if /i "%~1"=="fast" set "PROFILE=fast"
echo Building KISSWDEV NEXUS 1.5 BETA (%PROFILE%)...
cargo build --locked --profile %PROFILE% -p darner
if errorlevel 1 (echo Build failed. Save the Cargo error for troubleshooting. & pause & exit /b 1)
echo Output: %CD%\target\%PROFILE%\darner.exe
pause
