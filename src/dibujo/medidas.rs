//! Dónde va cada cosa: tamaño de la ventana, sitio de grupos y tarjetas, y cómo
//! se mueve la selección.

use coderlauncher::datos::Datos;
use coderlauncher::vista::Grupo;
use eframe::egui::{Rect, pos2, vec2};

use super::piezas::*;
use crate::colocador::Area;

#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum Forma {
    #[default]
    Columnas,
    Filas,
    /// Un solo grupo: a tres columnas.
    Unico,
}

/// Salen de todo lo que hay, no de lo filtrado, para que la ventana no baile.
#[derive(Default)]
pub struct Medidas {
    pub(super) forma: Forma,
    columnas: usize,
    pub(super) ancho: f32,
    pub(super) lista: f32,
    ajustes: bool,
}

impl Medidas {
    pub fn de(grupos: &[Grupo], datos: &Datos, area: Area, escala: f32, ajustes: bool) -> Self {
        let columna = if ajustes { 300.0 } else { 264.0 };
        let hueco = ((area.ancho as f32 / escala - 48.0) / columna).floor() as usize;
        let columnas = grupos.len().min(5).min(hueco).max(1);
        let forma = if grupos.len() <= 1 {
            Forma::Unico
        } else if datos.etiquetas.vista == "filas" {
            Forma::Filas
        } else {
            Forma::Columnas
        };
        let ancho = match forma {
            Forma::Columnas => {
                (columnas as f32 * columna + 48.0).max(if ajustes { 760.0 } else { 660.0 })
            }
            _ => 888.0,
        };
        let mut medidas = Self {
            forma,
            columnas,
            ancho,
            lista: 0.0,
            ajustes,
        };
        let tope = (area.alto as f32 / escala * 0.82 - 190.0).max(300.0);
        medidas.lista = medidas.alto_de(grupos).min(tope);
        medidas
    }

    pub(super) fn extra(&self) -> f32 {
        if self.ajustes { BOTONES + PIE } else { 0.0 }
    }

    pub fn ventana(&self) -> [f32; 2] {
        [self.ancho, FIJO + self.extra() + self.lista + 2.0 * MARGEN]
    }

    pub(super) fn interior(&self) -> f32 {
        self.ancho - 2.0 * MARGEN - 16.0
    }

    fn por_fila(&self) -> usize {
        let libre = self.interior() - 2.0 * ZONA - CABECERA_FILA;
        ((libre / (ANCHO_EN_FILA + 3.0)) as usize).max(1)
    }

    /// Sitio de cada grupo, relativo al principio de la lista.
    pub(super) fn zonas(&self, grupos: &[Grupo]) -> Vec<Rect> {
        let mut y = 0.0;
        let ancho_columna = self.interior() / self.columnas as f32;
        let mut fila_alta: f32 = 0.0;
        let mut zonas: Vec<Rect> = grupos
            .iter()
            .enumerate()
            .map(|(i, g)| {
                let n = g.fichas.len();
                match self.forma {
                    Forma::Columnas => {
                        let col = i % self.columnas;
                        if col == 0 {
                            y += fila_alta;
                            fila_alta = 0.0;
                        }
                        let alto = (2.0 * ZONA + CABECERA + n as f32 * PASO).max(84.0);
                        fila_alta = fila_alta.max(alto);
                        Rect::from_min_size(
                            pos2(col as f32 * ancho_columna, y),
                            vec2(ancho_columna, alto),
                        )
                    }
                    Forma::Filas | Forma::Unico => {
                        let alto = if self.forma == Forma::Filas {
                            (n.div_ceil(self.por_fila()) as f32 * PASO).max(CABECERA + 7.0)
                        } else {
                            (CABECERA + n.div_ceil(3) as f32 * PASO).max(76.0)
                        } + 2.0 * ZONA;
                        let r = Rect::from_min_size(pos2(0.0, y), vec2(self.interior(), alto));
                        y += alto;
                        r
                    }
                }
            })
            .collect();
        if self.forma == Forma::Columnas {
            for linea in zonas.chunks_mut(self.columnas) {
                let abajo = linea.iter().fold(0.0, |m: f32, r| m.max(r.bottom()));
                linea.iter_mut().for_each(|r| r.max.y = abajo);
            }
        }
        zonas
    }

    pub(super) fn alto_de(&self, grupos: &[Grupo]) -> f32 {
        let alto = self
            .zonas(grupos)
            .iter()
            .fold(0.0, |m: f32, r| m.max(r.bottom()));
        // Sitio para «Ningún proyecto coincide».
        // En ajustes, además, para que quepa el panel de preferencias.
        alto.max(if self.ajustes { 140.0 } else { 70.0 })
    }

    /// Dónde va la tarjeta `i` de un grupo.
    pub(super) fn tarjeta(&self, zona: Rect, i: usize) -> Rect {
        let dentro = zona.shrink(ZONA);
        let (x, y, ancho) = match self.forma {
            Forma::Columnas => (
                dentro.left(),
                dentro.top() + CABECERA + i as f32 * PASO,
                dentro.width(),
            ),
            Forma::Filas => {
                let n = self.por_fila();
                (
                    dentro.left() + CABECERA_FILA + (i % n) as f32 * (ANCHO_EN_FILA + 3.0),
                    dentro.top() + (i / n) as f32 * PASO,
                    ANCHO_EN_FILA,
                )
            }
            Forma::Unico => {
                let ancho = (dentro.width() - 6.0) / 3.0;
                (
                    dentro.left() + (i % 3) as f32 * (ancho + 3.0),
                    dentro.top() + CABECERA + (i / 3) as f32 * PASO,
                    ancho,
                )
            }
        };
        Rect::from_min_size(pos2(x, y), vec2(ancho, TARJETA_ALTO))
    }

    /// Dentro de un grupo se avanza en su dirección; la otra pareja salta de grupo
    /// (a los que tienen proyectos).
    pub(super) fn mover(
        &self,
        grupos: &[Grupo],
        (g, i): (usize, usize),
        dx: isize,
        dy: isize,
    ) -> (usize, usize) {
        let llenos: Vec<usize> = (0..grupos.len())
            .filter(|&n| !grupos[n].fichas.is_empty())
            .collect();
        let Some(c) = llenos.iter().position(|&n| n == g) else {
            return (g, i);
        };
        let (dentro, fuera) = match self.forma {
            Forma::Columnas => (dy, dx),
            Forma::Filas => (dx, dy),
            Forma::Unico => (dx + 3 * dy, 0),
        };
        if dentro != 0 {
            let n = i.checked_add_signed(dentro);
            return (g, n.filter(|&n| n < grupos[g].fichas.len()).unwrap_or(i));
        }
        match c.checked_add_signed(fuera).and_then(|n| llenos.get(n)) {
            Some(&n) => (n, i.min(grupos[n].fichas.len() - 1)),
            None => (g, i),
        }
    }
}
