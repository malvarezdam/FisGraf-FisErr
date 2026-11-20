# FisGraf para Gemini

FisGraf y FisErr © 2026 Martín Álvarez de Araya. Uso gratuito citando al autor ([LICENSE](../../LICENSE)).

Con esto, **Gemini CLI** (la terminal de Gemini, gratis con una cuenta de Google) puede usar FisGraf como herramienta para calcular errores, ajustar modelos y crear gráficos.

> **Nota:** la app web y el chat de Gemini (gemini.google.com) no pueden ejecutar programas en tu computador. Para eso está Gemini CLI.

## Instalación automática

En PowerShell:

```powershell
irm https://raw.githubusercontent.com/malvarezdam/FisGraf-FisErr/main/ia/instalar.ps1 | iex
```

Si ya usaste Gemini CLI al menos una vez (existe `%USERPROFILE%\.gemini`), el instalador registra el servidor `fisgraf` en `%USERPROFILE%\.gemini\settings.json`. Antes guarda una copia `.bak`.

## Como extensión de Gemini CLI

1. Descarga **IA_Gemini.zip** de la [última versión](https://github.com/malvarezdam/FisGraf-FisErr/releases/latest) y descomprímelo.
2. Instala la carpeta `fisgraf`:

   ```powershell
   gemini extensions install "C:\ruta\a\fisgraf"
   ```

   Si tu versión de Gemini CLI no acepta rutas locales, usa `gemini extensions link "C:\ruta\a\fisgraf"`, o el método manual de abajo.

La extensión trae el ejecutable, la configuración del servidor (`gemini-extension.json`) y las instrucciones para Gemini (`GEMINI.md`).

## Manual

Descarga **IA_fisgraf-cli.exe** y guárdalo, por ejemplo, como `C:\Users\TU_USUARIO\.fisgraf\fisgraf-cli.exe`. Después agrega esto a `%USERPROFILE%\.gemini\settings.json`:

```json
{
  "mcpServers": {
    "fisgraf": {
      "command": "C:\\Users\\TU_USUARIO\\.fisgraf\\fisgraf-cli.exe",
      "args": ["mcp"],
      "timeout": 300000
    }
  }
}
```

Comprueba con `/mcp` dentro de Gemini CLI que aparece `fisgraf` con sus 5 herramientas. Después pídele, por ejemplo: «calcula el error de g = 4π²L/T² con L = 1,000 ± 0,001 m y T = 2,007 ± 0,005 s».
