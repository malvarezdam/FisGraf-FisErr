//! Figura de ejemplo del manual en inglés: el experimento 01 (caída libre) con
//! etiquetas en inglés y punto decimal, en `manual/figuras/free_fall.png`.
//!
//! Uso: `cargo run -p fisgraf --example generar_figura_manual_en`

use std::path::Path;

use fisgraf::config::{ExportConfig, ProjectConfig};
use fisgraf::data::Workbook;
use fisgraf::gui::export_project;
use fisgraf::i18n::{Lang, set_lang};

fn main() -> anyhow::Result<()> {
    set_lang(Lang::En);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut p = ProjectConfig::load(&root.join("datos_de_prueba/proyectos/01_caida_libre.fisgraf.json"))?;
    p.series[0].label = "Photogates".into();
    p.x_axis.label = r"Time $t$ [\unit{s}]".into();
    p.y_axis.label = r"Distance $y$ [\unit{m}]".into();
    p.export = ExportConfig { file_stem: "free_fall".into(), pdf: false, png: true, ..Default::default() };
    let book = Workbook::open(p.excel_path.as_ref().expect("ruta del Excel"))?;
    let report = export_project(&p, Some(&book), &root.join("../manual/figuras")).map_err(anyhow::Error::msg)?;
    println!("{:?} {:?}", report.files, report.warnings);
    Ok(())
}
