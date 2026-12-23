//! Del proyecto al gráfico: lee las series, ajusta, estima incertidumbres y
//! arma la [`Scene`] que dibuja el generador LaTeX. La interfaz usa estas
//! mismas funciones.

use crate::i18n::t;
use std::collections::HashMap;

use crate::config::{AxisScale, LineStyle, ProjectConfig};
use crate::data::{SeriesData, Workbook, load_series};
use crate::fit::{FitData, FitOptions, FitResult, build_model, fit};
use crate::model::{LatexOptions, Model, symbol_latex};
use crate::render::scene::{Scene, SceneBand, SceneCurve, ScenePoints, SceneResiduals};
use crate::uncertainty::{
    GoodnessOfFit, SigFigs, UncertaintyResult, confidence_band, estimate, goodness_of_fit,
};

pub struct FitOutcome {
    pub model: Model,
    pub options: FitOptions,
    pub result: FitResult,
    pub uncertainty: Result<UncertaintyResult, String>,
    pub goodness: GoodnessOfFit,
}

/// Un ajuste aplicado a una serie.
pub struct FitRun {
    pub fit_id: u32,
    pub series_id: u32,
    pub outcome: Result<FitOutcome, String>,
}

/// Resultado de leer y ajustar todo el proyecto.
pub struct Computed {
    pub series: HashMap<u32, Result<SeriesData, String>>,
    pub fits: Vec<FitRun>,
    pub references: HashMap<u32, Result<Model, String>>,
}

pub fn compute(project: &ProjectConfig, book: Option<&Workbook>) -> Computed {
    let series = project
        .series
        .iter()
        .map(|s| {
            let data = match book {
                Some(b) => load_series(b, s).map_err(|e| e.to_string()),
                None => Err(t("no hay un archivo Excel abierto", "no Excel file is open").to_owned()),
            };
            (s.id, data)
        })
        .collect::<HashMap<_, _>>();

    let mut fits = Vec::new();
    for f in project.fits.iter().filter(|f| f.enabled) {
        for &sid in &f.series_ids {
            let outcome = match series.get(&sid) {
                None => Err(tf!("la serie {sid} no existe" => "series {sid} does not exist")),
                Some(Err(e)) => Err(e.clone()),
                Some(Ok(data)) => run_fit(f, data),
            };
            fits.push(FitRun { fit_id: f.id, series_id: sid, outcome });
        }
    }

    let references = project
        .references
        .iter()
        .map(|r| {
            let consts: Vec<(String, f64)> = r.constants.iter().map(|c| (c.name.clone(), c.value)).collect();
            (r.id, Model::new(&r.expression, &r.variable, &[], &consts).map_err(|e| e.to_string()))
        })
        .collect();

    Computed { series, fits, references }
}

fn run_fit(cfg: &crate::config::FitConfig, data: &SeriesData) -> Result<FitOutcome, String> {
    let model = build_model(&cfg.model).map_err(|e| e.to_string())?;
    let options = FitOptions::from_config(cfg);
    let fd = FitData::from(data);
    let result = fit(&model, &fd, &options).map_err(|e| e.to_string())?;
    let uncertainty = estimate(&model, &fd, &options, &result, &cfg.uncertainty).map_err(|e| e.to_string());
    let goodness = goodness_of_fit(&result, &data.y);
    Ok(FitOutcome { model, options, result, uncertainty, goodness })
}

/// Símbolos LaTeX elegidos por el usuario para los parámetros de un ajuste.
pub fn latex_options(cfg: &crate::config::FitConfig, decimal_comma: bool) -> LatexOptions {
    let mut opts = LatexOptions { decimal_comma, ..Default::default() };
    for p in &cfg.model.parameters {
        if !p.latex.trim().is_empty() {
            opts.symbols.insert(p.name.clone(), p.latex.clone());
        }
    }
    opts
}

/// La coma decimal del proyecto se toma del formato del eje y.
pub fn decimal_comma(project: &ProjectConfig) -> bool {
    crate::i18n::decimal_comma(project.y_axis.number_format.decimal_comma)
}

fn sample_x(range: (f64, f64), n: u32, log: bool) -> Vec<f64> {
    let n = n.max(2) as usize;
    let (a, b) = range;
    (0..n)
        .map(|i| {
            let t = i as f64 / (n - 1) as f64;
            if log && a > 0.0 && b > 0.0 {
                (a.ln() + t * (b.ln() - a.ln())).exp()
            } else {
                a + t * (b - a)
            }
        })
        .collect()
}

/// Intervalo x del gráfico: el manual, o el de los datos con un 5 % de margen.
fn x_range(project: &ProjectConfig, computed: &Computed) -> (f64, f64) {
    let log = project.x_axis.scale == AxisScale::Log10;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for s in project.series.iter().filter(|s| s.visible) {
        if let Some(Ok(d)) = computed.series.get(&s.id) {
            for (i, &x) in d.x.iter().enumerate() {
                let e = d.x_err.as_ref().filter(|_| s.error_bars).map_or(0.0, |e| e[i]);
                if !log || x - e > 0.0 {
                    lo = lo.min(x - e);
                }
                hi = hi.max(x + e);
            }
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        (lo, hi) = (if log { 1.0 } else { 0.0 }, 10.0);
    }
    if hi <= lo {
        let d = if lo == 0.0 { 1.0 } else { lo.abs() * 0.1 };
        (lo, hi) = (lo - d, hi + d);
    }
    let (lo, hi) = if log && lo > 0.0 {
        let f = (hi / lo).powf(0.05);
        (lo / f, hi * f)
    } else {
        let pad = 0.05 * (hi - lo);
        (lo - pad, hi + pad)
    };
    (project.x_axis.min.unwrap_or(lo), project.x_axis.max.unwrap_or(hi))
}

pub fn build_scene(project: &ProjectConfig, computed: &Computed) -> Scene {
    let mut scene = Scene { x_range: x_range(project, computed), ..Default::default() };
    let legend_on = project.figure.legend.show;
    let log = project.x_axis.scale == AxisScale::Log10;
    let comma = decimal_comma(project);
    let series_cfg: HashMap<u32, &crate::config::SeriesConfig> = project.series.iter().map(|s| (s.id, s)).collect();

    for s in &project.series {
        if let Some(Err(e)) = computed.series.get(&s.id) {
            scene.warnings.push(tf!("serie «{}»: {e}" => "series “{}”: {e}", s.label));
        }
    }

    // Referencias primero: quedan debajo de ajustes y datos.
    for r in project.references.iter().filter(|r| r.enabled) {
        match computed.references.get(&r.id) {
            Some(Ok(model)) => {
                let xs = sample_x(r.domain.unwrap_or(scene.x_range), r.samples, log);
                let points = xs.iter().map(|&x| (x, model.eval(x, &[]))).collect();
                let label = if r.label.trim().is_empty() {
                    let eq = if r.latex_override.trim().is_empty() {
                        model.to_latex(&LatexOptions { decimal_comma: comma, ..Default::default() })
                    } else {
                        r.latex_override.clone()
                    };
                    format!("${eq}$")
                } else {
                    r.label.clone()
                };
                let color = r.line.color.unwrap_or(crate::config::Rgb::GRAY);
                scene.curves.push(SceneCurve {
                    legend: (legend_on && r.show_in_legend).then_some(label),
                    line: LineStyle { color: Some(color), ..r.line.clone() },
                    color,
                    points,
                    band: None,
                });
            }
            Some(Err(e)) => scene.warnings.push(tf!("función de referencia: {e}" => "reference function: {e}")),
            None => {}
        }
    }

    for run in &computed.fits {
        let Some(cfg) = project.fits.iter().find(|f| f.id == run.fit_id) else { continue };
        let Some(series) = series_cfg.get(&run.series_id) else { continue };
        let out = match &run.outcome {
            Ok(o) => o,
            Err(e) => {
                scene.warnings.push(tf!("ajuste de «{}»: {e}" => "fit of “{}”: {e}", series.label));
                continue;
            }
        };
        for w in &out.result.warnings {
            scene.warnings.push(tf!("ajuste de «{}»: {w}" => "fit of “{}”: {w}", series.label));
        }
        let Some(Ok(data)) = computed.series.get(&run.series_id) else { continue };
        if !series.visible {
            continue;
        }

        let domain = cfg.domain.unwrap_or_else(|| {
            let lo = data.x.iter().copied().fold(f64::INFINITY, f64::min);
            let hi = data.x.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            (lo, hi)
        });
        let xs = sample_x(domain, cfg.samples, log);
        let points = xs.iter().map(|&x| (x, out.model.eval(x, &out.result.params))).collect();
        let band = match (&out.uncertainty, cfg.show_band) {
            (Ok(u), true) => {
                let b = confidence_band(&out.model, &out.result, u, &xs);
                Some(SceneBand {
                    points: xs.iter().zip(b).map(|(&x, (lo, hi))| (x, lo, hi)).collect(),
                    opacity: cfg.band_opacity,
                })
            }
            (Err(e), true) => {
                scene.warnings.push(tf!("banda de «{}»: {e}" => "band of “{}”: {e}", series.label));
                None
            }
            _ => None,
        };
        let mut label = if cfg.label.trim().is_empty() { t("Ajuste", "Fit").to_owned() } else { cfg.label.clone() };
        if cfg.series_ids.len() > 1 {
            label = format!("{label} ({})", series.label);
        }
        if cfg.legend_r2 && out.goodness.r_squared.is_finite() {
            label = format!("{label} ($R^2 = {}$)", r2_latex(out.goodness.r_squared, comma));
        }
        let color = cfg.line.color.unwrap_or(series.color);
        scene.curves.push(SceneCurve {
            legend: (legend_on && cfg.show_in_legend).then_some(label),
            line: LineStyle { color: Some(color), ..cfg.line.clone() },
            color,
            points,
            band,
        });

        if project.figure.residuals_panel {
            scene.residuals.push(SceneResiduals {
                color: series.color,
                marker: series.marker,
                marker_size_pt: series.marker_size_pt,
                error_cap_pt: series.error_cap_pt,
                x: data.x.clone(),
                residuals: out.result.residuals.clone(),
                y_err: data.y_err.clone().filter(|_| series.error_bars),
            });
        }

        if cfg.show_in_results_box {
            match &out.uncertainty {
                Ok(u) => scene.results_box.extend(results_lines(cfg, out, u, comma, &series.label)),
                Err(e) => scene.warnings.push(tf!("incertidumbre de «{}»: {e}" => "uncertainty of “{}”: {e}", series.label)),
            }
        }
    }

    for s in project.series.iter().filter(|s| s.visible) {
        let Some(Ok(d)) = computed.series.get(&s.id) else { continue };
        scene.points.push(ScenePoints {
            legend: (legend_on && s.show_in_legend).then(|| s.label.clone()),
            color: s.color,
            marker: s.marker,
            marker_size_pt: s.marker_size_pt,
            error_cap_pt: s.error_cap_pt,
            connect: s.connect_points.clone(),
            x: d.x.clone(),
            y: d.y.clone(),
            x_err: d.x_err.clone().filter(|_| s.error_bars),
            y_err: d.y_err.clone().filter(|_| s.error_bars),
        });
    }
    scene
}

/// `$g = \left(9{,}79 \pm 0{,}02\right)$\,\unit{m/s^2}` para cada parámetro libre.
/// R² con los decimales justos para que se vea la diferencia con 1
/// (0,950 · 0,9987 · 0,99983).
pub fn r2_latex(r2: f64, comma: bool) -> String {
    let decimals = if r2 < 1.0 { ((-(1.0 - r2).log10()).ceil() as i32 + 1).clamp(3, 6) as usize } else { 3 };
    let s = format!("{r2:.decimals$}");
    if comma { s.replace('.', "{,}") } else { s }
}

/// Número con 3 cifras significativas, en LaTeX.
fn sig3(v: f64, comma: bool) -> String {
    if !v.is_finite() {
        return "\\text{—}".into();
    }
    let mag = if v == 0.0 { 0 } else { v.abs().log10().floor() as i32 };
    if !(-3..5).contains(&mag) {
        let r = crate::uncertainty::round_gum(v, f64::NAN, SigFigs::Auto, Some(true));
        let m = format!("{:.2}", r.value);
        let m = if comma { m.replace('.', "{,}") } else { m };
        return format!("{m} \\times 10^{{{}}}", r.exponent);
    }
    let d = (2 - mag).max(0) as usize;
    let s = format!("{v:.d$}");
    if comma { s.replace('.', "{,}") } else { s }
}

/// Ecuación ajustada con los valores numéricos (redondeados según su error).
fn fitted_equation(cfg: &crate::config::FitConfig, u: &UncertaintyResult, comma: bool) -> Option<String> {
    let expr = crate::model::parse(&cfg.model.expression).ok()?;
    let values: HashMap<&str, f64> = cfg
        .model
        .parameters
        .iter()
        .zip(&u.params)
        .map(|(pc, p)| {
            let v = if p.fixed {
                p.value
            } else {
                let r = p.rounded(SigFigs::Auto, Some(false));
                r.value * 10f64.powi(r.exponent)
            };
            (pc.name.as_str(), v)
        })
        .collect();
    let substituted = expr.substitute(&|n| values.get(n).map(|v| crate::model::Expr::Num(*v)));
    let simplified = crate::model::simplify::simplify(&substituted);
    let rhs = crate::model::to_latex(&simplified, &LatexOptions { decimal_comma: comma, ..Default::default() });
    let lhs = if cfg.results.equation_lhs.trim().is_empty() { "y" } else { cfg.results.equation_lhs.trim() };
    Some(format!("${lhs} = {rhs}$"))
}

fn results_lines(cfg: &crate::config::FitConfig, out: &FitOutcome, u: &UncertaintyResult, comma: bool, series: &str) -> Vec<String> {
    let items = &cfg.results;
    let g = &out.goodness;
    let mut lines = Vec::new();
    if items.title {
        // Con varias series, el título dice a cuál corresponde.
        let title = match (cfg.label.trim().is_empty(), cfg.series_ids.len() > 1) {
            (false, true) => format!("{} ({series})", cfg.label),
            (false, false) => cfg.label.clone(),
            (true, _) => series.to_owned(),
        };
        lines.push(format!("\\textbf{{{title}}}"));
    }
    if items.equation
        && let Some(eq) = fitted_equation(cfg, u, comma)
    {
        lines.push(eq);
    }
    for (i, p) in u.params.iter().enumerate() {
        if p.fixed || !items.parameters {
            continue;
        }
        let pc = &cfg.model.parameters[i];
        let symbol = if pc.latex.trim().is_empty() { symbol_latex(&pc.name) } else { pc.latex.clone() };
        let value = p.rounded(SigFigs::Auto, None);
        let body = if value.exponent == 0 && !pc.unit.trim().is_empty() {
            format!("\\left({}\\right)", value.latex(comma))
        } else {
            value.latex(comma)
        };
        let unit = if pc.unit.trim().is_empty() { String::new() } else { format!("\\,\\unit{{{}}}", pc.unit) };
        lines.push(format!("${symbol} = {body}${unit}"));
    }
    if items.r_squared && g.r_squared.is_finite() {
        lines.push(format!("$R^2 = {}$", r2_latex(g.r_squared, comma)));
    }
    if items.adj_r_squared
        && let Some(r) = g.adj_r_squared
    {
        lines.push(tf!("$R^2_{{\\mathrm{{aj}}}} = {}$" => "$R^2_{{\\mathrm{{adj}}}} = {}$", r2_latex(r, comma)));
    }
    if items.chi2 {
        lines.push(format!("$\\chi^2 = {}$", sig3(g.chi2, comma)));
    }
    // χ²_red solo tiene sentido con errores (pesos).
    if items.chi2_red
        && out.result.weighted
        && let Some(chi) = g.reduced_chi2
    {
        let s = format!("{chi:.2}");
        let s = if comma { s.replace('.', "{,}") } else { s };
        lines.push(format!("$\\chi^2_\\nu = {s}$"));
    }
    if items.p_value
        && let Some(p) = g.p_value
    {
        lines.push(format!("$p = {}$", sig3(p, comma)));
    }
    if items.residual_std
        && let Some(s) = g.residual_std
    {
        lines.push(format!("$s = {}$", sig3(s, comma)));
    }
    if items.points {
        lines.push(format!("$n = {}$, $\\nu = {}$", g.n, g.dof));
    }
    lines
}
