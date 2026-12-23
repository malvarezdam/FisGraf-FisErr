//! Interfaz gráfica (egui).
//!
//! Distribución: menú arriba, pestañas de configuración a la izquierda, vista
//! previa en el centro y mensajes abajo. Los cálculos corren en segundo plano
//! ([`worker`]) y cada cambio queda en el historial para deshacer ([`history`]).

pub mod about;
pub mod fonts;
pub mod calculator;
pub mod history;
pub mod names;
mod panels;
mod latex_preview;
mod preview;
pub mod results;
pub mod text;
pub mod widgets;
pub mod worker;

use crate::i18n::{Lang, Tr, lang, t};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::{Key, KeyboardShortcut, Modifiers, RichText, Ui};

use crate::config::{PROJECT_EXTENSION, ProjectConfig};
use crate::data::{CellRef, Workbook};
use history::History;
pub use calculator::{result_latex, result_text, sync_variables};
pub use panels::{Target, export_project, parse_tick_list, sync_parameters};
use worker::Worker;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Data,
    Series,
    Fits,
    References,
    Axes,
    Style,
    Export,
    Propagation,
}

const TABS: [(Tab, Tr); 8] = [
    (Tab::Data, Tr("Datos", "Data")),
    (Tab::Series, Tr("Series", "Series")),
    (Tab::Fits, Tr("Ajustes", "Fits")),
    (Tab::References, Tr("Referencias", "References")),
    (Tab::Axes, Tr("Ejes", "Axes")),
    (Tab::Style, Tr("Estilo", "Style")),
    (Tab::Export, Tr("Exportar", "Export")),
    (Tab::Propagation, Tr("Propagación", "Propagation")),
];

/// Acción que espera confirmación porque hay cambios sin guardar.
#[derive(Debug, Clone, PartialEq)]
enum Pending {
    New,
    Open(Option<PathBuf>),
    Close,
}

pub struct Message {
    pub error: bool,
    pub text: String,
}

/// Selección de celdas en la tabla del Excel: (ancla, cursor).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CellSelection {
    pub anchor: Option<CellRef>,
    pub cursor: Option<CellRef>,
}

pub struct FisGrafApp {
    pub project: ProjectConfig,
    pub path: Option<PathBuf>,
    /// Estado guardado en disco, para saber si hay cambios.
    saved: ProjectConfig,
    history: History,
    pub workbook: Option<Arc<Workbook>>,
    workbook_error: Option<String>,
    loaded_excel: Option<PathBuf>,
    pub worker: Worker,
    pub tab: Tab,
    pub selected_series: Option<u32>,
    /// Hoja mostrada en la pestaña Datos.
    pub sheet: Option<String>,
    pub selection: CellSelection,
    /// Al asignar una columna, usar un rango abierto (`B2:B`).
    pub open_ended: bool,
    preview_cache: Option<(String, Vec<Vec<String>>)>,
    pub messages: Vec<Message>,
    pending: Option<Pending>,
    close_confirmed: bool,
    title: String,
    fonts_installed: bool,
    pub selected_fit: Option<u32>,
    pub selected_reference: Option<u32>,
    /// Exportación en curso.
    export_job: Option<std::sync::mpsc::Receiver<Result<crate::render::ExportReport, String>>>,
    pub last_export: Option<Result<crate::render::ExportReport, String>>,
    /// Panel inferior: `true` = resultados, `false` = mensajes.
    pub show_results: bool,
    /// Vista central: `true` = LaTeX real, `false` = vista rápida.
    pub latex_view: bool,
    pub selected_propagation: Option<u32>,
    /// Calculadora de la pestaña Propagación (guarda el último cálculo).
    calculator: calculator::Calculator,
    latex_preview: latex_preview::LatexPreview,
    /// Ventana «Acerca de» abierta.
    pub show_about: bool,
    /// Idioma con que se hicieron los últimos cálculos.
    lang: Lang,
}

impl Default for FisGrafApp {
    fn default() -> Self {
        let project = ProjectConfig::default();
        Self {
            history: History::new(&project),
            saved: project.clone(),
            project,
            path: None,
            workbook: None,
            workbook_error: None,
            loaded_excel: None,
            worker: Worker::default(),
            tab: Tab::Data,
            selected_series: None,
            sheet: None,
            selection: CellSelection::default(),
            open_ended: false,
            preview_cache: None,
            messages: Vec::new(),
            pending: None,
            close_confirmed: false,
            title: String::new(),
            fonts_installed: false,
            selected_fit: None,
            selected_reference: None,
            export_job: None,
            last_export: None,
            show_results: true,
            latex_view: false,
            selected_propagation: None,
            calculator: Default::default(),
            latex_preview: Default::default(),
            show_about: false,
            lang: lang(),
        }
    }
}

impl FisGrafApp {
    /// `true` cuando la vista LaTeX tiene una imagen y no está compilando.
    pub fn latex_preview_ready(&self) -> bool {
        self.latex_preview.has_image() && !self.latex_preview.is_busy()
    }

    /// Error de la última compilación de la vista LaTeX.
    pub fn latex_preview_error(&self) -> Option<&str> {
        self.latex_preview.error()
    }

    pub fn is_dirty(&self) -> bool {
        self.project != self.saved
    }

    pub fn info(&mut self, text: impl Into<String>) {
        self.messages.push(Message { error: false, text: text.into() });
    }

    pub fn error(&mut self, text: impl Into<String>) {
        self.messages.push(Message { error: true, text: text.into() });
    }

    /// Reemplaza el proyecto actual (nuevo o abierto).
    fn replace_project(&mut self, project: ProjectConfig, path: Option<PathBuf>) {
        self.history = History::new(&project);
        self.saved = project.clone();
        self.selected_series = project.series.first().map(|s| s.id);
        self.project = project;
        self.path = path;
        self.selection = CellSelection::default();
        // La pestaña Datos muestra la hoja de la primera serie.
        self.sheet = self
            .project
            .series
            .first()
            .and_then(|s| s.x_range.parse::<crate::data::CellRange>().ok())
            .and_then(|r| r.sheet);
        self.loaded_excel = None;
        self.sync_workbook();
        self.worker.invalidate(&self.project);
    }

    pub fn new_project(&mut self) {
        self.replace_project(ProjectConfig::default(), None);
        self.info(t("Proyecto nuevo", "New project"));
    }

    pub fn open_path(&mut self, path: &Path) {
        match ProjectConfig::load(path) {
            Ok(p) => {
                self.replace_project(p, Some(path.to_owned()));
                self.info(tf!("Abierto {}" => "Opened {}", path.display()));
            }
            Err(e) => self.error(format!("{e:#}")),
        }
    }

    /// Guarda en la ruta actual o pregunta dónde. Devuelve si se guardó.
    pub fn save(&mut self) -> bool {
        match self.path.clone() {
            Some(p) => self.save_to(&p),
            None => self.save_as(),
        }
    }

    pub fn save_as(&mut self) -> bool {
        let mut dialog = rfd::FileDialog::new().add_filter(t("Proyecto FisGraf", "FisGraf project"), &["json"]).set_file_name(format!("grafico.{PROJECT_EXTENSION}"));
        if let Some(dir) = self.path.as_ref().and_then(|p| p.parent()) {
            dialog = dialog.set_directory(dir);
        }
        match dialog.save_file() {
            Some(mut p) => {
                if !p.to_string_lossy().ends_with(PROJECT_EXTENSION) {
                    p = PathBuf::from(format!("{}.{PROJECT_EXTENSION}", p.with_extension("").display()));
                }
                self.save_to(&p)
            }
            None => false,
        }
    }

    pub fn save_to(&mut self, path: &Path) -> bool {
        match self.project.save(path) {
            Ok(()) => {
                self.saved = self.project.clone();
                self.path = Some(path.to_owned());
                self.info(tf!("Guardado {}" => "Saved {}", path.display()));
                true
            }
            Err(e) => {
                self.error(format!("{e:#}"));
                false
            }
        }
    }

    pub fn undo(&mut self) {
        if let Some(p) = self.history.undo() {
            self.project = p;
        }
    }

    pub fn redo(&mut self) {
        if let Some(p) = self.history.redo() {
            self.project = p;
        }
    }

    /// Carga el Excel del proyecto si cambió la ruta.
    pub fn sync_workbook(&mut self) {
        if self.project.excel_path == self.loaded_excel {
            return;
        }
        self.loaded_excel = self.project.excel_path.clone();
        self.preview_cache = None;
        self.workbook = None;
        self.workbook_error = None;
        if let Some(path) = &self.loaded_excel {
            match Workbook::open(path) {
                Ok(b) => {
                    if self.sheet.as_ref().is_none_or(|s| !b.sheet_names().any(|n| n == s)) {
                        self.sheet = b.sheet_names().next().map(str::to_owned);
                    }
                    self.workbook = Some(Arc::new(b));
                }
                Err(e) => self.workbook_error = Some(e.to_string()),
            }
        }
        self.worker.invalidate(&self.project);
    }

    /// Vuelve a leer el Excel desde el disco (si se editó por fuera).
    pub fn reload_workbook(&mut self) {
        self.loaded_excel = None;
        self.sync_workbook();
        if self.workbook.is_some() {
            self.info(t("Excel recargado", "Excel reloaded"));
        }
    }

    /// Si cambió el idioma, rehace los cálculos: sus avisos y los textos del
    /// gráfico («Ajuste», «Residuos»…) dependen de él.
    fn sync_language(&mut self) {
        if self.lang != lang() {
            self.lang = lang();
            self.loaded_excel = None;
            self.sync_workbook();
            self.worker.invalidate(&self.project);
        }
    }

    /// Ejecuta una acción, o pide confirmación si hay cambios sin guardar.
    fn request(&mut self, action: Pending) {
        if self.is_dirty() {
            self.pending = Some(action);
        } else {
            self.perform(action);
        }
    }

    fn perform(&mut self, action: Pending) {
        match action {
            Pending::New => self.new_project(),
            Pending::Open(Some(p)) => self.open_path(&p),
            Pending::Open(None) => {
                if let Some(p) = rfd::FileDialog::new().add_filter(t("Proyecto FisGraf", "FisGraf project"), &["json"]).pick_file() {
                    self.open_path(&p);
                }
            }
            Pending::Close => self.close_confirmed = true,
        }
    }

    fn shortcuts(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let typing = ctx.memory(|m| m.focused().is_some());
        let sc = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, k)));
        if sc(Modifiers::COMMAND | Modifiers::SHIFT, Key::S) {
            self.save_as();
        } else if sc(Modifiers::COMMAND, Key::S) {
            self.save();
        }
        if sc(Modifiers::COMMAND, Key::O) {
            self.request(Pending::Open(None));
        }
        if sc(Modifiers::COMMAND, Key::N) {
            self.request(Pending::New);
        }
        // Mientras se escribe, Ctrl+Z pertenece al campo de texto.
        if !typing {
            if sc(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) || sc(Modifiers::COMMAND, Key::Y) {
                self.redo();
            } else if sc(Modifiers::COMMAND, Key::Z) {
                self.undo();
            }
        }
    }

    fn menu(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(t("Archivo", "File"), |ui| {
                if ui.button(t("Nuevo                Ctrl+N", "New                   Ctrl+N")).clicked() {
                    self.request(Pending::New);
                    ui.close();
                }
                if ui.button(t("Abrir…               Ctrl+O", "Open…                Ctrl+O")).clicked() {
                    self.request(Pending::Open(None));
                    ui.close();
                }
                for (title, folder) in [(t("Abrir ejemplo", "Open example"), ["examples", "proyectos"]), (t("Abrir datos de prueba", "Open test data"), ["datos_de_prueba", "proyectos"])] {
                    let found = bundled_projects(&folder);
                    if found.is_empty() {
                        continue;
                    }
                    ui.menu_button(title, |ui| {
                        for (name, p) in found {
                            if ui.button(name).clicked() {
                                self.request(Pending::Open(Some(p)));
                                ui.close();
                            }
                        }
                    });
                }
                ui.separator();
                if ui.button(t("Guardar              Ctrl+S", "Save                   Ctrl+S")).clicked() {
                    self.save();
                    ui.close();
                }
                if ui.button(t("Guardar como…  Ctrl+Mayús+S", "Save as…       Ctrl+Shift+S")).clicked() {
                    self.save_as();
                    ui.close();
                }
                ui.separator();
                if ui.button(t("Salir", "Exit")).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    ui.close();
                }
            });
            ui.menu_button(t("Editar", "Edit"), |ui| {
                if ui.add_enabled(self.history.can_undo(), egui::Button::new(t("Deshacer   Ctrl+Z", "Undo   Ctrl+Z"))).clicked() {
                    self.undo();
                    ui.close();
                }
                if ui.add_enabled(self.history.can_redo(), egui::Button::new(t("Rehacer     Ctrl+Y", "Redo    Ctrl+Y"))).clicked() {
                    self.redo();
                    ui.close();
                }
            });
            crate::i18n::menu(ui);
            ui.menu_button(t("Ayuda", "Help"), |ui| {
                if ui.button(t("Acerca de FisGraf…", "About FisGraf…")).clicked() {
                    self.show_about = true;
                    ui.close();
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.worker.is_busy() {
                    ui.spinner();
                    ui.label(t("Calculando…", "Calculating…"));
                } else if self.latex_preview.is_busy() {
                    ui.spinner();
                    ui.label(t("Compilando LaTeX…", "Compiling LaTeX…"));
                } else if let Some(o) = &self.worker.latest {
                    ui.weak(tf!("Calculado en {} ms" => "Calculated in {} ms", o.elapsed.as_millis()));
                }
            });
        });
    }

    fn tabs(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for (tab, name) in TABS {
                ui.selectable_value(&mut self.tab, tab, RichText::new(name.get()).strong());
            }
        });
        ui.separator();
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| match self.tab {
            Tab::Data => self.data_panel(ui),
            Tab::Series => self.series_panel(ui),
            Tab::Fits => self.fits_panel(ui),
            Tab::References => self.references_panel(ui),
            Tab::Axes => self.axes_panel(ui),
            Tab::Style => self.style_panel(ui),
            Tab::Export => self.export_panel(ui),
            Tab::Propagation => self.propagation_panel(ui),
        });
    }

    fn status_panel(&mut self, ui: &mut Ui) {
        let warnings = self.worker.latest.as_ref().map_or(0, |o| o.scene.warnings.len());
        let errors = self.messages.iter().filter(|m| m.error).count() + usize::from(self.workbook_error.is_some());
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.show_results, true, RichText::new(t("Resultados", "Results")).strong());
            let label = match (warnings, errors) {
                (0, 0) => t("Mensajes", "Messages").to_owned(),
                (w, 0) => tf!("Mensajes (⚠ {w})" => "Messages (⚠ {w})"),
                (w, e) => tf!("Mensajes (⚠ {w}, ✖ {e})" => "Messages (⚠ {w}, ✖ {e})"),
            };
            ui.selectable_value(&mut self.show_results, false, RichText::new(label).strong());
        });
        ui.separator();
        if self.show_results {
            self.results_panel(ui);
            return;
        }
        egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink(false).show(ui, |ui| {
            if let Some(e) = &self.workbook_error {
                ui.colored_label(widgets::ERROR_COLOR, format!("Excel: {e}"));
            }
            if let Some(o) = &self.worker.latest {
                for w in &o.scene.warnings {
                    ui.colored_label(egui::Color32::from_rgb(0xC0, 0x80, 0x00), format!("⚠ {w}"));
                }
            }
            let start = self.messages.len().saturating_sub(30);
            for m in &self.messages[start..] {
                if m.error {
                    ui.colored_label(widgets::ERROR_COLOR, &m.text);
                } else {
                    ui.weak(&m.text);
                }
            }
        });
    }

    fn confirm_modal(&mut self, ui: &mut Ui) {
        let Some(action) = self.pending.clone() else { return };
        let mut choice = None;
        egui::Modal::new(egui::Id::unique("confirmar_cambios")).show(ui.ctx(), |ui| {
            ui.heading(t("Hay cambios sin guardar", "There are unsaved changes"));
            ui.label(t("¿Quieres guardar el proyecto antes de continuar?", "Do you want to save the project before continuing?"));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(t("Guardar", "Save")).clicked() {
                    choice = Some(1);
                }
                if ui.button(t("No guardar", "Don't save")).clicked() {
                    choice = Some(2);
                }
                if ui.button(t("Cancelar", "Cancel")).clicked() {
                    choice = Some(3);
                }
            });
        });
        match choice {
            Some(1) => {
                self.pending = None;
                if self.save() {
                    self.perform(action);
                }
            }
            Some(2) => {
                self.pending = None;
                self.perform(action);
            }
            Some(3) => self.pending = None,
            _ => {}
        }
    }

    /// Dibuja toda la interfaz. Separado de `eframe::App` para poder probarlo.
    pub fn draw(&mut self, ui: &mut Ui) {
        if !self.fonts_installed {
            fonts::install(ui.ctx());
            // Interfaz oscura; los gráficos se muestran sobre fondo claro.
            ui.ctx().set_theme(egui::Theme::Dark);
            self.fonts_installed = true;
        }
        self.sync_language();
        self.sync_workbook();
        self.poll_export();
        self.shortcuts(ui);

        egui::Panel::top("menu").show(ui, |ui| self.menu(ui));
        egui::Panel::bottom("mensajes").resizable(true).default_size(220.0).min_size(60.0).show(ui, |ui| self.status_panel(ui));
        egui::Panel::left("controles").resizable(true).default_size(470.0).min_size(320.0).show(ui, |ui| self.tabs(ui));
        egui::CentralPanel::default_margins().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.latex_view, false, RichText::new(t("Vista rápida", "Quick view")).strong())
                    .on_hover_text(t("Instantánea y aproximada (egui)", "Instant and approximate (egui)"));
                ui.selectable_value(&mut self.latex_view, true, RichText::new(t("Vista LaTeX", "LaTeX view")).strong())
                    .on_hover_text(t("El gráfico final, compilado con LaTeX (tarda unos segundos)", "The final plot, compiled with LaTeX (takes a few seconds)"));
            });
            ui.separator();
            if self.latex_view {
                // Solo se compila mientras esta vista está visible.
                self.latex_preview.update(ui.ctx(), &self.project, self.worker.latest.as_ref());
                self.latex_preview.ui(ui);
            } else {
                let busy = self.worker.is_busy();
                preview::quick_preview(ui, &self.project, self.worker.latest.as_deref(), busy);
            }
        });
        self.confirm_modal(ui);
        about::show(ui, &mut self.show_about, "FisGraf", t("Gráficos de datos de física con ajustes, incertidumbres y LaTeX.", "Physics data plots with fits, uncertainties and LaTeX."));

        let ctx = ui.ctx().clone();
        // Cierre de la ventana con cambios sin guardar.
        if ctx.input(|i| i.viewport().close_requested()) && self.is_dirty() && !self.close_confirmed {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(Pending::Close);
        }
        if self.close_confirmed {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        // Historial: se confirma cuando no se está arrastrando ni escribiendo.
        let idle = !ctx.input(|i| i.pointer.any_down()) && ctx.memory(|m| m.focused().is_none());
        if idle {
            self.history.commit(&self.project);
        }

        self.worker.request(&self.project);
        let wake_ctx = ctx.clone();
        if let Some(wait) = self.worker.poll(self.workbook.clone(), move || wake_ctx.request_repaint()) {
            ctx.request_repaint_after(wait);
        }

        let name = self.path.as_ref().and_then(|p| p.file_name()).map_or(t("Sin título", "Untitled").into(), |n| n.to_string_lossy().into_owned());
        let title = format!("{}{name} — FisGraf", if self.is_dirty() { "● " } else { "" });
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }
}

/// Proyectos incluidos con FisGraf en `folder` (p. ej. `datos_de_prueba/proyectos`).
/// Se buscan junto al ejecutable y en la carpeta del código fuente.
pub fn bundled_projects(folder: &[&str]) -> Vec<(String, PathBuf)> {
    let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    let roots = exe_dir.into_iter().chain(std::iter::once(PathBuf::from(env!("CARGO_MANIFEST_DIR"))));
    let suffix = format!(".{PROJECT_EXTENSION}");
    for root in roots {
        let dir = folder.iter().fold(root, |d, part| d.join(part));
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut found: Vec<(String, PathBuf)> = entries
            .flatten()
            .filter_map(|e| Some((e.file_name().to_string_lossy().strip_suffix(&suffix)?.replace('_', " "), e.path())))
            .collect();
        if !found.is_empty() {
            found.sort();
            return found;
        }
    }
    Vec::new()
}

impl eframe::App for FisGrafApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}
