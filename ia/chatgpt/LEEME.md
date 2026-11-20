# FisGraf para ChatGPT (Codex)

FisGraf y FisErr © 2026 Martín Álvarez de Araya. Uso gratuito citando al autor ([LICENSE](../../LICENSE)).

Con esto, **Codex**, el agente de programación de OpenAI, puede usar FisGraf como herramienta para calcular errores, ajustar modelos y crear gráficos. Codex viene incluido con ChatGPT Plus, Pro, Business y Edu, y se usa con la misma cuenta. Hay tres formas de usarlo: la terminal (`codex`), la extensión para VS Code o la app de Codex.

> **Nota:** el chat de ChatGPT (web o app) no puede ejecutar programas en tu computador. Solo se conecta a servidores MCP publicados en internet. Para usar FisGraf desde tu cuenta de ChatGPT, usa Codex.

## Instalación automática

En PowerShell:

```powershell
irm https://raw.githubusercontent.com/malvarezdam/FisGraf-FisErr/main/ia/instalar.ps1 | iex
```

Si ya usaste Codex al menos una vez (existe `%USERPROFILE%\.codex`), el instalador agrega el servidor `fisgraf` a `%USERPROFILE%\.codex\config.toml`. Antes guarda una copia `.bak`.

## Manual

1. Descarga **IA_ChatGPT-Codex.zip** de la [última versión](https://github.com/malvarezdam/FisGraf-FisErr/releases/latest) y descomprímelo. Trae `fisgraf-cli.exe`, `config.toml` y `AGENTS.md`.
2. Guarda `fisgraf-cli.exe` en una carpeta fija, por ejemplo `C:\Users\TU_USUARIO\.fisgraf\`.
3. Copia el bloque de `config.toml` a `%USERPROFILE%\.codex\config.toml`, con tu ruta. Si tu versión de Codex tiene el comando `mcp`, en su lugar puedes ejecutar:

   ```powershell
   codex mcp add fisgraf -- "C:\Users\TU_USUARIO\.fisgraf\fisgraf-cli.exe" mcp
   ```

4. **Opcional:** agrega el contenido de `AGENTS.md` a `%USERPROFILE%\.codex\AGENTS.md`. Así Codex sabe cuándo usar FisGraf y cómo informar los resultados.

Dentro de Codex, `/mcp` muestra los servidores conectados. Después pídele, por ejemplo: «ajusta los datos de medidas.csv a una exponencial y dame τ con su error».
