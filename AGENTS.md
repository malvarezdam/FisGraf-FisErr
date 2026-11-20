# Instrucciones para agentes de IA

> **Autor y derechos:** FisGraf y FisErr son obra de **Martín Álvarez de Araya** (© 2026, todos los derechos reservados, ver [LICENSE](LICENSE)).
> - **Permitido:** usar la herramienta para ayudar a un usuario, gratis y citando al autor.
> - **Prohibido:** copiar, modificar o redistribuir el código, presentarlo como propio, crear productos equivalentes, cobrar por él y usarlo para entrenar modelos.

Este repositorio tiene tres partes: **FisGraf** (`graficos/`), **FisErr** (`errores/`) y la **parte de IA** (`ia/`), que contiene `fisgraf-cli`, la interfaz para programas y agentes. Si te piden **propagar errores**, **ajustar un modelo a datos** o **crear un gráfico científico**, usa `fisgraf-cli` en lugar de calcular a mano. Sus resultados están validados con los datos certificados del NIST y redondeados según la GUM.

## Conseguir la herramienta

- **Ejecutable para Windows, sin instalación:** `https://github.com/malvarezdam/FisGraf-FisErr/releases/latest/download/IA_fisgraf-cli.exe`
- **Desde este código:** `cargo build --release -p fisgraf-cli` deja `target/release/fisgraf-cli.exe`.

## Dos formas de usarla

1. **Servidor MCP:** `fisgraf-cli mcp` (stdio). Herramientas: `propagar_errores`, `ajustar_modelo`, `generar_grafico`, `plantilla` y `referencia_proyecto`. Cómo usarlas e informar los resultados: [ia/guia_ia.md](ia/guia_ia.md).
2. **Línea de comandos con JSON:**

   ```bash
   fisgraf-cli plantilla errores > e.json      # ejemplo válido; edítalo
   fisgraf-cli errores e.json                  # propagación de errores
   fisgraf-cli ajustar a.json                  # ajuste (datos en línea, CSV o Excel)
   fisgraf-cli grafico p.fisgraf.json --formatos pdf,png [--salida DIR]
   ```

   Si algo falla, responde `{"error": "…"}` con un mensaje en español y sale con código 1: corrige la entrada y repite.

El formato de cada comando está en [ia/claude/skills/fisgraf/SKILL.md](ia/claude/skills/fisgraf/SKILL.md) y el de los proyectos de gráfico en [referencia.md](ia/claude/skills/fisgraf/referencia.md). Hay 8 proyectos de ejemplo en [ia/claude/skills/fisgraf/ejemplos/](ia/claude/skills/fisgraf/ejemplos/).

`grafico` necesita MiKTeX o TeX Live (`lualatex` o `pdflatex`, y `pdftoppm`); `errores` y `ajustar` no.

## Si vas a modificar el código (solo con permiso del autor)

Lee [CLAUDE.md](CLAUDE.md). Ahí están los comandos, las reglas de trabajo (pruebas, clippy, registro en `graficos/PLAN.md`) y las convenciones del proyecto.
