//! Lo que solo sale en ajustes: los botones de arriba, el pie y las preferencias.

use eframe::egui::{self, Align2, Color32, Id, Rect, Stroke, pos2, vec2};

use super::piezas::*;
use super::tema::tema;
use crate::{App, atajo, editores};
use coderlauncher::vista;

pub(super) fn botones(app: &mut App, ui: &mut egui::Ui, fila: Rect) {
    let t = tema();
    let filas = app.datos.etiquetas.vista == "filas";
    let y = fila.center().y + 3.0;
    let nada = Color32::TRANSPARENT;
    let (nueva, x) = boton(
        ui,
        Id::unique("nueva"),
        pos2(fila.right() - 12.0, y),
        app.t.nueva,
        t.texto,
        nada,
        t.borde_encima,
    );
    let mut x = x;
    let mut carpetas = false;
    if vista::hay_carpetas_sin_etiquetar(&app.proyectos, &app.datos.etiquetas) {
        let (resp, izquierda) = boton(
            ui,
            Id::unique("carpetas"),
            pos2(x - 6.0, y),
            app.t.desde_carpetas,
            t.texto,
            nada,
            t.borde_encima,
        );
        x = izquierda;
        carpetas = resp.on_hover_text(app.t.desde_carpetas_ayuda).clicked();
    }
    let (en_filas, x) = boton(
        ui,
        Id::unique("filas"),
        pos2(x - 14.0, y),
        app.t.filas,
        t.boton,
        if filas { t.elegida } else { nada },
        nada,
    );
    let (en_columnas, x) = boton(
        ui,
        Id::unique("columnas"),
        pos2(x - 3.0, y),
        app.t.columnas,
        t.boton,
        if filas { nada } else { t.elegida },
        nada,
    );
    texto(
        ui.painter(),
        pos2(fila.left() + 18.0, y),
        Align2::LEFT_CENTER,
        app.t.arrastra,
        12.0,
        t.secundario,
        x - fila.left() - 30.0,
    );
    if carpetas {
        app.desde_carpetas();
    } else if nueva.clicked() {
        app.nueva_etiqueta();
    } else if en_filas.clicked() {
        app.cambiar_vista("filas");
    } else if en_columnas.clicked() {
        app.cambiar_vista("columnas");
    }
}

/// La ayuda de teclado y cuántos proyectos se ven.
pub(super) fn pie(app: &App, pintor: &egui::Painter, marco: Rect) {
    let t = tema();
    let y = marco.bottom() - PIE / 2.0;
    pintor.hline(
        marco.x_range(),
        marco.bottom() - PIE,
        Stroke::new(1.0, t.raya),
    );
    let visibles = app
        .proyectos
        .iter()
        .filter(|p| !app.datos.ocultos.contains(&p.relativa))
        .count();
    let cuenta = (app.t.visibles)(visibles, app.proyectos.len());
    let usado = texto(
        pintor,
        pos2(marco.right() - 18.0, y),
        Align2::RIGHT_CENTER,
        &cuenta,
        12.0,
        t.secundario,
        200.0,
    );
    let mover = if app.datos.etiquetas.vista == "filas" {
        "Ctrl+↑↓"
    } else {
        "Ctrl+←→"
    };
    let ayuda = (app.t.ayuda)(mover);
    texto(
        pintor,
        pos2(marco.left() + 18.0, y),
        Align2::LEFT_CENTER,
        &ayuda,
        12.0,
        t.secundario,
        marco.width() - usado - 46.0,
    );
}

const ANCHO: f32 = 340.0;
const FILA: f32 = 34.0;

/// Dónde está el botón que abre el panel: pulsarlo no cuenta como «fuera».
pub(super) fn sitio_del_boton() -> Id {
    Id::unique("boton-preferencias")
}

/// Panel con lo propio del programa: atajo, arranque, tema y editor.
pub(super) fn preferencias(app: &mut App, ui: &mut egui::Ui, marco: Rect) {
    if !app.preferencias {
        return;
    }
    let t = tema();
    let editor = (app.editores.len() > 1)
        .then(|| editores::elegido(&app.datos.config, &app.editores))
        .flatten();
    let filas = 3 + usize::from(editor.is_some());
    let aviso = if app.atajo_en_uso { 22.0 } else { 0.0 };
    let caja = Rect::from_min_size(
        marco.min + vec2(10.0, BARRA - 4.0),
        vec2(ANCHO, filas as f32 * FILA + aviso + 16.0),
    );

    let (mut cambiar, mut arranque, mut otro_editor) = (false, false, false);
    let mut tema_nuevo = None;
    let fuera = flotante(ui, Id::unique("preferencias"), caja, |ui| {
        let mut y = caja.top() + 8.0 + FILA / 2.0;
        let izquierda = caja.left() + 14.0;
        let derecha = caja.right() - 12.0;
        let rotulo = |ui: &egui::Ui, y: f32, que: &str| {
            texto(
                ui.painter(),
                pos2(izquierda, y),
                Align2::LEFT_CENTER,
                que,
                12.5,
                t.texto,
                150.0,
            );
        };

        rotulo(ui, y, app.t.atajo);
        let tecla = if app.capturando {
            app.t.pulsa_atajo.to_owned()
        } else {
            atajo::nombre(&app.datos.config.atajo, app.t)
        };
        let relleno = if app.capturando {
            t.elegida
        } else {
            Color32::TRANSPARENT
        };
        let (resp, _) = boton(
            ui,
            Id::unique("atajo"),
            pos2(derecha, y),
            &tecla,
            t.texto,
            relleno,
            t.borde_encima,
        );
        cambiar = resp.on_hover_text(app.t.cambiar_atajo).clicked();
        if app.atajo_en_uso {
            y += aviso;
            texto(
                ui.painter(),
                pos2(derecha, y),
                Align2::RIGHT_CENTER,
                app.t.atajo_en_uso,
                11.5,
                Color32::from_rgb(0xE0, 0x52, 0x52),
                ANCHO - 28.0,
            );
        }

        y += FILA;
        rotulo(ui, y, app.t.iniciar_con_windows);
        let sitio = Rect::from_center_size(pos2(derecha - 18.0, y), vec2(36.0, 20.0));
        arranque = interruptor(
            ui,
            Id::unique("arranque"),
            sitio,
            app.inicia,
            app.t.iniciar_con_windows,
        )
        .clicked();

        y += FILA;
        rotulo(ui, y, app.t.tema);
        let mut x = derecha;
        for (valor, nombre) in [
            ("light", app.t.tema_claro),
            ("dark", app.t.tema_oscuro),
            ("", app.t.tema_auto),
        ] {
            let puesto = app.datos.config.tema == valor;
            let (resp, borde) = boton(
                ui,
                Id::unique(("tema", valor)),
                pos2(x, y),
                nombre,
                t.texto,
                if puesto {
                    t.elegida
                } else {
                    Color32::TRANSPARENT
                },
                if puesto { t.acento } else { t.borde },
            );
            if resp.clicked() {
                tema_nuevo = Some(valor);
            }
            x = borde - 3.0;
        }

        if let Some(actual) = &editor {
            y += FILA;
            rotulo(ui, y, "Editor");
            let (resp, _) = boton(
                ui,
                Id::unique("editor"),
                pos2(derecha, y),
                actual.editor.nombre,
                t.texto,
                Color32::TRANSPARENT,
                t.borde_encima,
            );
            otro_editor = resp.on_hover_text(app.t.cambiar_editor).clicked();
        }
    });

    if cambiar {
        app.capturando = !app.capturando;
        app.atajo_en_uso = false;
    }
    if arranque {
        app.alternar_arranque();
    }
    if let Some(valor) = tema_nuevo {
        app.cambiar_tema(valor);
    }
    if otro_editor {
        app.cambiar_editor();
    }
    let en_boton = ui
        .data(|d| d.get_temp::<Rect>(sitio_del_boton()))
        .zip(ui.input(|i| i.pointer.interact_pos()))
        .is_some_and(|(r, p)| r.contains(p));
    if fuera && !en_boton {
        app.preferencias = false;
        app.capturando = false;
    }
    if cambiar || arranque || otro_editor || tema_nuevo.is_some() || fuera {
        ui.ctx().request_repaint();
    }
}
