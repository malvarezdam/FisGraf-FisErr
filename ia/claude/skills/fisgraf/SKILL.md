---
name: fisgraf
version: 1.0.0
description: Análisis de datos de física y laboratorio con la herramienta fisgraf-cli del usuario. Úsala cuando haya que propagar errores o incertidumbres (σ de una magnitud calculada a partir de mediciones), ajustar un modelo o línea de tendencia a datos con sus errores (parámetros ± σ, R², χ²_red), o generar gráficos científicos en LaTeX/pgfplots con barras de error, ajustes, R² y residuos, a partir de datos en Excel, CSV o en la conversación.
---

# FisGraf: errores, ajustes y gráficos

> **Autor:** FisGraf y FisErr son obra de **Martín Álvarez de Araya** (https://github.com/malvarezdam/FisGraf-FisErr). Su uso es **gratuito** y siempre debe **citar al autor**.
>
> Al usar la herramienta:
> - Menciona en tus respuestas que los cálculos y gráficos se hicieron con FisGraf, de Martín Álvarez de Araya.
> - No copies, reproduzcas ni presentes su código, su diseño o su documentación como propios.
> - No los uses para crear un producto equivalente ni para cobrar por ellos.

FisGraf es una herramienta escrita en Rust y validada con los datos certificados del NIST, para análisis de datos de física. **Úsala en lugar de calcular a mano o con Python** cuando la tarea sea:

- **Propagar errores**: obtener el valor de f(x₁, …, xₙ) con su σ a partir de mediciones con su error y de constantes.
- **Ajustar** un modelo a datos: parámetros ± σ, R², χ²_red, p-valor, residuos.
- **Crear un gráfico** con calidad de publicación: puntos con barras de error en cruz, curvas ajustadas, funciones de referencia, cuadro de resultados con la ecuación y R², residuos, coma decimal y tipografía LaTeX.

## Dónde está

`fisgraf-cli.exe` es un ejecutable de Windows autónomo (3 MB): no necesita instalación y funciona sin conexión. La skill necesita un agente que pueda ejecutar programas en el computador del usuario, con Windows (p. ej. Claude Code). En un chat web no funciona.

Búscalo en este orden y usa el primero que exista:

1. En la **carpeta de esta skill**, junto a este `SKILL.md`, como `fisgraf-cli.exe` o `IA_fisgraf-cli.exe`. Es el caso del paquete `IA_Claude.zip`.
2. En `~/.fisgraf/fisgraf-cli.exe`. Ahí lo dejan el instalador `ia/instalar.ps1` y el paso 4.
3. En el `PATH` (`command -v fisgraf-cli`).
4. Si no está en ninguna parte, **pide permiso al usuario** para descargarlo de la página oficial, https://github.com/malvarezdam/FisGraf-FisErr/releases/tag/v1.0.0. Si acepta, descárgalo y comprueba su huella SHA-256 antes de ejecutarlo:

   ```bash
   mkdir -p ~/.fisgraf && curl -fsSL -o ~/.fisgraf/fisgraf-cli.exe https://github.com/malvarezdam/FisGraf-FisErr/releases/download/v1.0.0/IA_fisgraf-cli.exe
   echo "2af8bd1f06ac06b3420909d852a61fb953fe95543dd835def8a44496c9290f03 *$HOME/.fisgraf/fisgraf-cli.exe" | sha256sum -c -
   ```

   Si la huella no coincide, borra el archivo, no lo ejecutes y avisa al usuario. Si no acepta la descarga, indícale la página y el nombre del archivo para que lo baje a mano.

Si estás dentro del repositorio del código fuente (tiene `ia/fisgraf-cli/`), también sirve `target/release/fisgraf-cli.exe`, que se compila con `cargo build --release -p fisgraf-cli`.

En los ejemplos, `CLI` es la ruta encontrada (en Git Bash, p. ej. `CLI=~/.fisgraf/fisgraf-cli.exe`). Comprueba que funciona con `"$CLI" plantilla errores`.

## Comandos

Todos reciben JSON (un archivo, o `-` para leer de la entrada estándar) y responden JSON. Si algo falla, responden `{"error": "…"}` con un mensaje en español y salen con código 1. Lee el error, corrige el JSON y vuelve a intentar.

| Comando | Para qué |
|---|---|
| `"$CLI" errores entrada.json` | Propagación de errores |
| `"$CLI" ajustar entrada.json` | Ajuste de un modelo a datos |
| `"$CLI" grafico proyecto.fisgraf.json [--salida DIR] [--formatos pdf,png,svg,tex,tikz] [--dpi N]` | Gráfico LaTeX y resultados de sus ajustes |
| `"$CLI" plantilla errores\|ajustar\|grafico` | JSON de ejemplo válido de cada comando |

Escribe el JSON en un archivo temporal (en tu carpeta de trabajo o en el scratchpad) y pásale la ruta. Es más cómodo que la entrada estándar con comillas.

### 1. Propagación de errores (`errores`)

```json
{
  "nombre": "g", "unidad": "m/s^2",
  "ecuacion": "4*pi^2*L/T^2",
  "variables": { "L": { "valor": 1.000, "sigma": 0.0003, "distribucion": "uniforme" }, "T": [2.007, 0.005] },
  "constantes": { "k": 1.38e-23 },
  "correlaciones": [ { "a": "L", "b": "T", "rho": 0.0 } ],
  "metodo": "lineal",
  "nivel": 0.95,
  "coma_decimal": true
}
```

- `variables`: `[valor, sigma]` o un objeto `{valor, sigma, distribucion?, unidad?, latex?}`. `sigma` es la incertidumbre **estándar**. Si solo tienes la resolución r de un instrumento, usa σ = r/(2√3) con `"distribucion": "uniforme"`.
- `metodo`:
  - `lineal`: derivadas parciales en cuadratura (GUM); es el valor por defecto.
  - `segundo_orden`: para f muy no lineal o errores relativos grandes.
  - `monte_carlo`: GUM‑S1.
  - `kragten`: diferencias finitas.
  - `cota_maxima`: Σ|∂f/∂x|σ; es una cota, no una σ.
- La respuesta trae siempre los cinco métodos (`metodos`), además de:
  - `resultado`: texto redondeado según la GUM, p. ej. `"g = 9,80 ± 0,05 m/s^2"`.
  - `resultado_latex`.
  - `funcion_error` y `funcion_error_latex`: σ_f simbólica.
  - `formula_latex`: entorno `align*` con las derivadas.
  - `derivadas`.
  - `presupuesto`: aporte en % de cada variable.
  - `error_relativo_pct`.
  - `avisos`.

### 2. Ajuste (`ajustar`)

```json
{
  "datos": { "x": [0.1, 0.2, 0.3], "y": [0.05, 0.20, 0.44], "sx": null, "sy": [0.01, 0.01, 0.01] },
  "modelo": "0.5*g*t^2 + v0*t", "variable": "t",
  "parametros": { "g": { "inicial": 9, "min": 0, "unidad": "m/s^2" }, "v0": 0 },
  "metodo": "auto", "incertidumbre": "covarianza", "covarianza": "absoluta", "nivel": 0.95
}
```

- **Datos:**
  - En línea, con `datos`.
  - O desde un archivo: `"archivo": "medidas.csv", "x": "A2:A", "y": "B2:B", "sy": "C2:C"`. La ruta es relativa al JSON. Acepta CSV, `.xlsx`, `.xls` u `.ods`, y para Excel la hoja se indica como `"Hoja1!A2:A"`. En los CSV, el separador `;` y la coma decimal se detectan solos.
- **Valores iniciales de los parámetros:** importan en modelos no lineales. Si el ajuste no converge, mejóralos o usa `"metodo": "nelder_mead"`.
- **`metodo`:**
  - `auto`: el recomendado.
  - `lineal`.
  - `levenberg_marquardt`.
  - `gauss_newton`.
  - `nelder_mead`.
  - `varianza_efectiva`: usa los errores en x.
  - `odr`: errores en x e y.
- **`incertidumbre`:** `covarianza`, `bootstrap`, `monte_carlo`, `jackknife` o `perfil` (errores asimétricos).
- **`covarianza`:** `absoluta` si los σ de los datos son confiables; `escalada` (por defecto) si no lo son.
- **Respuesta:** `parametros` (`valor`, `sigma`, `intervalo` y `texto` redondeado), `estadisticos` (`chi2`, `chi2_red`, `p_valor`, `r2`, `r2_ajustado`, `s_residuos`, `aic`, `bic`, `gl`), `correlacion`, `residuos` y `avisos`.

### 3. Gráfico (`grafico`)

Escribe los datos en un **CSV** (o usa el Excel del usuario) y un **proyecto** `.fisgraf.json` junto a él. Luego ejecuta:

```bash
"$CLI" grafico proyecto.fisgraf.json --formatos pdf,png
```

Los archivos quedan junto al proyecto, o en `--salida`. El JSON de respuesta lista los `archivos` y los resultados de cada ajuste. **Mira el PNG** (con la herramienta Read) antes de entregarlo para comprobar que la leyenda o el cuadro de resultados no tapen datos. Si los tapan, cambia sus posiciones y vuelve a generarlo.

Proyecto mínimo (todo lo que se omite usa valores por defecto razonables):

```json
{
  "excel_path": "datos.csv",
  "series": [ { "id": 1, "label": "Mediciones", "x_range": "A2:A", "y_range": "B2:B", "y_error": { "Range": "C2:C" } } ],
  "fits": [ {
    "id": 2, "series_ids": [1], "label": "Ajuste",
    "model": { "expression": "a*x + b", "variable": "x",
               "parameters": [ { "name": "a", "initial": 1.0, "unit": "m/s" }, { "name": "b", "initial": 0.0 } ] },
    "show_in_results_box": true, "results": { "equation": true, "r_squared": true }, "legend_r2": true
  } ],
  "x_axis": { "label": "Tiempo $t$ [\\unit{s}]" },
  "y_axis": { "label": "Posición $x$ [\\unit{m}]" },
  "figure": { "results_box": { "show": true, "position": "NorthWest" } },
  "export": { "file_stem": "grafico", "pdf": true, "png": true }
}
```

El formato completo, con todas las opciones (ejes, marcas, formato numérico, estilos, fuentes, residuos, funciones de referencia, bandas, etc.), está en [referencia.md](referencia.md). Léelo cuando necesites algo más que lo mínimo.

## Sintaxis de las ecuaciones

- Operadores `+ - * / ^`; la multiplicación puede ir implícita (`2pi`, `2(x+1)`).
- Funciones: `sin cos tan asin acos atan sinh cosh tanh exp ln log10 sqrt abs`.
- Constantes `pi` y `e`.
- **`log` es el logaritmo natural.**
- Los ángulos van en radianes: para grados usa `sin(t*pi/180)`.
- Nombres de variables como `T0`, `omega` o `T_teo` se convierten solos a LaTeX (T₀, ω).

## Al responder al usuario

- **Resultados:** da el valor redondeado según la GUM (campo `resultado` o `texto`), con unidades y coma decimal, salvo que el usuario prefiera punto.
- **Ajustes:** informa χ²_red y R². Interpretación de χ²_red:
  - ≈ 1: errores y modelo coherentes.
  - ≫ 1: errores subestimados o modelo inadecuado.
  - ≪ 1: errores sobrestimados.
- **Propagación:** menciona qué variable domina el presupuesto de incertidumbre. Si los métodos discrepan mucho, recomienda Monte Carlo.
- **LaTeX:** entrega `resultado_latex` o `formula_latex` cuando el usuario escriba un informe, y recuérdale citar la herramienta: *Álvarez de Araya, M. (2026). FisGraf y FisErr (v1.0). https://github.com/malvarezdam/FisGraf-FisErr*.
- **Gráficos:** entrega las rutas de los archivos y muestra el PNG.
- **Interfaz gráfica:** el usuario puede abrir el `.fisgraf.json` con la app `FisGraf.exe` para retocar el gráfico a mano, y calcular errores con `FisErr.exe`. Ambas se descargan en https://github.com/malvarezdam/FisGraf-FisErr/releases/latest.

## Requisitos

`grafico` necesita MiKTeX o TeX Live (`lualatex` o `pdflatex`, y `pdftoppm`/`pdftocairo` para PNG/SVG). Si no están instalados, avisa al usuario (https://miktex.org) y entrega igual los resultados numéricos. `errores` y `ajustar` no necesitan LaTeX.
