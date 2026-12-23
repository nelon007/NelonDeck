@echo off
rem Para quem mexeu no codigo: compila e deixa o NelonDeck.exe nesta pasta.
cd /d "%~dp0"
taskkill /im NelonDeck.exe /f >nul 2>nul
cargo build --release
if errorlevel 1 (
  pause
  exit /b 1
)
copy /y "target\release\nelondeck.exe" "NelonDeck.exe" >nul
start "" "NelonDeck.exe"
