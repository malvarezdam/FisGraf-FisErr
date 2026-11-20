@echo off
rem FisGraf y FisErr (c) 2026 Martin Alvarez de Araya. Uso gratuito citando al autor (ver LICENSE).
rem Parte de IA: compila fisgraf-cli (+crt-static, sin dependencias) y arma los paquetes
rem para Claude, ChatGPT (Codex) y Gemini en dist\ (ver crear_paquetes.ps1).
setlocal
rem Raiz del repositorio (este archivo esta en ia\).
cd /d "%~dp0.."

echo [IA 1/2] Compilando fisgraf-cli portable...
set "RUSTFLAGS=-C target-feature=+crt-static"
cargo build --release -p fisgraf-cli --target-dir target\portable
if errorlevel 1 goto fallo
set "RUSTFLAGS="

echo [IA 2/2] Armando los paquetes...
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0crear_paquetes.ps1" -Root "%CD%"
if errorlevel 1 goto fallo
if /i not "%~1"=="sinpausa" pause
exit /b 0

:fallo
echo No se pudieron crear los paquetes de IA.
if /i not "%~1"=="sinpausa" pause
exit /b 1
