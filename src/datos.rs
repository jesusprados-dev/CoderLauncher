//! Archivos del usuario: se leen en cada apertura y se guardan al momento.

use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(default)]
pub struct Config {
    pub raiz: PathBuf,
    pub excluir: Vec<String>,
    pub profundidad: usize,
    /// Ruta al ejecutable del editor; vacía = autodetectar.
    pub codigo: String,
    /// `vscode`, `cursor`, `windsurf` o `vscodium`; vacío = el primero que haya.
    pub editor: String,
    /// Lo que convierte una carpeta en proyecto.
    pub marcas: Vec<String>,
    /// `es` o `en`; vacío = el de Windows.
    pub idioma: String,
    /// Atajo global, como `Ctrl+Alt+Space`; vacío = ese mismo.
    pub atajo: String,
    /// `dark`, `light` o vacío (el de Windows).
    pub tema: String,
    /// Color `#RRGGBB` de lo seleccionado; vacío = el de Windows.
    pub acento: String,
    pub maximizar: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            raiz: PathBuf::new(),
            excluir: Vec::new(),
            profundidad: 4,
            codigo: String::new(),
            editor: String::new(),
            marcas: ["CLAUDE.md", "AGENTS.md", ".git"].map(String::from).into(),
            idioma: String::new(),
            atajo: String::new(),
            tema: String::new(),
            acento: String::new(),
            maximizar: true,
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Etiqueta {
    pub id: String,
    pub nombre: String,
    pub color: String,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Etiquetas {
    /// `columnas` o `filas`.
    pub vista: String,
    /// La rueda se ilumina hasta que se entra en ajustes.
    pub guia: bool,
    /// `false` si el usuario quitó «Sin etiqueta».
    pub sin_etiqueta: bool,
    pub etiquetas: Vec<Etiqueta>,
    /// Ruta relativa → id de etiqueta.
    pub asignaciones: HashMap<String, String>,
}

impl Default for Etiquetas {
    fn default() -> Self {
        Self {
            vista: "columnas".into(),
            guia: true,
            sin_etiqueta: true,
            etiquetas: Vec::new(),
            asignaciones: HashMap::new(),
        }
    }
}

#[derive(Default, Debug)]
pub struct Datos {
    /// Dónde están los archivos.
    pub carpeta: PathBuf,
    pub config: Config,
    pub etiquetas: Etiquetas,
    /// Rutas relativas.
    pub ocultos: HashSet<String>,
    /// Ruta relativa → `yyyyMMddHHmmss`.
    pub uso: HashMap<String, String>,
    /// Cómo se llama «Sin etiqueta» en el idioma en uso; vacío = en español.
    pub nombre_sin: String,
    /// Archivos que existen pero no se han podido leer.
    pub errores: Vec<String>,
}

/// `Ok(None)` si el archivo no existe. Admite la marca BOM que ponen algunos editores.
fn leer<T: DeserializeOwned>(ruta: &Path) -> Result<Option<T>, String> {
    let texto = match std::fs::read_to_string(ruta) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", ruta.display())),
    };
    serde_json::from_str(texto.trim_start_matches('\u{feff}'))
        .map(Some)
        .map_err(|e| format!("{}: {e}", ruta.display()))
}

/// Escribe en un archivo aparte y lo renombra: un corte no deja el bueno a medias.
/// Si el que había no se puede entender, se guarda antes como `.roto`.
fn guardar<T: Serialize>(ruta: &Path, valor: &T) -> Result<(), String> {
    let fallo = |e: std::io::Error| format!("{}: {e}", ruta.display());
    if leer::<serde_json::Value>(ruta).is_err() {
        std::fs::copy(ruta, ruta.with_extension("json.roto")).map_err(fallo)?;
    }
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta).map_err(fallo)?;
    }
    let texto = serde_json::to_string_pretty(valor).map_err(|e| e.to_string())?;
    let nuevo = ruta.with_extension("json.nuevo");
    std::fs::write(&nuevo, texto).map_err(fallo)?;
    std::fs::rename(&nuevo, ruta).map_err(fallo)
}

/// Añade una línea a `errores.log`, que solo existe si algo ha fallado.
pub fn registrar(carpeta: &Path, mensaje: &str) {
    use std::io::Write;
    let _ = std::fs::create_dir_all(carpeta);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(carpeta.join("errores.log"))
    {
        let _ = writeln!(f, "{mensaje}");
    }
}

impl Datos {
    pub fn cargar(carpeta: &Path) -> Self {
        let mut errores = Vec::new();
        fn o_defecto<T: DeserializeOwned + Default>(ruta: PathBuf, errores: &mut Vec<String>) -> T {
            match leer(&ruta) {
                Ok(v) => v.unwrap_or_default(),
                Err(e) => {
                    errores.push(e);
                    T::default()
                }
            }
        }
        Self {
            carpeta: carpeta.to_path_buf(),
            etiquetas: o_defecto(carpeta.join("etiquetas.json"), &mut errores),
            ocultos: o_defecto(carpeta.join("ocultos.json"), &mut errores),
            config: o_defecto(carpeta.join("config.json"), &mut errores),
            uso: o_defecto(carpeta.join("uso.json"), &mut errores),
            nombre_sin: String::new(),
            errores,
        }
    }

    pub fn guardar_config(&self) -> Result<(), String> {
        guardar(&self.carpeta.join("config.json"), &self.config)
    }

    pub fn guardar_etiquetas(&self) -> Result<(), String> {
        guardar(&self.carpeta.join("etiquetas.json"), &self.etiquetas)
    }

    pub fn guardar_ocultos(&self) -> Result<(), String> {
        let mut lista: Vec<&String> = self.ocultos.iter().collect();
        lista.sort();
        guardar(&self.carpeta.join("ocultos.json"), &lista)
    }

    pub fn guardar_uso(&self) -> Result<(), String> {
        guardar(&self.carpeta.join("uso.json"), &self.uso)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sin_archivos_salen_los_valores_por_defecto() {
        let d = Datos::cargar(Path::new("no-existe"));
        assert_eq!(d.config.profundidad, 4);
        assert!(d.config.maximizar && d.etiquetas.sin_etiqueta);
        assert!(d.errores.is_empty());
    }

    #[test]
    fn lee_con_bom_y_avisa_si_esta_roto() {
        let dir = std::env::temp_dir().join(format!("cl-datos-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("etiquetas.json"),
            "\u{feff}{\"vista\":\"filas\",\"sinEtiqueta\":false}",
        )
        .unwrap();
        std::fs::write(dir.join("ocultos.json"), "[roto").unwrap();
        let d = Datos::cargar(&dir);
        assert_eq!(d.etiquetas.vista, "filas");
        assert!(!d.etiquetas.sin_etiqueta);
        assert_eq!(d.errores.len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn guarda_relee_y_conserva_el_roto() {
        let dir = std::env::temp_dir().join(format!("cl-guardar-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ocultos.json"), "[roto").unwrap();
        let mut d = Datos::cargar(&dir);
        d.ocultos.insert("x".into());
        d.guardar_ocultos().unwrap();
        d.etiquetas.guia = false;
        d.guardar_etiquetas().unwrap();
        let d = Datos::cargar(&dir);
        assert!(d.ocultos.contains("x") && !d.etiquetas.guia && d.errores.is_empty());
        assert!(dir.join("ocultos.json.roto").is_file());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
