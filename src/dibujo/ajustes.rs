//! Lo que solo sale en ajustes: botones de arriba, preferencias y pie.

use coderlauncher::vista::{self};
use eframe::egui::{self, Align2, Color32, Id, Rect, Stroke, pos2};

use super::piezas::*;
use crate::{App, atajo, editores};

/// La fila de ajustes: Columnas | Filas y «+ Etiqueta».
pub(super) fn botones(app: &mut App, ui: &mut egui::Ui, fila: Rect) {
    let filas = app.datos.etiquetas.vista == "filas";
    let y = fila.center().y + 3.0;
    let nada = Color32::TRANSPARENT;
    let (nueva, x) = boton(
        ui,
        Id::unique("nueva"),
        pos2(fila.right() - 12.0, y),
        app.t.nueva,
        TEXTO,
        nada,
        BORDE_ENCIMA,
    );
    let mut x = x;
    let mut carpetas = false;
    if vista::hay_carpetas_sin_etiquetar(&app.proyectos, &app.datos.etiquetas) {
        let (resp, izquierda) = boton(
            ui,
            Id::unique("carpetas"),
            pos2(x - 6.0, y),
            app.t.desde_carpetas,
            TEXTO,
            nada,
            BORDE_ENCIMA,
        );
        x = izquierda;
        carpetas = resp.on_hover_text(app.t.desde_carpetas_ayuda).clicked();
    }
    let (en_filas, x) = boton(
        ui,
        Id::unique("filas"),
        pos2(x - 14.0, y),
        app.t.filas,
        BOTON,
        if filas { TARJETA_ELEGIDA } else { nada },
        nada,
    );
    let (en_columnas, x) = boton(
        ui,
        Id::unique("columnas"),
        pos2(x - 3.0, y),
        app.t.columnas,
        BOTON,
        if filas { nada } else { TARJETA_ELEGIDA },
        nada,
    );
    texto(
        ui.painter(),
        pos2(fila.left() + 18.0, y),
        Align2::LEFT_CENTER,
        app.t.arrastra,
        12.0,
        SECUNDARIO,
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

/// Preferencias del programa: atajo, arranque con Windows y editor.
pub(super) fn preferencias(app: &mut App, ui: &mut egui::Ui, marco: Rect) {
    let pintor = ui.painter().clone();
    let y = marco.bottom() - PIE + 21.0;
    let nada = Color32::TRANSPARENT;
    // `boton` se coloca por su borde derecho: aquí van de izquierda a derecha.
    let a_la_izquierda = |ui: &mut egui::Ui, id: &str, x: f32, rotulo: &str, relleno: Color32| {
        let derecha = x + ancho_de(ui.painter(), rotulo, 12.0) + 16.0;
        let (resp, _) = boton(
            ui,
            Id::unique(id),
            pos2(derecha, y),
            rotulo,
            TEXTO,
            relleno,
            BORDE_ENCIMA,
        );
        (resp, derecha)
    };

    let mut x = marco.left() + 18.0;
    x += texto(
        &pintor,
        pos2(x, y),
        Align2::LEFT_CENTER,
        app.t.atajo,
        12.0,
        SECUNDARIO,
        80.0,
    ) + 8.0;
    let rotulo = if app.capturando {
        app.t.pulsa_atajo.to_owned()
    } else {
        atajo::nombre(&app.datos.config.atajo, app.t)
    };
    let relleno = if app.capturando {
        TARJETA_ELEGIDA
    } else {
        nada
    };
    let (cambiar, derecha) = a_la_izquierda(ui, "atajo", x, &rotulo, relleno);
    x = derecha + 18.0;

    let marca = if app.inicia { "●  " } else { "○  " };
    let rotulo = format!("{marca}{}", app.t.iniciar_con_windows);
    let relleno = if app.inicia { TARJETA_ELEGIDA } else { nada };
    let (arranque, derecha) = a_la_izquierda(ui, "arranque", x, &rotulo, relleno);
    x = derecha + 18.0;

    // Con más de un editor instalado se elige aquí.
    let mut otro_editor = false;
    if app.editores.len() > 1
        && let Some(actual) = editores::elegido(&app.datos.config, &app.editores)
    {
        let rotulo = format!("Editor: {}", actual.editor.nombre);
        let (resp, derecha) = a_la_izquierda(ui, "editor", x, &rotulo, nada);
        x = derecha + 18.0;
        otro_editor = resp.on_hover_text(app.t.cambiar_editor).clicked();
    }
    if app.atajo_en_uso {
        texto(
            &pintor,
            pos2(x, y),
            Align2::LEFT_CENTER,
            app.t.atajo_en_uso,
            12.0,
            Color32::from_rgb(0xF8, 0x71, 0x71),
            marco.right() - x - 18.0,
        );
    }

    if cambiar.on_hover_text(app.t.cambiar_atajo).clicked() {
        app.capturando = !app.capturando;
        app.atajo_en_uso = false;
        ui.ctx().request_repaint();
    }
    if arranque.clicked() {
        app.alternar_arranque();
        ui.ctx().request_repaint();
    }
    if otro_editor {
        app.cambiar_editor();
    }
}

pub(super) fn pie(app: &App, pintor: &egui::Painter, marco: Rect) {
    let y = marco.bottom() - 17.0;
    pintor.hline(
        marco.x_range(),
        marco.bottom() - PIE,
        Stroke::new(1.0, RAYA),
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
        SECUNDARIO,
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
        SECUNDARIO,
        marco.width() - usado - 46.0,
    );
}
