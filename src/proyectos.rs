//! Un proyecto es la primera carpeta, bajando desde la raíz, que tiene alguna de
//! las marcas (`CLAUDE.md`, `AGENTS.md`, `.git`…).

use std::path::PathBuf;

use crate::datos::Config;

#[derive(Debug, Clone, PartialEq)]
pub struct Proyecto {
    pub nombre: String,
    pub ruta: PathBuf,
    /// Ruta relativa a la raíz, con `\`: identifica al proyecto.
    pub relativa: String,
    /// Carpeta que lo contiene; vacía si cuelga de la raíz.
    pub padre: String,
}

/// Carpetas de dependencias y de compilación: nunca hay proyectos propios dentro
/// y suelen ser enormes. Si una tiene marca, cuenta como proyecto igualmente.
const SIN_PROYECTOS: [&str; 5] = ["node_modules", "target", "vendor", "venv", "__pycache__"];

pub fn escanear(config: &Config) -> Vec<Proyecto> {
    let mut lista = Vec::new();
    if config.raiz.as_os_str().is_empty() {
        return lista;
    }
    let mut pila = vec![(config.raiz.clone(), Vec::<String>::new())];
    while let Some((carpeta, partes)) = pila.pop() {
        // Las carpetas ilegibles se saltan.
        let Ok(hijos) = std::fs::read_dir(&carpeta) else {
            continue;
        };
        for hijo in hijos.flatten() {
            let ruta = hijo.path();
            let nombre = hijo.file_name().to_string_lossy().into_owned();
            if nombre.starts_with('.') || !ruta.is_dir() {
                continue;
            }
            let mut suyas = partes.clone();
            suyas.push(nombre.clone());
            let relativa = suyas.join("\\");
            if config.excluir.contains(&relativa) {
                continue;
            }
            if config.marcas.iter().any(|m| ruta.join(m).exists()) {
                lista.push(Proyecto {
                    nombre,
                    ruta,
                    relativa,
                    padre: partes.last().cloned().unwrap_or_default(),
                });
            } else if suyas.len() < config.profundidad
                && !SIN_PROYECTOS.contains(&nombre_de(&suyas))
            {
                pila.push((ruta, suyas));
            }
        }
    }
    lista
}

fn nombre_de(partes: &[String]) -> &str {
    partes.last().map_or("", String::as_str)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn no_entra_en_carpetas_de_dependencias() {
        let raiz = std::env::temp_dir().join(format!("cl-deps-{}", std::process::id()));
        for d in ["node_modules/paquete", "src/target/x", "vendor"] {
            std::fs::create_dir_all(raiz.join(d)).unwrap();
            std::fs::write(raiz.join(d).join("CLAUDE.md"), "").unwrap();
        }
        let config = Config {
            raiz: raiz.clone(),
            ..Config::default()
        };
        // `vendor` tiene marca propia: es un proyecto.
        let hallados: Vec<_> = escanear(&config).into_iter().map(|p| p.nombre).collect();
        assert_eq!(hallados, ["vendor"]);
        std::fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn vale_cualquiera_de_las_marcas() {
        let raiz = std::env::temp_dir().join(format!("cl-marcas-{}", std::process::id()));
        for d in ["a/.git", "b", "c"] {
            std::fs::create_dir_all(raiz.join(d)).unwrap();
        }
        std::fs::write(raiz.join("b/AGENTS.md"), "").unwrap();
        let mut config = Config {
            raiz: raiz.clone(),
            ..Config::default()
        };
        let nombres = |c: &Config| {
            let mut n: Vec<_> = escanear(c).into_iter().map(|p| p.nombre).collect();
            n.sort();
            n
        };
        assert_eq!(nombres(&config), ["a", "b"]);
        config.marcas = vec!["CLAUDE.md".into()];
        assert!(nombres(&config).is_empty());
        std::fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn para_en_el_primer_claude_md_y_respeta_exclusiones() {
        let raiz = std::env::temp_dir().join(format!("cl-escaneo-{}", std::process::id()));
        for (carpeta, marcada) in [
            ("Grupo/Uno", true),
            ("Grupo/Uno/dentro", true),
            ("Grupo/Fuera", true),
            (".oculta", true),
            ("a/b/c/d", true),
            ("a/b/c2", true),
        ] {
            let d = raiz.join(carpeta);
            std::fs::create_dir_all(&d).unwrap();
            if marcada {
                std::fs::write(d.join("CLAUDE.md"), "").unwrap();
            }
        }
        let config = Config {
            raiz: raiz.clone(),
            excluir: vec!["Grupo\\Fuera".into()],
            profundidad: 3,
            ..Config::default()
        };
        let mut hallados: Vec<_> = escanear(&config)
            .into_iter()
            .map(|p| (p.relativa, p.padre))
            .collect();
        hallados.sort();
        assert_eq!(
            hallados,
            [
                ("Grupo\\Uno".to_string(), "Grupo".to_string()),
                ("a\\b\\c2".to_string(), "b".to_string()),
            ]
        );
        std::fs::remove_dir_all(&raiz).unwrap();
    }
}
