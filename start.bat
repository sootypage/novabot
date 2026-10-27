@echo off
setlocal
cd /d "%~dp0"

where cargo >nul 2>&1
if errorlevel 1 (
    echo Rust/Cargo is missing. Install Rust from https://rustup.rs and reopen your terminal.
    goto :failed
)

if not exist ".env" if not defined DISCORD_TOKEN if /i not "%~1"=="--check-images" (
    copy /y "env.example" ".env" >nul
    echo Created .env. Add your DISCORD_TOKEN, then run start.bat again.
    goto :failed
)

echo Building NovaBot ^(release^)...
cargo build --release --locked
if errorlevel 1 goto :failed
"%~dp0target\release\discord-bot.exe" %*
if errorlevel 1 goto :failed
exit /b 0

:failed
echo NovaBot did not start successfully. Read the error above.
if not defined NOVABOT_NO_PAUSE pause
exit /b 1
