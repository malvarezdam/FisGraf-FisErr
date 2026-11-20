# Formato del proyecto `.fisgraf.json` (referencia completa)

Todos los campos son opcionales salvo los que identifican datos: una serie necesita `x_range` e `y_range`, y un ajuste necesita `model`. Lo que no aparece toma su valor por defecto.

- **Variantes sin datos:** van como texto, p. ej. `"NorthWest"`.
- **Variantes con datos:** van como objeto, p. ej. `{"Range": "C2:C"}` o `{"Custom": {"x": 0.5, "y": 0.9}}`.
- **Colores:** `"#RRGGBB"`.
- **Textos de etiquetas:** son LaTeX. En JSON, la barra invertida se escribe doble: `"$\\alpha$ [\\unit{m/s^2}]"`.

## Raíz

| Campo | Tipo | Notas |
|---|---|---|
| `excel_path` | ruta | `.csv`, `.xlsx`, `.xls`, `.ods`; relativa al proyecto |
| `series` | lista de Serie | |
| `fits` | lista de Ajuste | |
| `references` | lista de Referencia | curvas teóricas fijas |
| `x_axis`, `y_axis` | Eje | |
| `figure` | Figura | |
| `export` | Exportación | |
| `propagations` | lista | cálculos de errores (los usa la interfaz) |

Los `id` deben ser enteros únicos en todo el proyecto (series, ajustes y referencias).

## Serie

```json
{ "id": 1, "label": "Datos", "visible": true, "show_in_legend": true,
  "x_range": "Hoja1!A2:A", "y_range": "Hoja1!B2:B",
  "x_error": "None", "y_error": { "Range": "Hoja1!C2:C" },
  "color": "#1F77B4", "marker": "Circle", "marker_size_pt": 2.0, "error_bars": true, "error_cap_pt": 2.0,
  "connect_points": null }
```

- **Rangos:** `A2:A20`, `A2:A` (hasta el final de los datos) o en fila (`B3:H3`). Sin hoja = la primera; en un CSV la hoja se llama `Datos`.
- **`x_error` / `y_error`:** `"None"`, `{"Range": "C2:C"}`, `{"Constant": 0.01}`, `{"Percent": 2.0}` o `{"Resolution": 0.001}` (σ = r/(2√3)).
- **`marker`:** `Circle`, `Square`, `Triangle`, `Diamond`, `Cross`, `Plus`, `Star` o `None`.
- **`connect_points`:** `null` o un Estilo de línea.
- **`error_bars`:** `true` dibuja los puntos con sus barras de error; `false`, solo los puntos (los errores se siguen usando en los ajustes). Si falta, vale `true`.

## Ajuste

```json
{ "id": 2, "enabled": true, "series_ids": [1], "label": "Ajuste", "show_in_legend": true,
  "model": { "expression": "A*exp(-t/tau)", "variable": "t", "latex_override": "",
             "parameters": [ { "name": "A", "initial": 1.0, "lower": null, "upper": null, "fixed": false, "latex": "", "unit": "V" } ] },
  "method": "Auto",
  "settings": { "max_iterations": 500, "tolerance": 1e-10, "use_weights": true },
  "uncertainty": { "method": "Covariance", "covariance_mode": "ScaledByReducedChi2", "bootstrap_kind": "Residuals",
                   "samples": 2000, "confidence_level": 0.95, "seed": 42 },
  "line": { "color": null, "width_pt": 1.2, "dash": "Solid", "opacity": 1.0 },
  "show_band": false, "band_opacity": 0.2, "domain": null, "samples": 200,
  "show_in_results_box": false,
  "results": { "title": false, "equation": false, "equation_lhs": "y", "parameters": true, "r_squared": false,
               "adj_r_squared": false, "chi2": false, "chi2_red": true, "p_value": false, "residual_std": false, "points": false },
  "legend_r2": false }
```

- **`method`:** `Auto`, `Linear`, `LevenbergMarquardt`, `GaussNewton`, `NelderMead`, `EffectiveVariance` u `Odr`.
- **`uncertainty.method`:** `Covariance`, `Bootstrap`, `MonteCarlo`, `Jackknife` o `ChiSquareProfile`.
- **`covariance_mode`:** `Absolute` (σ de los datos conocidas) o `ScaledByReducedChi2`. **`bootstrap_kind`:** `Residuals` o `Pairs`.
- **`line.color`:** `null` hereda el color de la serie. **`domain`:** `null` o `[x_min, x_max]`.
- **`legend_r2`:** escribe «(R² = …)» en la leyenda.
- **Varias series en `series_ids`:** se hace un ajuste independiente por serie.

## Referencia (curva fija)

```json
{ "id": 3, "label": "Modelo $T_{\\mathrm{teo}}$", "expression": "0.969 + 0.0128*(x - 25.15)", "variable": "x",
  "constants": [ { "name": "g", "value": 9.81 } ], "domain": null, "samples": 200,
  "line": { "color": "#D62728", "dash": "Dashed", "width_pt": 1.2, "opacity": 1.0 } }
```

**`dash`:** `Solid`, `Dashed`, `DenselyDashed`, `LooselyDashed`, `Dotted`, `DenselyDotted` o `DashDot`.

## Eje

```json
{ "label": "Periodo $T$ [\\unit{s}]", "min": null, "max": null, "scale": "Linear",
  "ticks": { "spacing": "Auto", "minor_per_major": 0, "direction": "In" },
  "number_format": { "notation": "Fixed", "decimals": 2, "fixed_zerofill": true, "decimal_comma": true,
                     "thousands_separator": false, "common_factor": false } }
```

- **`scale`:** `Linear` o `Log10`.
- **`ticks.spacing`:** `"Auto"`, `{"Distance": 0.5}` o `{"Manual": [1, 2, 5, 10]}`.
- **`direction`:** `In`, `Out` o `Both`.
- **`notation`:** `Auto`, `Fixed` o `Scientific`.
- **Coma decimal:** la de `y_axis.number_format.decimal_comma` se aplica también a ecuaciones, unidades y cuadro de resultados.

## Figura

```json
{ "title": "", "width_cm": 10.0, "aspect": "R4x3", "font": "LatinModern", "font_size_pt": 10.0,
  "grid": { "major": true, "minor": false, "color": "#7F7F7F", "opacity": 0.3 },
  "legend": { "show": true, "position": "SouthEast", "columns": 1, "frame": true, "fill_opacity": 1.0 },
  "results_box": { "show": false, "position": "NorthWest" },
  "residuals_panel": false, "engine": "LuaLatex", "extra_preamble": "" }
```

- **`aspect`:** `R4x3`, `R3x2`, `R16x9`, `R9x16`, `R1x1`, `Golden` o `{"Custom": {"width": 5, "height": 2}}`.
- **`font`:** `LatinModern`, `Times`, `Palatino`, `Libertine`, `Charter`, `FiraSans` o `{"System": "Cambria"}` (solo con LuaLaTeX).
- **Posiciones de la leyenda y del cuadro de resultados:** `NorthEast`, `NorthWest`, `SouthEast`, `SouthWest`, `OuterEast`, `Below` o `{"Custom": {"x": 0.03, "y": 0.6}}`, con coordenadas relativas al eje (0 a 1).
- **`engine`:** `LuaLatex` o `PdfLatex`.
- **`residuals_panel`:** agrega debajo un panel con los residuos de los ajustes.

## Exportación

```json
{ "output_dir": null, "file_stem": "grafico", "pdf": true, "png": false, "png_dpi": 300, "svg": false,
  "tex_standalone": false, "tex_snippet": false }
```

En la línea de comandos, `--formatos` y `--salida` reemplazan estos valores. `tex_snippet` genera solo el `tikzpicture`, para `\input{}` en un informe; su preámbulo necesita `pgfplots` y `siunitx`.

## Consejos

- **Unidades:** con `\unit{…}` de siunitx (`\unit{m/s^2}`, `\unit{\ohm}`, `\unit{\degreeCelsius}`).
- **Leyenda y cuadro de resultados:** ubícalos en esquinas sin datos. Si un ajuste tiene varias series, usa `"results": {"title": true}` para distinguirlas.
- **Modelos no lineales:** da valores iniciales del orden correcto. Con ruido o mala semilla, usa `"method": "NelderMead"`.
- **Errores en x:** usa `EffectiveVariance` u `Odr`; `Auto` elige `EffectiveVariance` si hay `x_error`.
- **Proyectos de ejemplo:** `ejemplos/proyectos/` (en la carpeta de esta skill; los Excel están en `ejemplos/`) tiene 8 proyectos completos (caída libre, Ohm, RC, oscilador, enfriamiento, resonancia con eje log, fotoeléctrico, Boyle con residuos). Úsalos como modelo.
