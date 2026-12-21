@echo off
cd /d "%~dp0"
title Terra Viva - Mundo continuo
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\dev.ps1" -Continuous
if errorlevel 1 pause
