//! Idioma de los textos: español (por defecto) o inglés.
//!
//! Cada texto se escribe con sus dos versiones en el mismo lugar donde se usa:
//! [`t`] para textos fijos, [`tf!`](crate::tf) para textos con valores y [`Tr`]
//! para tablas constantes. El idioma es global, así que también lo siguen los
//! mensajes de la lógica numérica. `fisgraf-cli` nunca lo cambia: responde
//! siempre en español.

use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Es, Lang::En];

    /// Nombre del idioma, en ese mismo idioma.
    pub fn name(self) -> &'static str {
        match self {
            Lang::Es => "Español",
            Lang::En => "English",
        }
    }

    fn code(self) -> &'static str {
        match self {
            Lang::Es => "es",
            Lang::En => "en",
        }
    }

    fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.code() == code.trim())
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(Lang::Es as u8);
/// Solo las aplicaciones recuerdan el idioma (no las pruebas ni `fisgraf-cli`).
static REMEMBER: AtomicBool = AtomicBool::new(false);

pub fn lang() -> Lang {
    if CURRENT.load(Ordering::Relaxed) == Lang::En as u8 { Lang::En } else { Lang::Es }
}

/// Cambia el idioma y, en las aplicaciones, lo guarda para la próxima vez.
pub fn set_lang(l: Lang) {
    CURRENT.store(l as u8, Ordering::Relaxed);
    if REMEMBER.load(Ordering::Relaxed)
        && let Some(path) = settings_file()
    {
        // Si no se puede guardar, el idioma igual vale para esta sesión.
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, l.code());
    }
}

/// Recupera el idioma guardado. FisGraf y FisErr comparten la preferencia.
pub fn load_saved() {
    if let Some(l) = settings_file().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| Lang::from_code(&s)) {
        CURRENT.store(l as u8, Ordering::Relaxed);
    }
    REMEMBER.store(true, Ordering::Relaxed);
}

/// `%APPDATA%\FisGraf\idioma.txt` en Windows; `~/.config/FisGraf/idioma.txt` en otros sistemas.
fn settings_file() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("FisGraf").join("idioma.txt"))
}

/// Si los números llevan coma decimal: en español, según la preferencia del
/// proyecto (`setting`); en inglés, siempre punto. No modifica el proyecto.
pub fn decimal_comma(setting: bool) -> bool {
    setting && lang() == Lang::Es
}

/// Texto fijo en el idioma actual.
pub fn t(es: &'static str, en: &'static str) -> &'static str {
    Tr(es, en).get()
}

/// Texto en los dos idiomas, para tablas constantes: `Tr(español, inglés)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tr(pub &'static str, pub &'static str);

impl Tr {
    pub fn get(self) -> &'static str {
        match lang() {
            Lang::Es => self.0,
            Lang::En => self.1,
        }
    }
}

impl fmt::Display for Tr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.get())
    }
}

/// `format!` en el idioma actual: `tf!("{n} puntos" => "{n} points")`.
/// Los argumentos son los mismos para las dos versiones.
#[macro_export]
macro_rules! tf {
    ($es:literal => $en:literal $(, $($arg:tt)*)?) => {
        match $crate::i18n::lang() {
            $crate::i18n::Lang::Es => format!($es $(, $($arg)*)?),
            $crate::i18n::Lang::En => format!($en $(, $($arg)*)?),
        }
    };
}

/// Menú para elegir el idioma. El título va en los dos idiomas para que se
/// encuentre sin entender el actual.
pub fn menu(ui: &mut egui::Ui) {
    ui.menu_button("Idioma / Language", |ui| {
        for l in Lang::ALL {
            if ui.radio(lang() == l, l.name()).clicked() {
                set_lang(l);
                ui.close();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_roundtrip() {
        for l in Lang::ALL {
            assert_eq!(Lang::from_code(&format!("{}\r\n", l.code())), Some(l));
        }
        assert_eq!(Lang::from_code("fr"), None);
    }
}
