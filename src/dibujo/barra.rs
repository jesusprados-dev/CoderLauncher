//! La barra de arriba: píldora o buscador, y la rueda.

use std::time::Duration;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Id, Rect, Sense, Stroke, pos2, vec2,
};

use super::piezas::*;
use crate::App;

/// Píldora o buscador en el centro y la rueda a la derecha.
pub(super) fn barra_superior(app: &mut App, ui: &mut egui::Ui, barra: Rect, buscador: Id) {
    let ctx = ui.ctx().clone();
    let pintor = ui.painter().clone();
    if app.texto.is_empty() {
        let pista = if app.ajustes {
            app.t.filtrar
        } else {
            app.t.buscar
        };
        let pildora = Rect::from_center_size(barra.center(), vec2(150.0, 22.0));
        pintor.rect_filled(pildora, CornerRadius::same(11), TARJETA);
        texto(
            &pintor,
            pildora.center(),
            Align2::CENTER_CENTER,
            pista,
            12.0,
            PILDORA,
            150.0,
        );
    }
    // El buscador tiene siempre el foco, pero solo se ve al escribir.
    let sitio = Rect::from_center_size(barra.center(), vec2(240.0, 24.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(sitio), |ui| {
        if app.texto.is_empty() {
            ui.set_opacity(0.0);
        }
        let caja = ui.add(
            egui::TextEdit::singleline(&mut app.texto)
                .id(buscador)
                .frame(egui::Frame::NONE)
                .font(FontId::proportional(16.0))
                .text_color(TEXTO)
                .align(Align2::CENTER_CENTER)
                .desired_width(240.0),
        );
        if app.editando.is_none() {
            caja.request_focus();
        }
        if caja.changed() {
            app.filtrar(None);
            ctx.request_repaint();
        }
    });
    if !app.texto.is_empty() {
        pintor.hline(
            sitio.x_range(),
            sitio.bottom() + 2.0,
            Stroke::new(1.0, ACENTO),
        );
    }

    let rueda = Rect::from_center_size(
        pos2(barra.right() - 22.0, barra.center().y),
        vec2(28.0, 28.0),
    );
    let guia = app.datos.etiquetas.guia && !app.ajustes;
    if guia {
        // Halo que late hasta que se entra en ajustes por primera vez.
        let t = ui.input(|i| i.time) as f32;
        let latido = 0.5 + 0.5 * (t * std::f32::consts::PI / 0.9).sin();
        for (radio, fuerza) in [(24.0, 25.0), (19.0, 40.0), (14.0, 70.0)] {
            let alfa = (fuerza * (0.25 + 0.75 * latido)) as u8;
            pintor.circle_filled(
                rueda.center(),
                radio * (0.8 + 0.35 * latido),
                Color32::from_rgba_unmultiplied(0x60, 0xA5, 0xFA, alfa),
            );
        }
        texto(
            &pintor,
            rueda.left_center() - vec2(10.0, 0.0),
            Align2::RIGHT_CENTER,
            app.t.crea_aqui,
            12.5,
            Color32::from_rgb(0x8C, 0xC2, 0xFF),
            220.0,
        );
        ctx.request_repaint_after(Duration::from_millis(33));
    }
    let resp = ui.interact(rueda, Id::unique("rueda"), Sense::click());
    if resp.hovered() {
        pintor.rect_filled(rueda, CornerRadius::same(8), Color32::from_white_alpha(31));
    }
    let tinta = if app.ajustes {
        ACENTO
    } else if guia {
        Color32::WHITE
    } else {
        SECUNDARIO
    };
    pintor.text(
        rueda.center(),
        Align2::CENTER_CENTER,
        "\u{E713}",
        FontId::new(16.0, FontFamily::Name("iconos".into())),
        tinta,
    );
    if resp.on_hover_text(app.t.ajustes).clicked() {
        app.alternar_ajustes();
        ctx.request_repaint();
    }
}
