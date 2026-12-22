//! Qué se pinta: grupos por etiqueta, búsqueda y orden.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::datos::{Datos, Etiqueta, Etiquetas};
use crate::proyectos::Proyecto;

pub const SIN_ETIQUETA: &str = "Sin etiqueta";
pub const GRIS: &str = "#8B93A7";
/// Los colores que se van dando a las etiquetas nuevas.
pub const PALETA: [&str; 8] = [
    "#F59E0B", "#60A5FA", "#34D399", "#C084FC", "#F472B6", "#22D3EE", "#F87171", "#A3E635",
];

#[derive(Debug)]
pub struct Ficha {
    pub proyecto: Proyecto,
    /// Carpeta que lo contiene. En la vista normal se omite si ya lo dice la etiqueta.
    pub detalle: String,
    pub oculto: bool,
    rango: u8,
    uso: String,
}

#[derive(Debug)]
pub struct Grupo {
    /// `None` en «Sin etiqueta».
    pub id: Option<String>,
    pub nombre: String,
    pub color: String,
    pub fichas: Vec<Ficha>,
}

/// Minúsculas y sin tildes.
pub fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .nfd()
        .filter(|&c| !is_combining_mark(c))
        .collect()
}

/// Los grupos en su orden, «Sin etiqueta» al final. En la vista normal solo los que
/// tienen algo; en ajustes salen también los vacíos y los proyectos ocultos.
pub fn agrupar(proyectos: &[Proyecto], datos: &Datos, consulta: &str, ajustes: bool) -> Vec<Grupo> {
    let consulta = normalizar(consulta);
    let palabras: Vec<&str> = consulta.split_whitespace().collect();
    let etiquetas = &datos.etiquetas;

    // La posición de la etiqueta de cada proyecto; la última es «Sin etiqueta».
    let sin = etiquetas.etiquetas.len();
    let mut grupos: Vec<Grupo> = etiquetas
        .etiquetas
        .iter()
        .map(|e| (Some(e.id.clone()), e.nombre.clone(), e.color.clone()))
        .chain([(
            None,
            if datos.nombre_sin.is_empty() {
                SIN_ETIQUETA.into()
            } else {
                datos.nombre_sin.clone()
            },
            GRIS.into(),
        )])
        .map(|(id, nombre, color)| Grupo {
            id,
            nombre,
            color,
            fichas: Vec::new(),
        })
        .collect();

    for p in proyectos {
        let oculto = datos.ocultos.contains(&p.relativa);
        if oculto && !ajustes {
            continue;
        }
        let i = etiquetas
            .asignaciones
            .get(&p.relativa)
            .and_then(|id| etiquetas.etiquetas.iter().position(|e| &e.id == id))
            .unwrap_or(sin);
        let grupo = &mut grupos[i];
        let texto = normalizar(&format!("{} {}", p.relativa, grupo.nombre));
        if !palabras.iter().all(|t| texto.contains(t)) {
            continue;
        }
        let nombre = normalizar(&p.nombre);
        let rango = match palabras.first() {
            Some(t) if nombre.starts_with(t) => 0,
            Some(t) if nombre.contains(t) => 1,
            _ => 2,
        };
        // En ajustes, lo que cuelga de la raíz dice el nombre de la raíz.
        let carpeta = if ajustes && p.padre.is_empty() {
            datos
                .config
                .raiz
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        } else {
            p.padre.clone()
        };
        let detalle = if normalizar(&carpeta) == normalizar(&grupo.nombre) {
            String::new()
        } else {
            carpeta
        };
        let uso = datos.uso.get(&p.relativa).cloned().unwrap_or_default();
        grupo.fichas.push(Ficha {
            proyecto: p.clone(),
            detalle,
            oculto,
            rango,
            uso,
        });
    }

    let hay_etiquetas = sin > 0;
    grupos.retain(|g| {
        // «Sin etiqueta» quitada solo vuelve si hay algún proyecto sin colocar.
        !g.fichas.is_empty()
            || (ajustes
                && palabras.is_empty()
                && hay_etiquetas
                && (g.id.is_some() || etiquetas.sin_etiqueta))
    });
    for g in &mut grupos {
        g.fichas.sort_by(|a, b| {
            let nombre = |f: &Ficha| normalizar(&f.proyecto.nombre);
            if ajustes {
                a.oculto
                    .cmp(&b.oculto)
                    .then_with(|| nombre(a).cmp(&nombre(b)))
            } else {
                a.rango
                    .cmp(&b.rango)
                    .then_with(|| b.uso.cmp(&a.uso))
                    .then_with(|| nombre(a).cmp(&nombre(b)))
            }
        });
    }
    grupos
}

/// Grupo y posición de la mejor coincidencia: la que abre ↵.
pub fn mejor(grupos: &[Grupo]) -> (usize, usize) {
    grupos
        .iter()
        .enumerate()
        .flat_map(|(g, grupo)| grupo.fichas.iter().enumerate().map(move |(i, f)| (g, i, f)))
        .min_by(|a, b| {
            a.2.rango
                .cmp(&b.2.rango)
                .then_with(|| b.2.uso.cmp(&a.2.uso))
        })
        .map_or((0, 0), |(g, i, _)| (g, i))
}

/// La carpeta de primer nivel del proyecto, si cuelga de alguna.
fn carpeta_de(p: &Proyecto) -> Option<String> {
    let (carpeta, _) = p.relativa.split_once('\\')?;
    Some(carpeta.chars().take(30).collect())
}

/// Hay proyectos sin etiqueta que están dentro de una carpeta.
pub fn hay_carpetas_sin_etiquetar(proyectos: &[Proyecto], etiquetas: &Etiquetas) -> bool {
    proyectos
        .iter()
        .any(|p| !etiquetado(p, etiquetas) && carpeta_de(p).is_some())
}

fn etiquetado(p: &Proyecto, etiquetas: &Etiquetas) -> bool {
    etiquetas
        .asignaciones
        .get(&p.relativa)
        .is_some_and(|id| etiquetas.etiquetas.iter().any(|e| &e.id == id))
}

/// Da a cada proyecto sin etiqueta la de su carpeta de primer nivel, creándola si
/// no hay ya una con ese nombre. No cambia lo que ya estaba etiquetado.
/// `marca` hace únicos los identificadores nuevos.
pub fn etiquetar_por_carpetas(proyectos: &[Proyecto], etiquetas: &mut Etiquetas, marca: &str) {
    let mut sueltos: Vec<(String, &Proyecto)> = proyectos
        .iter()
        .filter(|p| !etiquetado(p, etiquetas))
        .filter_map(|p| Some((carpeta_de(p)?, p)))
        .collect();
    sueltos.sort_by_key(|(carpeta, p)| (normalizar(carpeta), p.relativa.clone()));
    for (carpeta, p) in sueltos {
        let ya = etiquetas
            .etiquetas
            .iter()
            .find(|e| normalizar(&e.nombre) == normalizar(&carpeta));
        let id = match ya {
            Some(e) => e.id.clone(),
            None => {
                let n = etiquetas.etiquetas.len();
                let id = format!("{marca}-{n}");
                etiquetas.etiquetas.push(Etiqueta {
                    id: id.clone(),
                    nombre: carpeta,
                    color: PALETA[n % PALETA.len()].into(),
                });
                id
            }
        };
        etiquetas.asignaciones.insert(p.relativa.clone(), id);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn proyecto(relativa: &str) -> Proyecto {
        let (padre, nombre) = relativa.rsplit_once('\\').unwrap_or(("", relativa));
        Proyecto {
            nombre: nombre.into(),
            ruta: relativa.into(),
            relativa: relativa.into(),
            padre: padre.into(),
        }
    }

    fn datos() -> Datos {
        let mut d = Datos::default();
        d.etiquetas.etiquetas.push(Etiqueta {
            id: "t".into(),
            nombre: "Trabajo".into(),
            color: "#60A5FA".into(),
        });
        for r in ["Trabajo\\Nómina", "Trabajo\\Web"] {
            d.etiquetas.asignaciones.insert(r.into(), "t".into());
        }
        d.uso.insert("Trabajo\\Web".into(), "20260101000000".into());
        d
    }

    fn nombres(grupos: &[Grupo]) -> Vec<Vec<&str>> {
        grupos
            .iter()
            .map(|g| {
                g.fichas
                    .iter()
                    .map(|f| f.proyecto.nombre.as_str())
                    .collect()
            })
            .collect()
    }

    #[test]
    fn ordena_por_uso_y_deja_sin_etiqueta_al_final() {
        let p = ["Suelto", "Trabajo\\Nómina", "Trabajo\\Web"].map(proyecto);
        let g = agrupar(&p, &datos(), "", false);
        assert_eq!(nombres(&g), [vec!["Web", "Nómina"], vec!["Suelto"]]);
        assert_eq!(g[1].nombre, SIN_ETIQUETA);
        assert!(g[0].fichas[0].detalle.is_empty());
    }

    #[test]
    fn busca_sin_tildes_y_no_enseña_ocultos() {
        let p = ["Suelto", "Trabajo\\Nómina", "Trabajo\\Web"].map(proyecto);
        let mut d = datos();
        assert_eq!(
            nombres(&agrupar(&p, &d, "NOMI trabajo", false)),
            [vec!["Nómina"]]
        );
        d.ocultos.insert("Trabajo\\Nómina".into());
        assert!(agrupar(&p, &d, "nomi", false).is_empty());
    }

    #[test]
    fn en_ajustes_salen_los_vacios_y_los_ocultos_al_final() {
        let p = ["Trabajo\\Nómina", "Trabajo\\Web"].map(proyecto);
        let mut d = datos();
        d.ocultos.insert("Trabajo\\Nómina".into());
        let g = agrupar(&p, &d, "", true);
        assert_eq!(nombres(&g), [vec!["Web", "Nómina"], vec![]]);
        d.etiquetas.sin_etiqueta = false;
        assert_eq!(agrupar(&p, &d, "", true).len(), 1);
    }

    #[test]
    fn crea_etiquetas_desde_carpetas_sin_tocar_las_puestas() {
        let p = [
            "Suelto",
            "trabajo\\Otro",
            "Ocio\\Cine",
            "Ocio\\x\\Juegos",
            "Trabajo\\Web",
        ]
        .map(proyecto);
        let mut e = datos().etiquetas;
        assert!(hay_carpetas_sin_etiquetar(&p, &e));
        etiquetar_por_carpetas(&p, &mut e, "m");
        let nombres: Vec<_> = e.etiquetas.iter().map(|e| e.nombre.as_str()).collect();
        assert_eq!(nombres, ["Trabajo", "Ocio"]);
        assert_eq!(e.asignaciones["Ocio\\x\\Juegos"], "m-1");
        assert_eq!(e.asignaciones["trabajo\\Otro"], "t");
        assert!(!e.asignaciones.contains_key("Suelto"));
        assert!(!hay_carpetas_sin_etiquetar(&p, &e));
    }

    #[test]
    fn la_mejor_es_la_que_empieza_por_lo_escrito() {
        let p = ["Antena", "Trabajo\\Web"].map(proyecto);
        let g = agrupar(&p, &datos(), "an", false);
        assert_eq!(mejor(&g), (0, 0));
        assert_eq!(nombres(&g), [vec!["Antena"]]);
    }
}
