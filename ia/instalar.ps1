# FisGraf y FisErr (c) 2026 Martin Alvarez de Araya. Uso gratuito citando al autor (ver LICENSE).
#
# Instala fisgraf-cli para que una IA lo use como herramienta (servidor MCP):
#
#   irm https://raw.githubusercontent.com/malvarezdam/FisGraf-FisErr/main/ia/instalar.ps1 | iex
#
# 1. Descarga fisgraf-cli.exe de la ultima Release en %USERPROFILE%\.fisgraf\
#    (la skill de Claude Code tambien lo busca ahi).
# 2. Lo registra como servidor MCP "fisgraf" en las apps que encuentre, guardando
#    antes una copia .bak de cada configuracion:
#      - Claude Desktop      claude_desktop_config.json (version normal o de Microsoft Store)
#      - Gemini CLI          %USERPROFILE%\.gemini\settings.json
#      - Codex (ChatGPT)     %USERPROFILE%\.codex\config.toml
# 3. Muestra como conectarlo a otras aplicaciones.
#
# Este archivo usa solo caracteres ASCII: PowerShell 5.1 lee los .ps1 sin BOM como ANSI.
param(
    [switch]$SinRegistrar,
    [string]$Version = 'latest'
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$repo  = 'malvarezdam/FisGraf-FisErr'
$asset = 'IA_fisgraf-cli.exe'
$dir   = Join-Path $env:USERPROFILE '.fisgraf'
$exe   = Join-Path $dir 'fisgraf-cli.exe'
$url   = "https://github.com/$repo/releases/download/$Version/$asset"
if ($Version -eq 'latest') { $url = "https://github.com/$repo/releases/latest/download/$asset" }
$utf8  = New-Object System.Text.UTF8Encoding($false)

Write-Host "FisGraf y FisErr - (c) Martin Alvarez de Araya. Uso gratuito citando al autor."
Write-Host "Descargando fisgraf-cli.exe ($Version)..."
New-Item -ItemType Directory -Force $dir | Out-Null
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
Invoke-WebRequest -Uri $url -OutFile $exe -UseBasicParsing
& $exe plantilla errores | Out-Null
if ($LASTEXITCODE -ne 0) { throw "fisgraf-cli.exe no funciona en este equipo" }
Write-Host "  Instalado en $exe"

# Agrega mcpServers.fisgraf a un archivo de configuracion JSON, conservando el resto.
function Register-JsonConfig($path, $server) {
    if (Test-Path $path) {
        Copy-Item $path "$path.bak" -Force
        $text = [IO.File]::ReadAllText($path, $utf8)
        $json = if ($text.Trim()) { $text | ConvertFrom-Json } else { New-Object PSObject }
    } else {
        $json = New-Object PSObject
    }
    if (-not $json.PSObject.Properties['mcpServers']) {
        $json | Add-Member -NotePropertyName mcpServers -NotePropertyValue (New-Object PSObject)
    }
    if ($json.mcpServers.PSObject.Properties['fisgraf']) { $json.mcpServers.fisgraf = $server }
    else { $json.mcpServers | Add-Member -NotePropertyName fisgraf -NotePropertyValue $server }
    [IO.File]::WriteAllText($path, ($json | ConvertTo-Json -Depth 32), $utf8)
}

function Find-ClaudeDesktopConfig {
    $candidates = @(Join-Path $env:APPDATA 'Claude')
    $store = Get-ChildItem (Join-Path $env:LOCALAPPDATA 'Packages') -Directory -Filter 'Claude_*' -ErrorAction SilentlyContinue
    foreach ($p in $store) { $candidates += Join-Path $p.FullName 'LocalCache\Roaming\Claude' }
    foreach ($c in $candidates) { if (Test-Path $c) { return (Join-Path $c 'claude_desktop_config.json') } }
    return $null
}

$found = @()
if (-not $SinRegistrar) {
    # Claude Desktop
    $claude = Find-ClaudeDesktopConfig
    if ($claude) {
        Register-JsonConfig $claude ([PSCustomObject]@{ command = $exe; args = @('mcp') })
        $found += "Claude Desktop ($claude). Cierralo por completo (tambien desde la bandeja) y vuelve a abrirlo."
    }

    # Gemini CLI
    $geminiDir = Join-Path $env:USERPROFILE '.gemini'
    if (Test-Path $geminiDir) {
        $gemini = Join-Path $geminiDir 'settings.json'
        Register-JsonConfig $gemini ([PSCustomObject]@{ command = $exe; args = @('mcp'); timeout = 300000 })
        $found += "Gemini CLI ($gemini). Comprueba con /mcp dentro de gemini."
    }

    # Codex (ChatGPT): TOML; se agrega el bloque si no existe.
    $codexDir = Join-Path $env:USERPROFILE '.codex'
    if (Test-Path $codexDir) {
        $codex = Join-Path $codexDir 'config.toml'
        $text = ''
        if (Test-Path $codex) { $text = [IO.File]::ReadAllText($codex, $utf8); Copy-Item $codex "$codex.bak" -Force }
        if ($text -match '(?m)^\[mcp_servers\.fisgraf\]') {
            $found += "Codex: ya tenia el servidor fisgraf en $codex (no se cambio)."
        } else {
            $block = "`n[mcp_servers.fisgraf]`ncommand = '$exe'`nargs = [`"mcp`"]`ntool_timeout_sec = 300`n"
            [IO.File]::WriteAllText($codex, $text.TrimEnd() + "`n" + $block, $utf8)
            $found += "Codex ($codex). Comprueba con /mcp dentro de codex."
        }
    }
}

Write-Host ""
if ($found.Count -gt 0) {
    Write-Host "Servidor MCP 'fisgraf' registrado en:"
    foreach ($f in $found) { Write-Host "  - $f" }
} elseif (-not $SinRegistrar) {
    Write-Host "No se encontro Claude Desktop, Gemini CLI ni Codex. Si instalas alguno despues,"
    Write-Host "abrelo una vez y vuelve a ejecutar este instalador."
}

$exeJson = $exe.Replace('\', '\\')
Write-Host ""
Write-Host "Para otras aplicaciones de IA (Cursor, VS Code, ...), el servidor MCP es:"
Write-Host "  comando: $exe     argumentos: mcp"
Write-Host "  { `"mcpServers`": { `"fisgraf`": { `"command`": `"$exeJson`", `"args`": [`"mcp`"] } } }"
Write-Host ""
Write-Host "Claude Code: mejor el plugin -> /plugin marketplace add $repo"
Write-Host "Los graficos necesitan MiKTeX (https://miktex.org) o TeX Live; errores y ajustes no."
