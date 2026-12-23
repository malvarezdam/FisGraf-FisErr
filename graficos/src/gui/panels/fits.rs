//! Pestaña Ajustes: líneas de tendencia con modelo teórico, parámetros,
//! método de ajuste y de incertidumbre.

use crate::i18n::t;
use egui::{RichText, Ui};

use crate::config::{FitConfig, ModelConfig, ParameterConfig, UncertaintyMethod};
use crate::fit::build_model;
use crate::gui::FisGrafApp;
use crate::gui::names::{
    BOOTSTRAP_KINDS, COVARIANCE_MODES, FIT_METHODS, UNCERTAINTY_METHODS, fit_method_help, uncertainty_help,
};
use crate::gui::text::latex_to_plain;
use crate::gui::widgets::{ERROR_COLOR, OK_COLOR, WARN_COLOR, combo, line_style_edit, number, optional_number};
use crate::model::{LatexOptions, suggest_parameters};

/// Ajusta la lista de parámetros a los nombres de la ecuación: agrega los
/// nuevos (valor inicial 1) y quita los que ya no aparecen. Conserva la
/// configuración de los que siguen.
pub fn sync_parameters(model: &mut ModelConfig) -> Result<(), String> {
    let names = suggest_parameters(&model.expression, &model.variable, &[]).map_err(|e| e.to_string())?;
    let old = std::mem::take(&mut model.parameters);
    model.parameters = names
        .into_iter()
        .map(|n| old.iter().find(|p| p.name == n).cloned().unwrap_or(ParameterConfig { name: n, ..Default::default() }))
        .collect();
    Ok(())
}

impl FisGrafApp {
    pub fn add_fit(&mut self) -> u32 {
        let id = self.project.next_id();
        let series = self.selected_series.or_else(|| self.project.series.first().map(|s| s.id));
        self.project.fits.push(FitConfig {
            id,
            series_ids: series.into_iter().collect(),
            label: t("Ajuste", "Fit").into(),
            ..Default::default()
        });
        self.selected_fit = Some(id);
        id
    }

    pub fn remove_fit(&mut self, id: u32) {
        let Some(pos) = self.project.fits.iter().position(|f| f.id == id) else { return };
        self.project.fits.remove(pos);
        self.selected_fit = self.project.fits.get(pos.min(self.project.fits.len().saturating_sub(1))).map(|f| f.id);
    }

    pub fn duplicate_fit(&mut self, id: u32) {
        let Some(pos) = self.project.fits.iter().position(|f| f.id == id) else { return };
        let new_id = self.project.next_id();
        let mut copy = self.project.fits[pos].clone();
        copy.id = new_id;
        copy.label = tf!("{} (copia)" => "{} (copy)", copy.label);
        self.project.fits.insert(pos + 1, copy);
        self.selected_fit = Some(new_id);
    }

    /// Estado del último cálculo de un ajuste, por serie.
    fn fit_status(&self, fit_id: u32) -> Vec<(String, Result<String, String>, Vec<String>)> {
        let comma = crate::pipeline::decimal_comma(&self.project);
        let Some(out) = &self.worker.latest else { return Vec::new() };
        out.computed
            .fits
            .iter()
            .filter(|r| r.fit_id == fit_id)
            .map(|r| {
                let series = self.project.series_by_id(r.series_id).map_or("?".into(), |s| latex_to_plain(&s.label));
                match &r.outcome {
                    Ok(o) => {
                        let mut s = if o.result.converged {
                            tf!("convergió en {} iteraciones" => "converged in {} iterations", o.result.iterations)
                        } else {
                            t("no convergió", "did not converge").to_owned()
                        };
                        if let Some(c) = o.result.reduced_chi2() {
                            let c = format!("{c:.3}");
                            s += &format!(" · χ²_red = {}", if comma { c.replace('.', ",") } else { c });
                        }
                        let mut warnings = o.result.warnings.clone();
                        match &o.uncertainty {
                            Ok(u) => warnings.extend(u.warnings.iter().cloned()),
                            Err(e) => warnings.push(tf!("incertidumbre: {e}" => "uncertainty: {e}")),
                        }
                        (series, if o.result.converged { Ok(s) } else { Err(s) }, warnings)
                    }
                    Err(e) => (series, Err(e.clone()), Vec::new()),
                }
            })
            .collect()
    }

    pub(crate) fn fits_panel(&mut self, ui: &mut Ui) {
        if self.selected_fit.is_none_or(|id| !self.project.fits.iter().any(|f| f.id == id)) {
            self.selected_fit = self.project.fits.first().map(|f| f.id);
        }
        ui.heading(t("Líneas de tendencia", "Trend lines"));
        ui.weak(t("Ajusta una ecuación teórica a una o varias series y calcula el error de cada parámetro.", "Fits a theoretical equation to one or more series and calculates the error of each parameter."));
        let sel = self.selected_fit.filter(|id| self.project.fits.iter().any(|f| f.id == *id));
        ui.horizontal(|ui| {
            if ui.button(t("+ Nuevo ajuste", "+ New fit")).clicked() {
                self.add_fit();
            }
            if let Some(id) = sel {
                if ui.button(t("Duplicar", "Duplicate")).clicked() {
                    self.duplicate_fit(id);
                }
                if ui.button(t("Eliminar", "Delete")).clicked() {
                    self.remove_fit(id);
                }
            }
        });
        if self.project.fits.is_empty() {
            ui.label(t("No hay ajustes todavía.", "There are no fits yet."));
            return;
        }
        for f in &mut self.project.fits {
            ui.horizontal(|ui| {
                ui.checkbox(&mut f.enabled, "").on_hover_text(t("Activo", "Active"));
                let text = format!("{}  ·  {}", latex_to_plain(&f.label), f.model.expression);
                if ui.selectable_label(sel == Some(f.id), text).clicked() {
                    self.selected_fit = Some(f.id);
                }
            });
        }
        ui.separator();

        let Some(id) = self.selected_fit else { return };
        let status = self.fit_status(id);
        let series: Vec<(u32, String, crate::config::Rgb)> =
            self.project.series.iter().map(|s| (s.id, latex_to_plain(&s.label), s.color)).collect();
        let comma = crate::pipeline::decimal_comma(&self.project);
        let box_visible = self.project.figure.results_box.show;
        let Some(f) = self.project.fits.iter_mut().find(|f| f.id == id) else { return };
        fit_editor(ui, f, &series, comma, box_visible);

        ui.separator();
        ui.strong(t("Resultado", "Result"));
        if status.is_empty() {
            ui.weak(t("Sin calcular (¿tiene series asignadas y activas?).", "Not calculated (does it have assigned and active series?)."));
        }
        for (name, st, warnings) in status {
            match st {
                Ok(s) => ui.colored_label(OK_COLOR, format!("✔ {name}: {s}")),
                Err(e) => ui.colored_label(ERROR_COLOR, format!("✖ {name}: {e}")),
            };
            for w in warnings {
                ui.colored_label(WARN_COLOR, format!("⚠ {w}"));
            }
        }
    }
}

fn fit_editor(ui: &mut Ui, f: &mut FitConfig, series: &[(u32, String, crate::config::Rgb)], comma: bool, box_visible: bool) {
    let id = f.id;
    egui::Grid::new(("ajuste", id)).num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label(t("Leyenda (LaTeX)", "Legend (LaTeX)"));
        ui.vertical(|ui| {
            ui.add(egui::TextEdit::singleline(&mut f.label).desired_width(240.0));
            ui.checkbox(&mut f.show_in_legend, t("En la leyenda", "In the legend"));
        });
        ui.end_row();
        ui.label(t("Aplicar a", "Apply to"));
        ui.vertical(|ui| {
            if series.is_empty() {
                ui.weak(t("Primero crea una serie.", "Create a series first."));
            }
            for (sid, name, _) in series {
                let mut on = f.series_ids.contains(sid);
                if ui.checkbox(&mut on, name).changed() {
                    if on {
                        f.series_ids.push(*sid);
                    } else {
                        f.series_ids.retain(|s| s != sid);
                    }
                }
            }
        });
        ui.end_row();
    });

    ui.add_space(6.0);
    ui.strong(t("Modelo teórico", "Theoretical model"));
    egui::Grid::new(("modelo", id)).num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label(t("Ecuación", "Equation"));
        ui.add(
            egui::TextEdit::singleline(&mut f.model.expression)
                .font(egui::TextStyle::Monospace)
                .hint_text("2*pi*sqrt(L/g)")
                .desired_width(260.0),
        )
        .on_hover_text(t("Operadores + - * / ^, funciones sin cos tan exp ln log10 sqrt abs…, constantes pi y e", "Operators + - * / ^, functions sin cos tan exp ln log10 sqrt abs…, constants pi and e"));
        ui.end_row();
        ui.label(t("Variable medida", "Measured variable"));
        ui.add(egui::TextEdit::singleline(&mut f.model.variable).desired_width(80.0));
        ui.end_row();
        ui.label(t("LaTeX propio", "Custom LaTeX"));
        ui.add(egui::TextEdit::singleline(&mut f.model.latex_override).hint_text(t("vacío = automático", "empty = automatic")).desired_width(260.0));
        ui.end_row();
    });

    let missing = suggest_parameters(&f.model.expression, &f.model.variable, &[]);
    // Se compara sin importar el orden: el usuario puede ordenar los parámetros como quiera.
    let mut names: Vec<&str> = f.model.parameters.iter().map(|p| p.name.as_str()).collect();
    names.sort_unstable();
    match &missing {
        Ok(found) if found.iter().map(String::as_str).ne(names.iter().copied()) => {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(WARN_COLOR, tf!("Parámetros en la ecuación: {}" => "Parameters in the equation: {}", found.join(", ")));
                if ui.button(t("Actualizar parámetros", "Update parameters")).clicked() {
                    let _ = sync_parameters(&mut f.model);
                }
            });
        }
        _ => {}
    }
    match build_model(&f.model) {
        Ok(model) => {
            let mut opts = LatexOptions { decimal_comma: comma, ..Default::default() };
            for p in &f.model.parameters {
                if !p.latex.trim().is_empty() {
                    opts.symbols.insert(p.name.clone(), p.latex.clone());
                }
            }
            let latex = if f.model.latex_override.trim().is_empty() { model.to_latex(&opts) } else { f.model.latex_override.clone() };
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("f = {}", latex_to_plain(&latex))).size(15.0));
                if ui.small_button(t("Copiar LaTeX", "Copy LaTeX")).clicked() {
                    ui.ctx().copy_text(latex.clone());
                }
            });
            if model.is_linear() {
                ui.weak(t("Lineal en los parámetros: «Automático» usará mínimos cuadrados lineales.", "Linear in the parameters: “Automatic” will use linear least squares."));
            }
        }
        Err(e) => {
            ui.colored_label(ERROR_COLOR, e.to_string());
        }
    }

    if !f.model.parameters.is_empty() {
        ui.add_space(4.0);
        egui::Grid::new(("parametros", id)).striped(true).spacing([8.0, 4.0]).show(ui, |ui| {
            for h in [t("Parámetro", "Parameter"), t("Inicial", "Initial"), t("Fijo", "Fixed"), t("Límites", "Limits"), t("Símbolo LaTeX", "LaTeX symbol"), t("Unidad (siunitx)", "Unit (siunitx)")] {
                ui.strong(h);
            }
            ui.end_row();
            for p in &mut f.model.parameters {
                ui.monospace(&p.name);
                number(ui, &mut p.initial);
                ui.checkbox(&mut p.fixed, "").on_hover_text(t("No se ajusta: queda en el valor inicial", "Not fitted: stays at the initial value"));
                ui.vertical(|ui| {
                    ui.horizontal(|ui| optional_number(ui, t("mín", "min"), &mut p.lower, p.initial - p.initial.abs().max(1.0)));
                    ui.horizontal(|ui| optional_number(ui, t("máx", "max"), &mut p.upper, p.initial + p.initial.abs().max(1.0)));
                });
                ui.add(egui::TextEdit::singleline(&mut p.latex).hint_text(crate::model::symbol_latex(&p.name)).desired_width(90.0));
                ui.add(egui::TextEdit::singleline(&mut p.unit).hint_text("m/s^2").desired_width(70.0));
                ui.end_row();
            }
        });
    }

    ui.add_space(6.0);
    ui.strong(t("Método de ajuste", "Fitting method"));
    combo(ui, (id, "metodo"), t("Método de ajuste", "Fitting method"), &mut f.method, &FIT_METHODS);
    ui.weak(fit_method_help(f.method));
    egui::CollapsingHeader::new(t("Opciones avanzadas", "Advanced options")).id_salt(("avanzadas", id)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(t("Iteraciones máximas", "Maximum iterations"));
            ui.add(egui::DragValue::new(&mut f.settings.max_iterations).range(1..=100_000));
        });
        ui.horizontal(|ui| {
            ui.label(t("Tolerancia", "Tolerance"));
            ui.add(egui::DragValue::new(&mut f.settings.tolerance).speed(1e-12).range(1e-16..=1e-2).custom_formatter(|v, _| format!("{v:.0e}")));
        });
        ui.checkbox(&mut f.settings.use_weights, t("Usar pesos 1/σ² (si hay errores)", "Use weights 1/σ² (if there are errors)"));
    });

    ui.add_space(6.0);
    ui.strong(t("Incertidumbre de los parámetros", "Parameter uncertainty"));
    let u = &mut f.uncertainty;
    combo(ui, (id, "incert"), t("Método de incertidumbre", "Uncertainty method"), &mut u.method, &UNCERTAINTY_METHODS);
    ui.weak(uncertainty_help(u.method));
    egui::Grid::new(("incertidumbre", id)).num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label(t("Covarianza", "Covariance"));
        combo(ui, (id, "cov"), t("Covarianza", "Covariance"), &mut u.covariance_mode, &COVARIANCE_MODES);
        ui.end_row();
        if u.method == UncertaintyMethod::Bootstrap {
            ui.label(t("Re-muestreo", "Resampling"));
            combo(ui, (id, "boot"), t("Tipo de bootstrap", "Bootstrap type"), &mut u.bootstrap_kind, &BOOTSTRAP_KINDS);
            ui.end_row();
        }
        if matches!(u.method, UncertaintyMethod::Bootstrap | UncertaintyMethod::MonteCarlo) {
            ui.label(t("Muestras", "Samples"));
            ui.add(egui::DragValue::new(&mut u.samples).range(10..=100_000).speed(10));
            ui.end_row();
            ui.label(t("Semilla", "Seed"));
            ui.horizontal(|ui| {
                let mut fixed = u.seed.is_some();
                if ui.checkbox(&mut fixed, t("fija (reproducible)", "fixed (reproducible)")).changed() {
                    u.seed = fixed.then_some(42);
                }
                if let Some(s) = &mut u.seed {
                    ui.add(egui::DragValue::new(s));
                }
            });
            ui.end_row();
        }
        ui.label(t("Nivel de confianza", "Confidence level"));
        let mut pct = u.confidence_level * 100.0;
        if ui.add(egui::Slider::new(&mut pct, 50.0..=99.9).suffix(" %").fixed_decimals(1)).changed() {
            u.confidence_level = pct / 100.0;
        }
        ui.end_row();
    });

    ui.add_space(6.0);
    ui.strong(t("Curva en el gráfico", "Curve in the plot"));
    let inherit = f.series_ids.first().and_then(|sid| series.iter().find(|s| s.0 == *sid)).map(|s| s.2);
    line_style_edit(ui, (id, "linea"), &mut f.line, Some(inherit.unwrap_or(crate::config::Rgb::BLACK)));
    ui.horizontal(|ui| {
        ui.checkbox(&mut f.show_band, t("Banda de confianza", "Confidence band"));
        if f.show_band {
            ui.add(egui::Slider::new(&mut f.band_opacity, 0.05..=0.8).text(t("opacidad", "opacity")));
        }
    });
    ui.horizontal(|ui| {
        let mut manual = f.domain.is_some();
        if ui.checkbox(&mut manual, t("Dominio manual", "Manual domain")).on_hover_text(t("Por defecto la curva cubre el rango de la serie", "By default the curve covers the range of the series")).changed() {
            f.domain = manual.then_some((0.0, 1.0));
        }
        if let Some((a, b)) = &mut f.domain {
            number(ui, a);
            ui.label(t("a", "to"));
            number(ui, b);
        }
    });
    ui.horizontal(|ui| {
        ui.label(t("Puntos de la curva", "Curve points"));
        ui.add(egui::DragValue::new(&mut f.samples).range(2..=5000));
    });
    ui.checkbox(&mut f.legend_r2, t("Agregar R² a la leyenda", "Add R² to the legend"));

    ui.add_space(6.0);
    ui.strong(t("Cuadro de resultados del gráfico", "Results box in the plot"));
    ui.checkbox(&mut f.show_in_results_box, t("Incluir este ajuste en el cuadro", "Include this fit in the box"));
    if f.show_in_results_box {
        let r = &mut f.results;
        ui.indent(("cuadro", id), |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut r.equation, t("Ecuación con los valores ajustados", "Equation with the fitted values"));
                if r.equation {
                    ui.label(t("lado izquierdo", "left-hand side"));
                    ui.add(egui::TextEdit::singleline(&mut r.equation_lhs).hint_text("y").desired_width(60.0));
                }
            });
            ui.checkbox(&mut r.parameters, t("Parámetros con su error", "Parameters with their error"));
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut r.r_squared, "R²");
                ui.checkbox(&mut r.adj_r_squared, t("R² ajustado", "Adjusted R²"));
                ui.checkbox(&mut r.chi2_red, "χ²_red").on_hover_text(t("Solo si la serie tiene errores", "Only if the series has errors"));
                ui.checkbox(&mut r.chi2, "χ²");
                ui.checkbox(&mut r.p_value, t("p-valor", "p-value"));
                ui.checkbox(&mut r.residual_std, t("s (residuos)", "s (residuals)"));
                ui.checkbox(&mut r.points, t("n y ν", "n and ν"));
                ui.checkbox(&mut r.title, t("Título", "Title"));
            });
        });
        if !box_visible {
            ui.colored_label(WARN_COLOR, t("El cuadro está oculto: actívalo en Estilo → Cuadro de resultados.", "The box is hidden: turn it on in Style → Results box."));
        }
    }
}
