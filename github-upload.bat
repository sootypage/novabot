@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0github-upload.ps1" %*
if errorlevel 1 (
    if not defined NOVABOT_NO_PAUSE pause
    exit /b 1
)
exit /b 0
