@echo off
setlocal
cd /d "%~dp0"
if exist "target\release\plano.exe" (start "" "target\release\plano.exe" %* & goto :eof)
where cargo >nul 2>nul || (
  echo Rust is not installed. Get it from https://rustup.rs or download the ready-made build:
  echo https://github.com/eyversp/plano/releases/latest
  pause & goto :eof
)
echo First run: building plano in release mode. This takes a few minutes...
cargo build --release || (pause & goto :eof)
start "" "target\release\plano.exe" %*
