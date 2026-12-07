@echo off
setlocal
where cargo >nul 2>&1
if errorlevel 1 (
    echo Cargo was not found. Install Rust from https://rustup.rs/ and reopen your terminal. 1>&2
    exit /b 1
)

pushd "%~dp0" || exit /b 1
cargo run %*
set "result=%errorlevel%"
popd
exit /b %result%
