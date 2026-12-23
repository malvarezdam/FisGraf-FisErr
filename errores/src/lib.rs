// FisGraf y FisErr © 2026 Martín Álvarez de Araya. Todos los derechos reservados (ver LICENSE).
//! FisErr: calculadora de propagación de errores.
//!
//! Usa la misma lógica que la pestaña Propagación de FisGraf
//! ([`fisgraf::propagation`] y [`fisgraf::gui::calculator`]): ecuación teórica,
//! variables medidas con su error, constantes, y el resultado con su error por
//! cinco métodos.

pub mod examples;

use fisgraf::i18n::{Lang, lang, t};
use fisgraf::tf;
use std::path::{Path, PathBuf};

use egui::{Key, KeyboardShortcut, Modifiers, RichText, Ui};
use fisgraf::config::PropagationConfig;
use fisgraf::gui::calculator::Calculator;
use fisgraf::gui::widgets::ERROR_COLOR;
use serde::{Deserialize, Serialize};

pub const FILE_EXTENSION: &str = "fiserr.json";

/// Archivo de FisErr: una lista de cálculos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ErrorFile {
    pub format_version: u32,
    pub decimal_comma: bool,
    pub calculations: Vec<PropagationConfig>,
}

impl Default for ErrorFile {
    fn default() -> Self {
        Self { format_version: 1, decimal_comma: true, calculations: Vec::new() }
    }
}

impl ErrorFile {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn next_id(&self) -> u32 {
        self.calculations.iter().map(|c| c.id).max().map_or(1, |m| m + 1)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Pending {
    New,
    Open,
    Close,
}

pub struct FisErrApp {
    pub file: ErrorFile,
    pub path: Option<PathBuf>,
    saved: ErrorFile,
    pub selected: Option<u32>,
    calculator: Calculator,
    pub message: Option<(bool, String)>,
    pending: Option<Pending>,
    close_confirmed: bool,
    title: String,
    started: bool,
    /// Ventana «Acerca de» abierta.
    pub show_about: bool,
}

impl Default for FisErrApp {
    fn default() -> Self {
        let file = ErrorFile::default();
        Self {
            saved: file.clone(),
            file,
            path: None,
            selected: None,
            calculator: Calculator::default(),
            message: None,
            pending: None,
            close_confirmed: false,
            title: String::new(),
            started: false,
            show_about: false,
        }
    }
}

impl FisErrApp {
    pub fn is_dirty(&self) -> bool {
        self.file != self.saved
    }

    /// Agrega un cálculo (vacío o un ejemplo) y lo selecciona.
    pub fn add(&mut self, mut calc: PropagationConfig) -> u32 {
        calc.id = self.file.next_id();
        let id = calc.id;
        self.file.calculations.push(calc);
        self.selected = Some(id);
        id
    }

    pub fn open_path(&mut self, path: &Path) {
        match ErrorFile::load(path) {
            Ok(f) => {
                self.saved = f.clone();
                self.selected = f.calculations.first().map(|c| c.id);
                self.file = f;
                self.path = Some(path.to_owned());
                self.message = Some((false, tf!("Abierto {}" => "Opened {}", path.display())));
            }
            Err(e) => self.message = Some((true, tf!("No se pudo abrir {}: {e:#}" => "Could not open {}: {e:#}", path.display()))),
        }
    }

    pub fn save_to(&mut self, path: &Path) -> bool {
        match self.file.save(path) {
            Ok(()) => {
                self.saved = self.file.clone();
                self.path = Some(path.to_owned());
                self.message = Some((false, tf!("Guardado {}" => "Saved {}", path.display())));
                true
            }
            Err(e) => {
                self.message = Some((true, tf!("No se pudo guardar: {e:#}" => "Could not save: {e:#}")));
                false
            }
        }
    }

    fn save(&mut self) -> bool {
        if let Some(p) = self.path.clone() {
            return self.save_to(&p);
        }
        let Some(mut p) = rfd::FileDialog::new().add_filter(t("Cálculos de FisErr", "FisErr calculations"), &["json"]).set_file_name(format!("errores.{FILE_EXTENSION}")).save_file()
        else {
            return false;
        };
        if !p.to_string_lossy().ends_with(FILE_EXTENSION) {
            p = PathBuf::from(format!("{}.{FILE_EXTENSION}", p.with_extension("").display()));
        }
        self.save_to(&p)
    }

    fn perform(&mut self, action: Pending) {
        match action {
            Pending::New => {
                *self = Self { started: true, ..Self::default() };
            }
            Pending::Open => {
                if let Some(p) = rfd::FileDialog::new().add_filter(t("Cálculos de FisErr", "FisErr calculations"), &["json"]).pick_file() {
                    self.open_path(&p);
                }
            }
            Pending::Close => self.close_confirmed = true,
        }
    }

    fn request(&mut self, action: Pending) {
        if self.is_dirty() { self.pending = Some(action) } else { self.perform(action) }
    }

    fn menu(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(t("Archivo", "File"), |ui| {
                if ui.button(t("Nuevo            Ctrl+N", "New               Ctrl+N")).clicked() {
                    self.request(Pending::New);
                    ui.close();
                }
                if ui.button(t("Abrir…           Ctrl+O", "Open…            Ctrl+O")).clicked() {
                    self.request(Pending::Open);
                    ui.close();
                }
                if ui.button(t("Guardar          Ctrl+S", "Save               Ctrl+S")).clicked() {
                    self.save();
                    ui.close();
                }
                ui.separator();
                if ui.button(t("Salir", "Exit")).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    ui.close();
                }
            });
            ui.menu_button(t("Ejemplos", "Examples"), |ui| {
                for (name, make) in examples::ALL {
                    if ui.button(name.get()).clicked() {
                        self.add(make());
                        ui.close();
                    }
                }
            });
            // En inglés los números llevan siempre punto.
            if lang() == Lang::Es {
                ui.menu_button("Ver", |ui| {
                    ui.checkbox(&mut self.file.decimal_comma, "Coma decimal (9,80)");
                });
            }
            fisgraf::i18n::menu(ui);
            ui.menu_button(t("Ayuda", "Help"), |ui| {
                if ui.button(t("Acerca de FisErr…", "About FisErr…")).clicked() {
                    self.show_about = true;
                    ui.close();
                }
            });
        });
    }

    fn list(&mut self, ui: &mut Ui) {
        ui.heading(t("Cálculos", "Calculations"));
        ui.horizontal(|ui| {
            if ui.button(t("+ Nuevo", "+ New")).clicked() {
                self.add(PropagationConfig { name: "f".into(), ..Default::default() });
            }
            if let Some(id) = self.selected {
                if ui.button(t("Duplicar", "Duplicate")).clicked()
                    && let Some(c) = self.file.calculations.iter().find(|c| c.id == id).cloned()
                {
                    self.add(c);
                }
                if ui.button(t("Eliminar", "Delete")).clicked() {
                    self.file.calculations.retain(|c| c.id != id);
                    self.selected = self.file.calculations.first().map(|c| c.id);
                }
            }
        });
        ui.separator();
        if self.file.calculations.is_empty() {
            ui.label(t("Crea un cálculo con «+ Nuevo» o abre uno en el menú Ejemplos.", "Create a calculation with “+ New” or open one from the Examples menu."));
        }
        for c in &self.file.calculations {
            let text = format!("{} = {}", c.name, if c.expression.is_empty() { "…" } else { &c.expression });
            if ui.selectable_label(self.selected == Some(c.id), text).clicked() {
                self.selected = Some(c.id);
            }
        }
    }

    fn confirm_modal(&mut self, ui: &mut Ui) {
        let Some(action) = self.pending else { return };
        let mut choice = 0;
        egui::Modal::new(egui::Id::unique("fiserr_confirmar")).show(ui.ctx(), |ui| {
            ui.heading(t("Hay cambios sin guardar", "There are unsaved changes"));
            ui.horizontal(|ui| {
                if ui.button(t("Guardar", "Save")).clicked() {
                    choice = 1;
                }
                if ui.button(t("No guardar", "Don't save")).clicked() {
                    choice = 2;
                }
                if ui.button(t("Cancelar", "Cancel")).clicked() {
                    choice = 3;
                }
            });
        });
        match choice {
            1 => {
                self.pending = None;
                if self.save() {
                    self.perform(action);
                }
            }
            2 => {
                self.pending = None;
                self.perform(action);
            }
            3 => self.pending = None,
            _ => {}
        }
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !self.started {
            fisgraf::gui::fonts::install(&ctx);
            ctx.set_theme(egui::Theme::Dark);
            self.started = true;
            if self.file.calculations.is_empty() {
                self.add(examples::pendulo());
                self.saved = self.file.clone();
            }
        }
        let sc = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, k)));
        if sc(Modifiers::COMMAND, Key::S) {
            self.save();
        }
        if sc(Modifiers::COMMAND, Key::O) {
            self.request(Pending::Open);
        }
        if sc(Modifiers::COMMAND, Key::N) {
            self.request(Pending::New);
        }

        egui::Panel::top("menu").show(ui, |ui| self.menu(ui));
        egui::Panel::bottom("estado").show(ui, |ui| match &self.message {
            Some((true, m)) => {
                ui.colored_label(ERROR_COLOR, m);
            }
            Some((false, m)) => {
                ui.weak(m);
            }
            None => {
                ui.weak(t("Ecuación con variables medidas (con su σ) y constantes → valor final con su error.", "Equation with measured variables (with their σ) and constants → final value with its error."));
            }
        });
        egui::Panel::left("lista").resizable(true).default_size(260.0).show(ui, |ui| self.list(ui));
        egui::CentralPanel::default_margins().show(ui, |ui| {
            egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
                ui.label(RichText::new(t("Propagación de errores", "Error propagation")).heading());
                let comma = fisgraf::i18n::decimal_comma(self.file.decimal_comma);
                let Some(id) = self.selected else { return };
                let Some(cfg) = self.file.calculations.iter_mut().find(|c| c.id == id) else { return };
                self.calculator.ui(ui, cfg, comma);
            });
        });
        self.confirm_modal(ui);
        fisgraf::gui::about::show(ui, &mut self.show_about, "FisErr", t("Calculadora de propagación de errores.", "Error propagation calculator."));

        if ctx.input(|i| i.viewport().close_requested()) && self.is_dirty() && !self.close_confirmed {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(Pending::Close);
        }
        if self.close_confirmed {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let name = self.path.as_ref().and_then(|p| p.file_name()).map_or(t("Sin título", "Untitled").into(), |n| n.to_string_lossy().into_owned());
        let title = format!("{}{name} — FisErr", if self.is_dirty() { "● " } else { "" });
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }
}

impl eframe::App for FisErrApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}
