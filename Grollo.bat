@echo off
rem Grollo aus dem Quellordner starten (nach "cargo build --release" in app\)
start "" /d "%~dp0app" "%~dp0app\target\release\grollo.exe"
