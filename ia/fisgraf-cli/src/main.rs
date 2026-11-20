// FisGraf y FisErr © 2026 Martín Álvarez de Araya. Todos los derechos reservados (ver LICENSE).
//! `fisgraf-cli`: acceso por línea de comandos a la lógica de FisGraf, pensado
//! para usarse desde scripts o por Claude como herramienta. Entrada y salida
//! en JSON (la entrada puede venir de un archivo o de la entrada estándar con `-`).
//!
//! ```text
//! fisgraf-cli errores  <entrada.json|->   propagación de errores
//! fisgraf-cli ajustar  <entrada.json|->   ajuste de un modelo a datos
//! fisgraf-cli grafico  <proyecto.fisgraf.json> [--salida DIR] [--formatos pdf,png,svg,tex,tikz] [--dpi N]
//! fisgraf-cli plantilla <errores|ajustar|grafico>
//! fisgraf-cli mcp                          servidor MCP por stdio (ver mcp.rs)
//! ```

mod mcp;

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use fisgraf::config::*;
use fisgraf::data::{Workbook, load_series};
use fisgraf::fit::{FitData, FitOptions, fit};
use fisgraf::model::Model;
use fisgraf::propagation::{ALL_METHODS, formula_latex, propagate, sigma_expression, sigma_latex};
use fisgraf::uncertainty::{SigFigs, estimate, goodness_of_fit, round_gum};
use serde::Deserialize;
use serde_json::{Value, json};

const AYUDA: &str = "fisgraf-cli: cálculos de FisGraf desde la línea de comandos (JSON de entrada y de salida).
FisGraf y FisErr © 2026 Martín Álvarez de Araya. Uso gratuito citando al autor (ver LICENSE).

Uso:
  fisgraf-cli errores  <entrada.json | ->    Propaga errores: ecuación, variables medidas con σ y constantes.
  fisgraf-cli ajustar  <entrada.json | ->    Ajusta un modelo a datos (en el JSON, un CSV o un Excel).
  fisgraf-cli grafico  <proyecto.fisgraf.json> [--salida DIR] [--formatos pdf,png,svg,tex,tikz] [--dpi N]
                                             Genera el gráfico LaTeX de un proyecto e imprime los resultados.
  fisgraf-cli plantilla <errores | ajustar | grafico>
                                             Imprime un JSON de ejemplo para cada comando.
  fisgraf-cli mcp                            Servidor MCP por stdio, para aplicaciones de IA
                                             (Claude Desktop, Claude Code, Cursor, VS Code…).

La salida es JSON por la salida estándar. Si algo falla, se imprime {\"error\": \"…\"} y el código de salida es 1.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("mcp") {
        if let Err(e) = mcp::serve() {
            eprintln!("fisgraf-cli mcp: {e:#}");
            std::process::exit(1);
        }
        return;
    }
    match run(&args) {
        Ok(v) => println!("{}", serde_json::to_string_pretty(&v).expect("JSON")),
        Err(e) => {
            println!("{}", serde_json::to_string_pretty(&json!({ "error": format!("{e:#}") })).expect("JSON"));
            std::process::exit(1);
        }
    }
}

fn run(args: &[String]) -> anyhow::Result<Value> {
    let cmd = args.first().map(String::as_str).unwrap_or("ayuda");
    match cmd {
        "errores" => errores(&read_input(args.get(1))?),
        "ajustar" => ajustar(&read_input(args.get(1))?, args.get(1).map(Path::new)),
        "grafico" => grafico(&args[1..]),
        "plantilla" => plantilla(args.get(1).map(String::as_str).unwrap_or("")),
        "ayuda" | "-h" | "--help" => {
            println!("{AYUDA}");
            std::process::exit(0);
        }
        other => bail!("comando desconocido «{other}». Usa: errores, ajustar, grafico, plantilla, mcp o ayuda"),
    }
}

fn read_input(arg: Option<&String>) -> anyhow::Result<String> {
    match arg.map(String::as_str) {
        None => bail!("falta el archivo JSON de entrada (o «-» para leer de la entrada estándar)"),
        Some("-") => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s)?;
            Ok(s)
        }
        Some(p) => std::fs::read_to_string(p).with_context(|| format!("no se pudo leer {p}")),
    }
}

fn num_text(v: f64, comma: bool) -> String {
    let s = format!("{v}");
    if comma { s.replace('.', ",") } else { s }
}

// ---------------------------------------------------------------- errores

/// Una variable medida: `[valor, sigma]` o un objeto con más detalles.
#[derive(Deserialize)]
#[serde(untagged)]
enum VarIn {
    Pair(f64, f64),
    Full {
        valor: f64,
        sigma: f64,
        #[serde(default)]
        distribucion: Option<String>,
        #[serde(default)]
        unidad: Option<String>,
        #[serde(default)]
        latex: Option<String>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CorrIn {
    a: String,
    b: String,
    rho: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ErroresIn {
    #[serde(default = "default_name")]
    nombre: String,
    #[serde(default)]
    unidad: String,
    #[serde(default)]
    latex: String,
    ecuacion: String,
    #[serde(default)]
    variables: BTreeMap<String, VarIn>,
    #[serde(default)]
    constantes: BTreeMap<String, f64>,
    #[serde(default)]
    correlaciones: Vec<CorrIn>,
    #[serde(default)]
    metodo: Option<String>,
    #[serde(default)]
    nivel: Option<f64>,
    #[serde(default)]
    muestras: Option<u32>,
    #[serde(default = "yes")]
    coma_decimal: bool,
}

fn default_name() -> String {
    "f".into()
}

fn yes() -> bool {
    true
}

fn propagation_method(s: &str) -> anyhow::Result<PropagationMethod> {
    Ok(match s {
        "lineal" => PropagationMethod::Linear,
        "segundo_orden" => PropagationMethod::SecondOrder,
        "monte_carlo" => PropagationMethod::MonteCarlo,
        "kragten" => PropagationMethod::Kragten,
        "cota_maxima" => PropagationMethod::MaxBound,
        other => bail!("método «{other}» desconocido: lineal, segundo_orden, monte_carlo, kragten o cota_maxima"),
    })
}

fn propagation_method_name(m: PropagationMethod) -> &'static str {
    match m {
        PropagationMethod::Linear => "lineal",
        PropagationMethod::SecondOrder => "segundo_orden",
        PropagationMethod::MonteCarlo => "monte_carlo",
        PropagationMethod::Kragten => "kragten",
        PropagationMethod::MaxBound => "cota_maxima",
    }
}

fn errores(input: &str) -> anyhow::Result<Value> {
    let inp: ErroresIn = serde_json::from_str(input).context("JSON de entrada inválido para «errores»")?;
    let mut variables = Vec::new();
    for (name, v) in &inp.variables {
        let var = match v {
            VarIn::Pair(valor, sigma) => PropagationVariable { name: name.clone(), value: *valor, sigma: *sigma, ..Default::default() },
            VarIn::Full { valor, sigma, distribucion, unidad, latex } => PropagationVariable {
                name: name.clone(),
                value: *valor,
                sigma: *sigma,
                distribution: match distribucion.as_deref() {
                    None | Some("normal") => InputDistribution::Normal,
                    Some("uniforme") => InputDistribution::Uniform,
                    Some("triangular") => InputDistribution::Triangular,
                    Some(o) => bail!("distribución «{o}» desconocida: normal, uniforme o triangular"),
                },
                unit: unidad.clone().unwrap_or_default(),
                latex: latex.clone().unwrap_or_default(),
                ..Default::default()
            },
        };
        variables.push(var);
    }
    for (name, value) in &inp.constantes {
        variables.push(PropagationVariable { name: name.clone(), value: *value, constant: true, ..Default::default() });
    }
    let mut cfg = PropagationConfig {
        name: inp.nombre.clone(),
        unit: inp.unidad.clone(),
        latex: inp.latex.clone(),
        expression: inp.ecuacion.clone(),
        variables,
        correlations: inp.correlaciones.iter().map(|c| Correlation { a: c.a.clone(), b: c.b.clone(), rho: c.rho }).collect(),
        ..Default::default()
    };
    if let Some(m) = &inp.metodo {
        cfg.method = propagation_method(m)?;
    }
    if let Some(n) = inp.nivel {
        cfg.confidence_level = n;
    }
    if let Some(s) = inp.muestras {
        cfg.samples = s;
    }
    let report = propagate(&cfg)?;
    let comma = inp.coma_decimal;
    let r = report.get(cfg.method);
    let rounded = round_gum(r.value, r.sigma, SigFigs::Auto, None);
    let methods: Vec<Value> = ALL_METHODS
        .iter()
        .map(|m| {
            let x = report.get(*m);
            json!({ "metodo": propagation_method_name(*m), "valor": x.value, "sigma": x.sigma, "intervalo": [x.interval.0, x.interval.1] })
        })
        .collect();
    let budget: Vec<Value> = report
        .budget
        .iter()
        .map(|b| json!({ "variable": b.name, "valor": b.value, "sigma": b.sigma, "sensibilidad": b.sensitivity, "aporte_pct": b.percent }))
        .collect();
    let derivs: BTreeMap<&str, String> = report.derivatives.iter().map(|(n, d)| (n.as_str(), d.to_string())).collect();
    Ok(json!({
        "magnitud": cfg.name,
        "unidad": cfg.unit,
        "metodo": propagation_method_name(cfg.method),
        "valor": r.value,
        "sigma": r.sigma,
        "error_relativo_pct": if r.value != 0.0 { 100.0 * r.sigma / r.value.abs() } else { f64::NAN },
        "resultado": format!("{} = {} {}", cfg.name, rounded.plain(comma), cfg.unit).trim_end(),
        "resultado_latex": fisgraf::gui::result_latex(&cfg, &report, comma),
        "nivel_confianza": cfg.confidence_level,
        "factor_cobertura": report.coverage_factor,
        "intervalo": [r.interval.0, r.interval.1],
        "funcion": cfg.expression,
        "funcion_error": sigma_expression(&cfg, &report).to_string(),
        "funcion_error_latex": sigma_latex(&cfg, &report, comma),
        "formula_latex": formula_latex(&cfg, &report, comma),
        "derivadas": derivs,
        "metodos": methods,
        "presupuesto": budget,
        "avisos": report.warnings,
    }))
}

// ---------------------------------------------------------------- ajustar

#[derive(Deserialize)]
#[serde(untagged)]
enum ParamIn {
    Initial(f64),
    Full {
        inicial: f64,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
        #[serde(default)]
        fijo: bool,
        #[serde(default)]
        unidad: Option<String>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DatosIn {
    x: Vec<f64>,
    y: Vec<f64>,
    #[serde(default)]
    sx: Option<Vec<f64>>,
    #[serde(default)]
    sy: Option<Vec<f64>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AjustarIn {
    /// Datos en línea…
    #[serde(default)]
    datos: Option<DatosIn>,
    /// …o un archivo (CSV o Excel) con rangos.
    #[serde(default)]
    archivo: Option<String>,
    #[serde(default)]
    x: Option<String>,
    #[serde(default)]
    y: Option<String>,
    #[serde(default)]
    sx: Option<String>,
    #[serde(default)]
    sy: Option<String>,
    modelo: String,
    #[serde(default = "default_var")]
    variable: String,
    parametros: BTreeMap<String, ParamIn>,
    #[serde(default)]
    orden_parametros: Option<Vec<String>>,
    #[serde(default)]
    metodo: Option<String>,
    #[serde(default)]
    incertidumbre: Option<String>,
    #[serde(default)]
    covarianza: Option<String>,
    #[serde(default)]
    nivel: Option<f64>,
    #[serde(default = "yes")]
    usar_pesos: bool,
    #[serde(default = "yes")]
    coma_decimal: bool,
}

fn default_var() -> String {
    "x".into()
}

fn fit_method(s: &str) -> anyhow::Result<FitMethod> {
    Ok(match s {
        "auto" => FitMethod::Auto,
        "lineal" => FitMethod::Linear,
        "levenberg_marquardt" | "lm" => FitMethod::LevenbergMarquardt,
        "gauss_newton" => FitMethod::GaussNewton,
        "nelder_mead" => FitMethod::NelderMead,
        "varianza_efectiva" => FitMethod::EffectiveVariance,
        "odr" => FitMethod::Odr,
        o => bail!("método de ajuste «{o}» desconocido: auto, lineal, levenberg_marquardt, gauss_newton, nelder_mead, varianza_efectiva u odr"),
    })
}

fn fit_method_name(m: FitMethod) -> &'static str {
    match m {
        FitMethod::Auto => "auto",
        FitMethod::Linear => "lineal",
        FitMethod::LevenbergMarquardt => "levenberg_marquardt",
        FitMethod::GaussNewton => "gauss_newton",
        FitMethod::NelderMead => "nelder_mead",
        FitMethod::EffectiveVariance => "varianza_efectiva",
        FitMethod::Odr => "odr",
    }
}

fn ajustar(input: &str, input_path: Option<&Path>) -> anyhow::Result<Value> {
    let inp: AjustarIn = serde_json::from_str(input).context("JSON de entrada inválido para «ajustar»")?;
    // Datos: en línea o desde un archivo (relativo al JSON de entrada).
    let data = match (&inp.datos, &inp.archivo) {
        (Some(d), _) => fisgraf::data::SeriesData { x: d.x.clone(), y: d.y.clone(), x_err: d.sx.clone(), y_err: d.sy.clone(), skipped: vec![] },
        (None, Some(file)) => {
            let mut path = PathBuf::from(file);
            if path.is_relative()
                && let Some(dir) = input_path.and_then(|p| p.parent())
            {
                path = dir.join(path);
            }
            let book = Workbook::open(&path)?;
            let range = |r: &Option<String>| r.clone().map_or(ErrorSpec::None, ErrorSpec::Range);
            let series = SeriesConfig {
                label: "datos".into(),
                x_range: inp.x.clone().context("falta «x» (rango, p. ej. \"A2:A\")")?,
                y_range: inp.y.clone().context("falta «y» (rango, p. ej. \"B2:B\")")?,
                x_error: range(&inp.sx),
                y_error: range(&inp.sy),
                ..Default::default()
            };
            load_series(&book, &series)?
        }
        (None, None) => bail!("faltan los datos: usa «datos» con x, y (y opcionalmente sx, sy) o «archivo» con rangos"),
    };

    // Parámetros en el orden pedido (o el de la ecuación).
    let order: Vec<String> = match &inp.orden_parametros {
        Some(o) => o.clone(),
        None => fisgraf::model::suggest_parameters(&inp.modelo, &inp.variable, &[])?
            .into_iter()
            .filter(|n| inp.parametros.contains_key(n))
            .collect(),
    };
    for name in inp.parametros.keys() {
        if !order.contains(name) {
            bail!("el parámetro «{name}» no aparece en el modelo");
        }
    }
    let mut params = Vec::new();
    for name in &order {
        let p = inp.parametros.get(name).with_context(|| format!("falta el valor inicial del parámetro «{name}»"))?;
        params.push(match p {
            ParamIn::Initial(v) => ParameterConfig { name: name.clone(), initial: *v, ..Default::default() },
            ParamIn::Full { inicial, min, max, fijo, unidad } => ParameterConfig {
                name: name.clone(),
                initial: *inicial,
                lower: *min,
                upper: *max,
                fixed: *fijo,
                unit: unidad.clone().unwrap_or_default(),
                ..Default::default()
            },
        });
    }
    let mut cfg = FitConfig {
        model: ModelConfig { expression: inp.modelo.clone(), variable: inp.variable.clone(), parameters: params, latex_override: String::new() },
        ..Default::default()
    };
    if let Some(m) = &inp.metodo {
        cfg.method = fit_method(m)?;
    }
    cfg.settings.use_weights = inp.usar_pesos;
    if let Some(u) = &inp.incertidumbre {
        cfg.uncertainty.method = match u.as_str() {
            "covarianza" => UncertaintyMethod::Covariance,
            "bootstrap" => UncertaintyMethod::Bootstrap,
            "monte_carlo" => UncertaintyMethod::MonteCarlo,
            "jackknife" => UncertaintyMethod::Jackknife,
            "perfil" => UncertaintyMethod::ChiSquareProfile,
            o => bail!("incertidumbre «{o}» desconocida: covarianza, bootstrap, monte_carlo, jackknife o perfil"),
        };
    }
    if let Some(c) = &inp.covarianza {
        cfg.uncertainty.covariance_mode = match c.as_str() {
            "escalada" => CovarianceMode::ScaledByReducedChi2,
            "absoluta" => CovarianceMode::Absolute,
            o => bail!("covarianza «{o}» desconocida: escalada o absoluta"),
        };
    }
    if let Some(n) = inp.nivel {
        cfg.uncertainty.confidence_level = n;
    }

    let names: Vec<String> = cfg.model.parameters.iter().map(|p| p.name.clone()).collect();
    let model = Model::new(&cfg.model.expression, &cfg.model.variable, &names, &[])?;
    let opts = FitOptions::from_config(&cfg);
    let fd = FitData::from(&data);
    let result = fit(&model, &fd, &opts)?;
    let unc = estimate(&model, &fd, &opts, &result, &cfg.uncertainty)?;
    let g = goodness_of_fit(&result, &data.y);
    let comma = inp.coma_decimal;

    let params: Vec<Value> = names
        .iter()
        .zip(&unc.params)
        .zip(&cfg.model.parameters)
        .map(|((n, p), pc)| {
            let text = if p.fixed {
                format!("{n} = {} (fijo)", num_text(p.value, comma))
            } else {
                format!("{n} = {} {}", p.rounded(SigFigs::Auto, None).plain(comma), pc.unit).trim_end().to_owned()
            };
            json!({
                "nombre": n, "valor": p.value, "sigma": p.sigma, "menos": p.minus, "mas": p.plus,
                "intervalo": [p.ci_low, p.ci_high], "fijo": p.fixed, "texto": text,
            })
        })
        .collect();
    let free_names: Vec<&String> = unc.free.iter().map(|&i| &names[i]).collect();
    let corr: Vec<Vec<f64>> = (0..unc.free.len()).map(|a| (0..unc.free.len()).map(|b| unc.correlation[(a, b)]).collect()).collect();
    Ok(json!({
        "modelo": cfg.model.expression,
        "metodo": fit_method_name(result.method),
        "convergio": result.converged,
        "iteraciones": result.iterations,
        "con_pesos": result.weighted,
        "parametros": params,
        "nivel_confianza": unc.confidence_level,
        "estadisticos": {
            "n": g.n, "gl": g.dof, "chi2": g.chi2, "chi2_red": g.reduced_chi2, "p_valor": g.p_value,
            "r2": g.r_squared, "r2_ajustado": g.adj_r_squared, "s_residuos": g.residual_std,
            "aic": g.aic, "aicc": g.aicc, "bic": g.bic,
        },
        "correlacion": { "parametros": free_names, "matriz": corr },
        "residuos": result.residuals,
        "avisos": result.warnings.iter().chain(&unc.warnings).collect::<Vec<_>>(),
    }))
}

// ---------------------------------------------------------------- grafico

fn grafico(args: &[String]) -> anyhow::Result<Value> {
    let path = PathBuf::from(args.first().context("falta el archivo del proyecto (.fisgraf.json)")?);
    let mut project = ProjectConfig::load(&path)?;
    let mut out_dir = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--salida" => {
                out_dir = Some(PathBuf::from(args.get(i + 1).context("falta la carpeta después de --salida")?));
                i += 2;
            }
            "--formatos" => {
                let list = args.get(i + 1).context("falta la lista después de --formatos")?;
                let e = &mut project.export;
                (e.pdf, e.png, e.svg, e.tex_standalone, e.tex_snippet) = (false, false, false, false, false);
                for f in list.split(',') {
                    match f.trim() {
                        "pdf" => e.pdf = true,
                        "png" => e.png = true,
                        "svg" => e.svg = true,
                        "tex" => e.tex_standalone = true,
                        "tikz" => e.tex_snippet = true,
                        o => bail!("formato «{o}» desconocido: pdf, png, svg, tex o tikz"),
                    }
                }
                i += 2;
            }
            "--dpi" => {
                project.export.png_dpi = args.get(i + 1).context("falta el número después de --dpi")?.parse()?;
                i += 2;
            }
            o => bail!("opción «{o}» desconocida"),
        }
    }
    let dir = out_dir
        .or_else(|| project.export.output_dir.clone())
        .or_else(|| path.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    let book = match &project.excel_path {
        Some(p) => Some(Workbook::open(p)?),
        None => None,
    };
    let computed = fisgraf::pipeline::compute(&project, book.as_ref());
    let scene = fisgraf::pipeline::build_scene(&project, &computed);
    let report = fisgraf::render::export(&project, &scene, &dir)?;

    let comma = fisgraf::pipeline::decimal_comma(&project);
    let mut fits = Vec::new();
    for run in &computed.fits {
        let series = project.series_by_id(run.series_id).map_or("?".to_owned(), |s| s.label.clone());
        let fit_cfg = project.fits.iter().find(|f| f.id == run.fit_id);
        match &run.outcome {
            Err(e) => fits.push(json!({ "serie": series, "error": e })),
            Ok(o) => {
                let params: Vec<Value> = match &o.uncertainty {
                    Ok(u) => o
                        .model
                        .params()
                        .iter()
                        .zip(&u.params)
                        .map(|(n, p)| json!({ "nombre": n, "valor": p.value, "sigma": p.sigma, "texto": p.rounded(SigFigs::Auto, None).plain(comma) }))
                        .collect(),
                    Err(e) => vec![json!({ "error": e })],
                };
                fits.push(json!({
                    "ajuste": fit_cfg.map(|f| f.label.clone()),
                    "serie": series,
                    "metodo": fit_method_name(o.result.method),
                    "convergio": o.result.converged,
                    "parametros": params,
                    "r2": o.goodness.r_squared,
                    "chi2_red": o.goodness.reduced_chi2,
                }));
            }
        }
    }
    Ok(json!({
        "archivos": report.files,
        "ajustes": fits,
        "avisos": report.warnings.iter().chain(&scene.warnings).collect::<Vec<_>>(),
    }))
}

// ---------------------------------------------------------------- plantillas

fn plantilla(cmd: &str) -> anyhow::Result<Value> {
    Ok(match cmd {
        "errores" => json!({
            "nombre": "g",
            "unidad": "m/s^2",
            "ecuacion": "4*pi^2*L/T^2",
            "variables": {
                "L": { "valor": 1.000, "sigma": 0.0003, "distribucion": "uniforme", "unidad": "m" },
                "T": [2.007, 0.005]
            },
            "constantes": {},
            "correlaciones": [],
            "metodo": "lineal",
            "nivel": 0.95,
            "coma_decimal": true
        }),
        "ajustar" => json!({
            "datos": { "x": [0.1, 0.2, 0.3, 0.4, 0.5], "y": [0.05, 0.20, 0.44, 0.79, 1.22], "sy": [0.01, 0.01, 0.01, 0.01, 0.01] },
            "modelo": "0.5*g*t^2",
            "variable": "t",
            "parametros": { "g": { "inicial": 9.0, "min": 0, "unidad": "m/s^2" } },
            "metodo": "auto",
            "incertidumbre": "covarianza",
            "covarianza": "absoluta",
            "nivel": 0.95
        }),
        "grafico" => json!({
            "excel_path": "datos.csv",
            "series": [{
                "id": 1, "label": "Mediciones",
                "x_range": "A2:A", "y_range": "B2:B",
                "y_error": { "Range": "C2:C" }
            }],
            "fits": [{
                "id": 2, "series_ids": [1], "label": "Ajuste",
                "model": { "expression": "a*x + b", "variable": "x", "parameters": [{ "name": "a", "initial": 1.0 }, { "name": "b", "initial": 0.0 }] },
                "show_in_results_box": true,
                "results": { "equation": true, "r_squared": true },
                "legend_r2": true
            }],
            "x_axis": { "label": "Tiempo $t$ [\\unit{s}]" },
            "y_axis": { "label": "Posición $x$ [\\unit{m}]" },
            "figure": { "results_box": { "show": true, "position": "NorthWest" } },
            "export": { "file_stem": "grafico", "pdf": true, "png": true }
        }),
        other => bail!("plantilla «{other}» desconocida: errores, ajustar o grafico"),
    })
}
