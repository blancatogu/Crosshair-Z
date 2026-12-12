@echo off
rem Builds Crosshair Z: checks formatting, lints, runs tests, then builds a release exe.
rem Usage: build.bat          full check + release build, exe copied to dist\
rem        build.bat fast     skip fmt/clippy/tests, release build only

setlocal
cd /d "%~dp0"

where cargo >nul 2>nul
if errorlevel 1 (
    echo cargo not found. Install Rust from https://rustup.rs and try again.
    exit /b 1
)

if /i "%~1"=="fast" goto build

echo == cargo fmt --check
cargo fmt --all -- --check
if errorlevel 1 (
    echo Formatting differs. Run "cargo fmt --all" and rebuild.
    exit /b 1
)

echo == cargo clippy
cargo clippy --workspace --all-targets -- -D warnings
if errorlevel 1 exit /b 1

echo == cargo test
cargo test --workspace
if errorlevel 1 exit /b 1

:build
echo == cargo build --release
cargo build --release -p crosshair-z
if errorlevel 1 exit /b 1

if not exist dist mkdir dist
copy /y "target\release\crosshair-z.exe" "dist\crosshair-z.exe" >nul
if errorlevel 1 exit /b 1

echo.
echo Done: %~dp0dist\crosshair-z.exe
endlocal
