@echo off
rem FisGraf y FisErr (c) 2026 Martin Alvarez de Araya. Uso gratuito citando al autor (ver LICENSE).
rem Compila los manuales y deja cada uno en su parte:
rem   manual.tex          -> manual\Manual_completo.pdf  (FisGraf, FisErr y la parte de IA)
rem   manual_portable.tex -> graficos\Manual_FisGraf.pdf (FisGraf y FisErr, sin la parte de IA)
rem   manual_fiserr.tex   -> errores\Manual_FisErr.pdf   (solo FisErr)
rem En ingles (manual_en.tex): los mismos tres, con el sufijo _EN.
rem Usa lualatex directamente (latexmk necesita Perl). Dos pasadas: el indice y las
rem referencias se resuelven en la segunda.
rem Con el argumento "sinpausa" no espera una tecla al terminar (lo usa crear_distribucion.bat).
cd /d "%~dp0"
for %%M in (manual manual_fiserr manual_portable manual_en manual_en_fiserr manual_en_portable) do (
    lualatex -interaction=nonstopmode -halt-on-error %%M.tex >nul
    if errorlevel 1 goto fallo
    lualatex -interaction=nonstopmode -halt-on-error %%M.tex >nul
    if errorlevel 1 goto fallo
)
copy /y manual.pdf "Manual_completo.pdf" >nul
copy /y manual_portable.pdf "..\graficos\Manual_FisGraf.pdf" >nul
copy /y manual_fiserr.pdf "..\errores\Manual_FisErr.pdf" >nul
copy /y manual_en.pdf "Manual_completo_EN.pdf" >nul
copy /y manual_en_portable.pdf "..\graficos\Manual_FisGraf_EN.pdf" >nul
copy /y manual_en_fiserr.pdf "..\errores\Manual_FisErr_EN.pdf" >nul
del /q *.aux *.log *.toc *.out 2>nul
echo Listo: manual\Manual_completo.pdf, graficos\Manual_FisGraf.pdf y errores\Manual_FisErr.pdf (y sus versiones _EN)
if /i not "%~1"=="sinpausa" pause
exit /b 0

:fallo
echo La compilacion fallo: revisa el archivo .log en la carpeta manual
if /i not "%~1"=="sinpausa" pause
exit /b 1
