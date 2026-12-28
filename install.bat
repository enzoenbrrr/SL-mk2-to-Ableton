@echo off
setlocal
title SL88 GT x Ableton Live 12 - Installer
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1" %*
echo.
pause
