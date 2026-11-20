# FisGraf y FisErr (c) 2026 Martin Alvarez de Araya. Uso gratuito citando al autor (ver LICENSE).
#
# Arma los paquetes de la parte de IA. Lo llama ia\crear_paquetes.bat con la raiz del repositorio.
#   dist\IA_Claude.zip          .claude\skills\fisgraf\ (skill + fisgraf-cli.exe) para un proyecto de Claude Code
#   dist\IA_ChatGPT-Codex.zip   fisgraf-cli.exe, config.toml y AGENTS.md para Codex
#   dist\IA_Gemini.zip          fisgraf\ (extension de Gemini CLI con el .exe dentro)
#   dist\IA_fisgraf-cli.exe     el ejecutable solo (lo descargan instalar.ps1 y la skill)
# Las carpetas sin comprimir quedan en portable\IA\.
# Solo caracteres ASCII: PowerShell 5.1 lee los .ps1 sin BOM como ANSI.
param([Parameter(Mandatory)][string]$Root)
$ErrorActionPreference = 'Stop'

$ia      = Join-Path $Root 'ia'
$exe     = Join-Path $Root 'target\portable\release\fisgraf-cli.exe'
$license = Join-Path $Root 'LICENSE'
$guide   = Join-Path $ia 'guia_ia.md'
$stage   = Join-Path $Root 'portable\IA'
$dist    = Join-Path $Root 'dist'

if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force $stage, $dist | Out-Null

# tar.exe (incluido en Windows) usa "/" en las rutas; Compress-Archive de PowerShell 5.1
# usa "\", que algunos descompresores no entienden.
function New-Zip($name, $from, [string[]]$items) {
    $zip = Join-Path $dist $name
    if (Test-Path $zip) { Remove-Item $zip -Force }
    & "$env:SystemRoot\System32\tar.exe" -a -c -f $zip -C $from @items
    if ($LASTEXITCODE -ne 0) { throw "No se pudo crear $name" }
    Write-Host "  dist\$name"
}

# --- Claude: la skill (la misma del plugin) con el ejecutable dentro.
$c = Join-Path $stage 'Claude'
$skill = Join-Path $c '.claude\skills\fisgraf'
New-Item -ItemType Directory -Force $skill | Out-Null
Copy-Item (Join-Path $ia 'claude\skills\fisgraf\*') $skill -Recurse
Copy-Item $exe, $license $skill
Copy-Item (Join-Path $ia 'claude\LEEME_zip.txt') (Join-Path $c 'LEEME.txt')
Copy-Item $license $c
New-Zip 'IA_Claude.zip' $c @('.claude', 'LEEME.txt', 'LICENSE')

# --- ChatGPT (Codex).
$g = Join-Path $stage 'ChatGPT-Codex'
New-Item -ItemType Directory -Force $g | Out-Null
Copy-Item $exe, $license, (Join-Path $ia 'chatgpt\config.toml') $g
Copy-Item (Join-Path $ia 'chatgpt\LEEME.md') (Join-Path $g 'LEEME.md')
Copy-Item $guide (Join-Path $g 'AGENTS.md')
New-Zip 'IA_ChatGPT-Codex.zip' $g @('fisgraf-cli.exe', 'config.toml', 'AGENTS.md', 'LEEME.md', 'LICENSE')

# --- Gemini CLI: carpeta de extension.
$m = Join-Path $stage 'Gemini'
$ext = Join-Path $m 'fisgraf'
New-Item -ItemType Directory -Force $ext | Out-Null
Copy-Item $exe, $license, (Join-Path $ia 'gemini\gemini-extension.json') $ext
Copy-Item $guide (Join-Path $ext 'GEMINI.md')
Copy-Item (Join-Path $ia 'gemini\LEEME.md') (Join-Path $m 'LEEME.md')
New-Zip 'IA_Gemini.zip' $m @('fisgraf', 'LEEME.md')

# --- Ejecutable suelto.
Copy-Item $exe (Join-Path $dist 'IA_fisgraf-cli.exe')
Write-Host "  dist\IA_fisgraf-cli.exe"
