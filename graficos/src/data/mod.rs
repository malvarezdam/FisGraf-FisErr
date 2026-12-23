//! Lectura de datos desde Excel (calamine) y rangos tipo `Hoja1!B2:B20`.

pub mod excel;
pub mod range;
pub mod series;

use crate::i18n::t;
use std::path::PathBuf;

pub use excel::{Workbook, parse_number};
pub use range::{CellRange, CellRef, Orientation, RangeEnd, RangeError};
pub use series::{SeriesData, load_series};

#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("{}", tf!("no se pudo abrir {}: {reason}" => "could not open {}: {reason}", path.display()))]
    Open { path: PathBuf, reason: String },

    #[error("{}", tf!("no existe la hoja «{name}» (hojas disponibles: {available})" => "there is no sheet “{name}” (available sheets: {available})"))]
    SheetNotFound { name: String, available: String },

    #[error("{what}: {source}")]
    BadRange { what: String, source: RangeError },

    #[error(transparent)]
    Range(#[from] RangeError),

    #[error("{}", tf!("la celda {cell} contiene «{value}», que no es un número" => "cell {cell} contains “{value}”, which is not a number"))]
    NotNumeric { cell: String, value: String },

    #[error("{}", tf!("{what} tienen distinto número de celdas ({a} y {b})" => "{what} have different numbers of cells ({a} and {b})"))]
    LengthMismatch { what: String, a: usize, b: usize },

    #[error("{}", tf!("falta el error de {axis} en la celda {cell}" => "the error of {axis} is missing in cell {cell}"))]
    MissingError { axis: &'static str, cell: String },

    #[error("{}", tf!("error de {axis} inválido ({detail}): debe ser un número ≥ 0" => "invalid error of {axis} ({detail}): it must be a number ≥ 0"))]
    InvalidError { axis: &'static str, detail: String },

    #[error("{}", t("no hay ninguna fila con x e y a la vez", "there is no row with both x and y"))]
    NoData,

    #[error("{}", tf!("serie «{series}»: {source}" => "series “{series}”: {source}"))]
    InSeries {
        series: String,
        #[source]
        source: Box<DataError>,
    },
}

impl DataError {
    /// Añade el nombre de la serie al mensaje.
    pub fn in_series(self, series: &str) -> Self {
        Self::InSeries {
            series: series.to_owned(),
            source: Box::new(self),
        }
    }
}
