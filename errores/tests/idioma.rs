//! FisErr en inglés (archivo propio porque el idioma es global).

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fiserr::FisErrApp;
use fisgraf::i18n::{Lang, lang};

#[test]
fn menu_switches_to_english() {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1300.0, 900.0))
        .build_ui_state(|ui, app: &mut FisErrApp| app.draw(ui), FisErrApp::default());
    h.run_steps(4);
    h.get_by_label("Función final con su error");
    h.get_by_label("Idioma / Language").click();
    h.run_steps(3);
    h.get_by_label("English").click();
    h.run_steps(3);
    assert_eq!(lang(), Lang::En);
    h.get_by_label("Final function with its error");
    h.get_by_label("Uncertainty budget");
    h.get_by_label_contains("g = 9.80 ± 0.05 m/s");
    assert!(h.query_by_label("Ver").is_none());
    // El archivo no cambia: al volver al español reaparece la coma.
    assert!(h.state().file.decimal_comma && !h.state().is_dirty());
    h.get_by_label("Help").click();
    h.run_steps(3);
    h.get_by_label("About FisErr…").click();
    h.run_steps(3);
    h.get_by_label_contains("always citing the author");
}
