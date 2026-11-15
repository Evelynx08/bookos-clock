use std::{collections::HashMap, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idioma {
    Es,
    En,
}

impl Idioma {
    pub fn resolver(preferencia: Option<&str>, regional: &str) -> Self {
        match preferencia {
            Some("es") => Self::Es,
            Some("en") => Self::En,
            _ if regional.to_ascii_lowercase().starts_with("es") => Self::Es,
            _ if regional.to_ascii_lowercase().starts_with("en") => Self::En,
            _ => Self::Es,
        }
    }
    pub fn detectar() -> Self {
        let regional = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .filter_map(|k| std::env::var(k).ok())
            .find(|v| !v.is_empty())
            .unwrap_or_default();
        let ajustes = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .and_then(|p| std::fs::read_to_string(p.join("bookos/settings.json")).ok())
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
        Self::resolver(
            ajustes
                .as_ref()
                .and_then(|v| v.get("AppLanguage")?.as_str()),
            &regional,
        )
    }
    pub fn texto(self, es: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Es => es,
            Self::En => en,
        }
    }
    pub fn dias(self) -> [&'static str; 7] {
        match self {
            Self::Es => ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"],
            Self::En => ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
        }
    }
}

pub struct Traducciones {
    pub idioma: Idioma,
    es: HashMap<String, String>,
    en: HashMap<String, String>,
}
impl Traducciones {
    pub fn new() -> Self {
        Self {
            idioma: Idioma::detectar(),
            es: serde_json::from_str(include_str!("../assets/es.json"))
                .expect("diccionario español válido"),
            en: serde_json::from_str(include_str!("../assets/en.json"))
                .expect("diccionario inglés válido"),
        }
    }
    pub fn t(&self, clave: &str) -> String {
        let mapa = if self.idioma == Idioma::Es {
            &self.es
        } else {
            &self.en
        };
        mapa.get(clave)
            .or_else(|| self.es.get(clave))
            .cloned()
            .unwrap_or_else(|| clave.to_owned())
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn idioma_de_bookos_prevalece_y_auto_respeta_la_region() {
        assert_eq!(Idioma::resolver(Some("en"), "es_ES.UTF-8"), Idioma::En);
        assert_eq!(Idioma::resolver(Some("auto"), "es_ES.UTF-8"), Idioma::Es);
        assert_eq!(Idioma::resolver(None, "en_GB.UTF-8"), Idioma::En);
        assert_eq!(Idioma::resolver(None, "fr_FR.UTF-8"), Idioma::Es);
    }
    #[test]
    fn diccionarios_tienen_las_mismas_claves() {
        let t = Traducciones::new();
        assert_eq!(t.es.len(), t.en.len());
        for k in t.es.keys() {
            assert!(t.en.contains_key(k), "falta {k}");
        }
    }
}
