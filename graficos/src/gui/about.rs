//! Ventana «Acerca de», común a FisGraf y FisErr: autoría, licencia y cómo citar.

use crate::i18n::t;
use egui::{RichText, Ui};

pub const AUTHOR: &str = "Martín Álvarez de Araya";
pub const REPOSITORY: &str = "https://github.com/malvarezdam/FisGraf-FisErr";

/// Referencia lista para copiar en un informe.
pub fn citation() -> String {
    tf!("Álvarez de Araya, M. (2026). FisGraf y FisErr (v{}) [Software]. {REPOSITORY}" => "Álvarez de Araya, M. (2026). FisGraf and FisErr (v{}) [Software]. {REPOSITORY}", env!("CARGO_PKG_VERSION"))
}

/// Muestra la ventana mientras `open` sea verdadero.
pub fn show(ui: &mut Ui, open: &mut bool, app_name: &str, summary: &str) {
    if !*open {
        return;
    }
    let modal = egui::Modal::new(egui::Id::unique("acerca_de")).show(ui.ctx(), |ui| {
        ui.set_max_width(460.0);
        ui.heading(format!("{app_name} {}", env!("CARGO_PKG_VERSION")));
        ui.label(summary);
        ui.add_space(6.0);
        ui.label(RichText::new(tf!("© 2026 {AUTHOR}. Todos los derechos reservados." => "© 2026 {AUTHOR}. All rights reserved.")).strong());
        ui.label(t("Uso gratuito para cualquier fin, citando siempre al autor. Está prohibido venderlo, cobrar por él, presentarlo como propio o usarlo para entrenar inteligencia artificial.", "Free to use for any purpose, always citing the author. It is forbidden to sell it, charge for it, present it as your own or use it to train artificial intelligence."));
        ui.add_space(6.0);
        ui.label(RichText::new(t("Cómo citarlo", "How to cite it")).strong());
        let cite = citation();
        ui.label(RichText::new(&cite).monospace());
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button(t("Copiar cita", "Copy citation")).clicked() {
                ui.ctx().copy_text(cite.clone());
            }
            ui.hyperlink_to(t("Repositorio y licencia", "Repository and license"), REPOSITORY);
        });
        ui.add_space(6.0);
        if ui.button(t("Cerrar", "Close")).clicked() {
            *open = false;
        }
    });
    if modal.should_close() {
        *open = false;
    }
}
