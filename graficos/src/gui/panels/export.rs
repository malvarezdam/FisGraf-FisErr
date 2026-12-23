//! Pestaña Exportar: formatos, carpeta y exportación en segundo plano.

use crate::i18n::t;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;

use egui::Ui;

use crate::config::ProjectConfig;
use crate::data::Workbook;
use crate::gui::FisGrafApp;
use crate::gui::widgets::{ERROR_COLOR, OK_COLOR};
use crate::pipeline::{build_scene, compute};
use crate::render::{ExportReport, export, generate};

/// Calcula y exporta el proyecto completo (se usa desde otro hilo).
pub fn export_project(project: &ProjectConfig, book: Option<&Workbook>, dir: &Path) -> Result<ExportReport, String> {
    let computed = compute(project, book);
    let scene = build_scene(project, &computed);
    let mut report = export(project, &scene, dir).map_err(|e| e.to_string())?;
    report.warnings.extend(scene.warnings);
    Ok(report)
}

/// Abre un archivo o carpeta con el programa predeterminado del sistema.
pub fn open_in_system(path: &Path) {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(program).arg(path).spawn();
}

impl FisGrafApp {
    /// Carpeta de salida: la elegida, o la del proyecto guardado.
    pub fn export_dir(&self) -> Option<PathBuf> {
        self.project
            .export
            .output_dir
            .clone()
            .or_else(|| self.path.as_ref().and_then(|p| p.parent()).map(Path::to_path_buf))
    }

    pub fn start_export(&mut self, ctx: &egui::Context) {
        let Some(dir) = self.export_dir() else {
            self.error(t("Guarda el proyecto o elige una carpeta de salida antes de exportar.", "Save the project or choose an output folder before exporting."));
            return;
        };
        let (tx, rx) = channel();
        let project = self.project.clone();
        let book: Option<Arc<Workbook>> = self.workbook.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(export_project(&project, book.as_deref(), &dir));
            ctx.request_repaint();
        });
        self.export_job = Some(rx);
        self.info(t("Exportando…", "Exporting…"));
    }

    /// Recoge el resultado de la exportación en curso.
    pub(crate) fn poll_export(&mut self) {
        let Some(rx) = &self.export_job else { return };
        let Ok(result) = rx.try_recv() else { return };
        self.export_job = None;
        match result {
            Ok(report) => {
                let names: Vec<String> =
                    report.files.iter().filter_map(|f| f.file_name()).map(|n| n.to_string_lossy().into_owned()).collect();
                self.info(tf!("Exportado: {}" => "Exported: {}", names.join(", ")));
                for w in &report.warnings {
                    self.messages.push(crate::gui::Message { error: false, text: format!("⚠ {w}") });
                }
                self.last_export = Some(Ok(report));
            }
            Err(e) => {
                self.error(tf!("Error al exportar: {e}" => "Export error: {e}"));
                self.last_export = Some(Err(e));
            }
        }
    }

    pub(crate) fn export_panel(&mut self, ui: &mut Ui) {
        ui.heading(t("Exportar", "Export"));
        ui.strong(t("Carpeta de salida", "Output folder"));
        ui.horizontal_wrapped(|ui| {
            match self.export_dir() {
                Some(d) => ui.monospace(d.display().to_string()),
                None => ui.colored_label(ERROR_COLOR, t("Sin carpeta: guarda el proyecto o elige una", "No folder: save the project or choose one")),
            };
        });
        ui.horizontal(|ui| {
            if ui.button(t("Elegir carpeta…", "Choose folder…")).clicked()
                && let Some(d) = rfd::FileDialog::new().pick_folder()
            {
                self.project.export.output_dir = Some(d);
            }
            if self.project.export.output_dir.is_some() && ui.button(t("Junto al proyecto", "Next to the project")).clicked() {
                self.project.export.output_dir = None;
            }
            if let Some(d) = self.export_dir()
                && ui.button(t("Abrir carpeta", "Open folder")).clicked()
            {
                open_in_system(&d);
            }
        });

        let e = &mut self.project.export;
        egui::Grid::new("exportar").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(t("Nombre del archivo", "File name"));
            ui.add(egui::TextEdit::singleline(&mut e.file_stem).desired_width(180.0));
            ui.end_row();
            ui.label(t("Formatos", "Formats"));
            ui.vertical(|ui| {
                ui.checkbox(&mut e.pdf, t("PDF (vectorial, para LaTeX o imprimir)", "PDF (vector, for LaTeX or printing)"));
                ui.horizontal(|ui| {
                    ui.checkbox(&mut e.png, "PNG");
                    if e.png {
                        ui.add(egui::DragValue::new(&mut e.png_dpi).range(72..=1200).suffix(t(" ppp", " dpi")));
                    }
                });
                ui.checkbox(&mut e.svg, t("SVG (vectorial, para web o Word)", "SVG (vector, for the web or Word)"));
                ui.checkbox(&mut e.tex_standalone, t(".tex completo (compilable)", "Full .tex (compilable)"));
                ui.checkbox(&mut e.tex_snippet, t("Fragmento tikzpicture (para \\input en tu informe)", "tikzpicture snippet (for \\input in your report)"));
            });
            ui.end_row();
        });
        let nothing = !(e.pdf || e.png || e.svg || e.tex_standalone || e.tex_snippet);

        ui.add_space(6.0);
        let busy = self.export_job.is_some();
        ui.horizontal(|ui| {
            let button = egui::Button::new(egui::RichText::new(t("Exportar", "Export")).strong()).min_size(egui::vec2(110.0, 28.0));
            if ui.add_enabled(!busy && !nothing, button).clicked() {
                self.start_export(ui.ctx());
            }
            if busy {
                ui.spinner();
                ui.label(t("Compilando con LaTeX…", "Compiling with LaTeX…"));
            }
        });

        // Copiar el código sin escribir archivos.
        ui.horizontal(|ui| {
            let latest = self.worker.latest.as_ref().filter(|o| o.project == self.project);
            if ui
                .add_enabled(latest.is_some(), egui::Button::new(t("Copiar código tikzpicture", "Copy tikzpicture code")))
                .on_hover_text(t("Para pegarlo directamente en tu documento LaTeX", "To paste it directly into your LaTeX document"))
                .clicked()
                && let Some(o) = latest
            {
                let doc = generate(&self.project, &o.scene);
                ui.ctx().copy_text(doc.picture);
                self.info(t("Código tikzpicture copiado al portapapeles", "tikzpicture code copied to the clipboard"));
            }
        });

        match &self.last_export {
            Some(Ok(report)) => {
                ui.add_space(6.0);
                ui.colored_label(OK_COLOR, t("✔ Archivos generados:", "✔ Generated files:"));
                for f in &report.files {
                    ui.horizontal(|ui| {
                        ui.monospace(f.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned()));
                        if ui.small_button(t("Abrir", "Open")).clicked() {
                            open_in_system(f);
                        }
                    });
                }
            }
            Some(Err(e)) => {
                ui.add_space(6.0);
                ui.colored_label(ERROR_COLOR, e);
            }
            None => {}
        }
    }
}
