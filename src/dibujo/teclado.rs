//! El teclado de la ventana, incluida la captura de un atajo nuevo.

use eframe::egui::{self, Id, Key};

use crate::{App, atajo};

/// Se lee antes de que lo consuma la caja de texto.
pub(super) fn teclado(app: &mut App, ctx: &egui::Context, buscador: Id) {
    if app.editando.is_some() {
        return; // ↵ y Esc son de la caja del nombre.
    }
    if app.capturando {
        capturar(app, ctx);
        return;
    }
    // ← y → solo mueven la selección si no estorban a quien escribe.
    let cursor = egui::text_edit::TextEditState::load(ctx, buscador)
        .and_then(|s| s.cursor.char_range())
        .map(|r| r.primary.index);
    let vacio = app.texto.is_empty();
    let largo = app.texto.chars().count();
    let al_principio = vacio || cursor == Some(0.into());
    let al_final = vacio || cursor == Some(largo.into());

    let (mut dx, mut dy, mut paso, mut enter, mut esc) = (0, 0, 0, false, false);
    let filas = app.datos.etiquetas.vista == "filas";
    let ajustes = app.ajustes;
    ctx.input_mut(|i| {
        if ajustes {
            let (antes, despues) = if filas {
                (Key::ArrowUp, Key::ArrowDown)
            } else {
                (Key::ArrowLeft, Key::ArrowRight)
            };
            paso -= i.consume_key(egui::Modifiers::CTRL, antes) as isize;
            paso += i.consume_key(egui::Modifiers::CTRL, despues) as isize;
        }
        let n = egui::Modifiers::NONE;
        dy += i.consume_key(n, Key::ArrowDown) as isize;
        dy -= i.consume_key(n, Key::ArrowUp) as isize;
        if al_final {
            dx += i.consume_key(n, Key::ArrowRight) as isize;
        }
        if al_principio {
            dx -= i.consume_key(n, Key::ArrowLeft) as isize;
        }
        enter = i.consume_key(n, Key::Enter);
        esc = i.consume_key(n, Key::Escape);
    });

    if paso != 0 {
        app.mover_etiqueta(paso);
    }
    if (dx, dy) != (0, 0) {
        app.elegido = app.medidas.mover(&app.grupos, app.elegido, dx, dy);
        app.seguir = true;
    }
    if enter {
        if !app.ajustes {
            app.abrir(ctx);
        } else if let Some(rel) = app.ficha().map(|f| f.proyecto.relativa.clone()) {
            app.alternar_oculto(&rel);
        }
    }
    if esc {
        if app.preferencias {
            app.preferencias = false;
        } else if app.eligiendo.take().is_some() {
        } else if !app.texto.is_empty() {
            app.texto.clear();
            app.filtrar(None);
        } else if app.ajustes {
            app.alternar_ajustes();
        } else {
            app.ocultar(ctx);
        }
        ctx.request_repaint();
    }
}

/// Lo que se pulse ahora es el nuevo atajo: no llega a nada más.
pub(super) fn capturar(app: &mut App, ctx: &egui::Context) {
    let pulsadas = ctx.input_mut(|i| {
        let pulsadas = i.events.iter().find_map(|e| match e {
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => Some((*key, *modifiers)),
            _ => None,
        });
        i.events
            .retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_)));
        pulsadas
    });
    match pulsadas {
        Some((Key::Escape, _)) => app.capturando = false,
        Some((tecla, modificadores)) => {
            if let Some(nuevo) = atajo::de_teclas(tecla, modificadores) {
                app.cambiar_atajo(&nuevo);
            }
        }
        None => return,
    }
    ctx.request_repaint();
}
