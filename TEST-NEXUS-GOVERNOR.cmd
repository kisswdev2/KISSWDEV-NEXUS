@echo off
setlocal
cd /d "%~dp0"
where rustc >nul 2>&1 || (echo Rust is required. & exit /b 1)
if not exist target mkdir target
rustc --edition=2024 --test nexus\governor_tests.rs -o target\nexus-governor-tests.exe
if errorlevel 1 exit /b 1
target\nexus-governor-tests.exe
if errorlevel 1 exit /b 1
