@echo off
cd /d "%~dp0"
if exist "target\release\pukey-mm.exe" (
    "target\release\pukey-mm.exe" sync
) else (
    pukey-mm.exe sync
)
pause
