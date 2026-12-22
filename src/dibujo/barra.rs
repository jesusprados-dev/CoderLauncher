//! La barra de arriba: píldora o buscador, y la rueda.

use std::time::Duration;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Id, Rect, Sense, Stroke, pos2, vec2,
};

use super::ajustes;
use super::piezas::*;
use super::tema::tema;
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
        pintor.rect_filled(pildora, CornerRadius::same(11), tema().tarjeta);
        texto(
            &pintor,
            pildora.center(),
            Align2::CENTER_CENTER,
            pista,
            12.0,
            tema().pildora,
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
                .text_color(tema().texto)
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
            Stroke::new(1.0, tema().acento),
        );
    }

    if app.ajustes {
        let t = tema();
        let ancho = ancho_de(&pintor, app.t.preferencias, 12.0) + 16.0;
        let derecha = pos2(barra.left() + 12.0 + ancho, barra.center().y);
        let (resp, _) = boton(
            ui,
            Id::unique("abrir-preferencias"),
            derecha,
            app.t.preferencias,
            t.texto,
            if app.preferencias {
                t.elegida
            } else {
                Color32::TRANSPARENT
            },
            t.borde_encima,
        );
        ui.data_mut(|d| d.insert_temp(ajustes::sitio_del_boton(), resp.rect));
        if resp.clicked() {
            app.preferencias = !app.preferencias;
            app.capturando = false;
            app.eligiendo = None;
            ctx.request_repaint();
        }
    }

    let rueda = Rect::from_center_size(
        pos2(barra.right() - 22.0, barra.center().y),
        vec2(28.0, 28.0),
    );
    let guia = app.datos.etiquetas.guia && !app.ajustes;
    if guia {
        // Halo que late hasta que se entra en ajustes por primera vez.
        let t = ui.input(|i| i.time) as f32;
        let acento = tema().acento;
        let latido = 0.5 + 0.5 * (t * std::f32::consts::PI / 0.9).sin();
        for (radio, fuerza) in [(24.0, 25.0), (19.0, 40.0), (14.0, 70.0)] {
            let alfa = (fuerza * (0.25 + 0.75 * latido)) as u8;
            pintor.circle_filled(
                rueda.center(),
                radio * (0.8 + 0.35 * latido),
                Color32::from_rgba_unmultiplied(acento.r(), acento.g(), acento.b(), alfa),
            );
        }
        texto(
            &pintor,
            rueda.left_center() - vec2(10.0, 0.0),
            Align2::RIGHT_CENTER,
            app.t.crea_aqui,
            12.5,
            acento,
            220.0,
        );
        ctx.request_repaint_after(Duration::from_millis(33));
    }
    let resp = ui.interact(rueda, Id::unique("rueda"), Sense::click());
    if resp.hovered() {
        pintor.rect_filled(
            rueda,
            CornerRadius::same(8),
            tema().texto.gamma_multiply(0.1),
        );
    }
    let tinta = if app.ajustes {
        tema().acento
    } else if guia {
        tema().texto
    } else {
        tema().secundario
    };
    pintor.text(
        rueda.center(),
        Align2::CENTER_CENTER,
        "\u{E713}",
        FontId::new(16.0, FontFamily::Name("iconos".into())),
        tinta,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, app.t.ajustes));
    if resp.on_hover_text(app.t.ajustes).clicked() {
        app.alternar_ajustes();
        ctx.request_repaint();
    }
}
