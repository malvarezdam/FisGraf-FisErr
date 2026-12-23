//! Pestaña Estilo: tamaño, fuente, cuadrícula, leyenda, cuadro de resultados
//! y motor LaTeX.

use crate::i18n::{Tr, t};
use egui::Ui;

use crate::config::{AspectRatio, FontChoice, LegendPosition};
use crate::gui::FisGrafApp;
use crate::gui::names::ENGINES;
use crate::gui::widgets::{WARN_COLOR, accessible, combo, number, rgb_edit};

/// Lista desplegable por "tipo" para enumeraciones con datos; devuelve el
/// índice elegido si cambió.
fn kind_combo(ui: &mut Ui, id: &str, name: &str, current: usize, names: &[Tr]) -> Option<usize> {
    let mut k = current;
    let r = egui::ComboBox::from_id_salt(id).selected_text(names[current].get()).show_ui(ui, |ui| {
        for (i, n) in names.iter().enumerate() {
            ui.selectable_value(&mut k, i, n.get());
        }
    });
    accessible(&r.response, egui::Role::ComboBox, name);
    (k != current).then_some(k)
}

const ASPECTS: [Tr; 7] = [Tr("4:3", "4:3"), Tr("3:2", "3:2"), Tr("16:9", "16:9"), Tr("9:16 (vertical)", "9:16 (portrait)"), Tr("1:1", "1:1"), Tr("Áurea (1,618:1)", "Golden (1.618:1)"), Tr("Personalizada", "Custom")];

fn aspect_index(a: AspectRatio) -> usize {
    match a {
        AspectRatio::R4x3 => 0,
        AspectRatio::R3x2 => 1,
        AspectRatio::R16x9 => 2,
        AspectRatio::R9x16 => 3,
        AspectRatio::R1x1 => 4,
        AspectRatio::Golden => 5,
        AspectRatio::Custom { .. } => 6,
    }
}

const FONTS: [Tr; 7] = [
    Tr("Latin Modern (Computer Modern)", "Latin Modern (Computer Modern)"),
    Tr("Times", "Times"),
    Tr("Palatino", "Palatino"),
    Tr("Libertine", "Libertine"),
    Tr("Charter", "Charter"),
    Tr("Fira Sans", "Fira Sans"),
    Tr("Fuente del sistema…", "System font…"),
];

fn font_index(f: &FontChoice) -> usize {
    match f {
        FontChoice::LatinModern => 0,
        FontChoice::Times => 1,
        FontChoice::Palatino => 2,
        FontChoice::Libertine => 3,
        FontChoice::Charter => 4,
        FontChoice::FiraSans => 5,
        FontChoice::System(_) => 6,
    }
}

const POSITIONS: [Tr; 7] = [
    Tr("Arriba a la derecha", "Top right"),
    Tr("Arriba a la izquierda", "Top left"),
    Tr("Abajo a la derecha", "Bottom right"),
    Tr("Abajo a la izquierda", "Bottom left"),
    Tr("Fuera, a la derecha", "Outside, on the right"),
    Tr("Debajo del gráfico", "Below the plot"),
    Tr("Personalizada", "Custom"),
];

fn position_index(p: LegendPosition) -> usize {
    match p {
        LegendPosition::NorthEast => 0,
        LegendPosition::NorthWest => 1,
        LegendPosition::SouthEast => 2,
        LegendPosition::SouthWest => 3,
        LegendPosition::OuterEast => 4,
        LegendPosition::Below => 5,
        LegendPosition::Custom { .. } => 6,
    }
}

fn position_edit(ui: &mut Ui, id: &str, p: &mut LegendPosition) {
    if let Some(k) = kind_combo(ui, id, t("Posición", "Position"), position_index(*p), &POSITIONS) {
        *p = match k {
            0 => LegendPosition::NorthEast,
            1 => LegendPosition::NorthWest,
            2 => LegendPosition::SouthEast,
            3 => LegendPosition::SouthWest,
            4 => LegendPosition::OuterEast,
            5 => LegendPosition::Below,
            _ => LegendPosition::Custom { x: 0.5, y: 0.5 },
        };
    }
    if let LegendPosition::Custom { x, y } = p {
        ui.add(egui::Slider::new(x, 0.0..=1.0).text(t("x (0 = izquierda)", "x (0 = left)")));
        ui.add(egui::Slider::new(y, 0.0..=1.0).text(t("y (0 = abajo)", "y (0 = bottom)")));
    }
}

impl FisGrafApp {
    pub(crate) fn style_panel(&mut self, ui: &mut Ui) {
        let f = &mut self.project.figure;
        ui.heading(t("Estilo del gráfico", "Plot style"));
        egui::Grid::new("estilo").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
            ui.label(t("Título (LaTeX)", "Title (LaTeX)"));
            ui.add(egui::TextEdit::singleline(&mut f.title).hint_text(t("vacío = sin título", "empty = no title")).desired_width(250.0));
            ui.end_row();

            ui.label(t("Ancho", "Width"));
            ui.add(egui::DragValue::new(&mut f.width_cm).range(2.0..=40.0).speed(0.1).suffix(" cm"));
            ui.end_row();
            ui.label(t("Proporción", "Aspect ratio"));
            ui.vertical(|ui| {
                if let Some(k) = kind_combo(ui, "proporcion", t("Proporción", "Aspect ratio"), aspect_index(f.aspect), &ASPECTS) {
                    f.aspect = match k {
                        0 => AspectRatio::R4x3,
                        1 => AspectRatio::R3x2,
                        2 => AspectRatio::R16x9,
                        3 => AspectRatio::R9x16,
                        4 => AspectRatio::R1x1,
                        5 => AspectRatio::Golden,
                        _ => AspectRatio::Custom { width: 4.0, height: 3.0 },
                    };
                }
                if let AspectRatio::Custom { width, height } = &mut f.aspect {
                    ui.horizontal(|ui| {
                        number(ui, width);
                        ui.label(":");
                        number(ui, height);
                        *width = width.abs().max(1e-3);
                        *height = height.abs().max(1e-3);
                    });
                }
                let h = f.width_cm * f.aspect.height_over_width();
                ui.weak(tf!("Área del gráfico: {:.1} × {h:.1} cm" => "Plot area: {:.1} × {h:.1} cm", f.width_cm));
            });
            ui.end_row();

            ui.label(t("Fuente", "Font"));
            ui.vertical(|ui| {
                if let Some(k) = kind_combo(ui, "fuente", t("Fuente", "Font"), font_index(&f.font), &FONTS) {
                    f.font = match k {
                        0 => FontChoice::LatinModern,
                        1 => FontChoice::Times,
                        2 => FontChoice::Palatino,
                        3 => FontChoice::Libertine,
                        4 => FontChoice::Charter,
                        5 => FontChoice::FiraSans,
                        _ => FontChoice::System("Cambria".into()),
                    };
                }
                if let FontChoice::System(name) = &mut f.font {
                    ui.add(egui::TextEdit::singleline(name).hint_text(t("Nombre de la fuente instalada", "Name of the installed font")).desired_width(200.0));
                    if f.engine != crate::config::LatexEngine::LuaLatex {
                        ui.colored_label(WARN_COLOR, t("Las fuentes del sistema requieren LuaLaTeX.", "System fonts require LuaLaTeX."));
                    }
                }
                ui.horizontal(|ui| {
                    ui.label(t("Tamaño", "Size"));
                    ui.add(egui::DragValue::new(&mut f.font_size_pt).range(5.0..=24.0).speed(0.1).suffix(" pt"));
                });
            });
            ui.end_row();

            ui.label(t("Motor LaTeX", "LaTeX engine"));
            combo(ui, "motor", t("Motor LaTeX", "LaTeX engine"), &mut f.engine, &ENGINES);
            ui.end_row();

            ui.label(t("Cuadrícula", "Grid"));
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut f.grid.major, t("Principal", "Major"));
                    ui.checkbox(&mut f.grid.minor, t("Secundaria", "Minor"));
                });
                ui.horizontal(|ui| {
                    rgb_edit(ui, &mut f.grid.color);
                    ui.add(egui::Slider::new(&mut f.grid.opacity, 0.05..=1.0).text(t("opacidad", "opacity")));
                });
            });
            ui.end_row();

            ui.label(t("Leyenda", "Legend"));
            ui.vertical(|ui| {
                ui.checkbox(&mut f.legend.show, t("Mostrar leyenda", "Show legend"));
                if f.legend.show {
                    position_edit(ui, "leyenda", &mut f.legend.position);
                    ui.horizontal(|ui| {
                        ui.label(t("Columnas", "Columns"));
                        ui.add(egui::DragValue::new(&mut f.legend.columns).range(1..=6));
                        ui.checkbox(&mut f.legend.frame, t("Marco", "Frame"));
                    });
                    ui.add(egui::Slider::new(&mut f.legend.fill_opacity, 0.0..=1.0).text(t("opacidad del fondo", "background opacity")));
                }
            });
            ui.end_row();

            ui.label(t("Cuadro de resultados", "Results box"));
            ui.vertical(|ui| {
                ui.checkbox(&mut f.results_box.show, t("Mostrar", "Show"))
                    .on_hover_text(t("Parámetros ajustados con su error; se eligen en cada ajuste", "Fitted parameters with their error; chosen in each fit"));
                if f.results_box.show {
                    position_edit(ui, "resultados", &mut f.results_box.position);
                }
            });
            ui.end_row();

            ui.label(t("Residuos", "Residuals"));
            ui.checkbox(&mut f.residuals_panel, t("Panel de residuos debajo del gráfico", "Residuals panel below the plot"));
            ui.end_row();
        });

        ui.add_space(6.0);
        egui::CollapsingHeader::new(t("Preámbulo LaTeX adicional", "Additional LaTeX preamble")).show(ui, |ui| {
            ui.weak(t("Paquetes o macros extra, p. ej. \\usepackage{physics}", "Extra packages or macros, e.g. \\usepackage{physics}"));
            ui.add(egui::TextEdit::multiline(&mut f.extra_preamble).code_editor().desired_rows(4).desired_width(f32::INFINITY));
        });
    }
}
