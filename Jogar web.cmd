@echo off
cd /d "%~dp0"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\web.ps1" -Build -Export
if errorlevel 1 pause
