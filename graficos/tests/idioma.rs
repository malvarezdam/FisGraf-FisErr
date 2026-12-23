//! La interfaz en inglés. Va en un archivo propio (otro proceso) porque el
//! idioma es global y las demás pruebas usan el español.

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fisgraf::gui::{FisGrafApp, Tab};
use fisgraf::i18n::{Lang, lang, set_lang};

fn harness(app: FisGrafApp) -> Harness<'static, FisGrafApp> {
    Harness::builder().with_size(egui::vec2(1400.0, 2400.0)).build_ui_state(|ui, app: &mut FisGrafApp| app.draw(ui), app)
}

/// Contiene un número con coma decimal, como `0,95`.
fn has_comma_number(s: &str) -> bool {
    s.as_bytes().windows(3).any(|w| w[0].is_ascii_digit() && w[1] == b',' && w[2].is_ascii_digit())
}

/// Textos visibles que parecen españoles.
fn spanish_texts(h: &Harness<'static, FisGrafApp>) -> Vec<String> {
    let words = [" de ", " la ", " el ", " los ", " con ", " para ", " una "];
    h.query_all_by(|_| true)
        .filter_map(|n| n.accesskit_node().label().or_else(|| n.accesskit_node().value()))
        .filter(|l| *l != "Idioma / Language")
        .filter(|l| has_comma_number(l) || l.contains(['á', 'é', 'í', 'ó', 'ú', 'ñ', '¿', '«']) || words.iter().any(|w| l.contains(w)))
        .collect()
}

#[test]
fn whole_interface_switches_to_english_and_back() {
    let mut app = FisGrafApp::default();
    app.open_path(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/proyectos/pendulo.fisgraf.json"));
    app.project.figure.residuals_panel = true;
    app.messages.clear();
    // Etiquetas del proyecto (datos del usuario) sin texto en español.
    for s in &mut app.project.series {
        s.label = "S".into();
    }
    for f in &mut app.project.fits {
        f.label = String::new();
    }
    app.add_reference();
    app.add_propagation();
    let mut h = harness(app);
    h.run_steps(3);
    h.get_by_label("Datos");

    // Cambio desde el menú.
    h.get_by_label("Idioma / Language").click();
    h.run_steps(3);
    h.get_by_label("English").click();
    h.run_steps(3);
    assert_eq!(lang(), Lang::En);
    h.get_by_label("File");

    let app = h.state_mut();
    let book = app.workbook.clone();
    app.worker.request(&app.project);
    app.worker.wait(book);
    let scene = &app.worker.latest.as_ref().expect("calculado").scene;
    assert!(scene.curves.iter().any(|c| c.legend.as_deref().is_some_and(|l| l.starts_with("Fit"))), "{:?}", scene.curves[0].legend);
    let doc = fisgraf::render::generate(&app.project, scene);
    assert!(doc.full.contains("ylabel={Residuals}"));
    // Números con punto en todo el gráfico, sin tocar el proyecto.
    assert!(!doc.full.contains("use comma") && !doc.full.contains("{,}"), "{}", doc.full);
    assert!(app.project.y_axis.number_format.decimal_comma);

    for tab in [Tab::Series, Tab::Fits, Tab::References, Tab::Axes, Tab::Style, Tab::Export, Tab::Propagation] {
        h.state_mut().tab = tab;
        h.run_steps(3);
        let found = spanish_texts(&h);
        assert!(found.is_empty(), "{tab:?}: {found:?}");
    }
    // Mensajes de la lógica numérica.
    assert_eq!(fisgraf::model::parse("(2").unwrap_err().to_string(), "missing closing parenthesis “)” (position 3)");
    let e = "B2:C9".parse::<fisgraf::data::CellRange>().unwrap().orientation().unwrap_err();
    assert_eq!(e.to_string(), "the range `B2:C9` must be a single column or a single row");

    set_lang(Lang::Es);
    h.run_steps(3);
    h.get_by_label("Archivo");
}
