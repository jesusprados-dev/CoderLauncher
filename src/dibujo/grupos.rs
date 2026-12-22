//! Los grupos y sus tarjetas, y el arrastre de un proyecto a otra etiqueta.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Key, Rect, Sense, Stroke, StrokeKind, pos2,
    vec2,
};

use super::Accion;
use super::medidas::Forma;
use super::piezas::*;
use super::tema::tema;
use crate::App;

/// Pinta los grupos y apunta lo que se ha pedido con el ratón.
pub(super) fn grupos(app: &mut App, ui: &mut egui::Ui, acciones: &mut Vec<Accion>) {
    let zonas = app.medidas.zonas(&app.grupos);
    let total = zonas.iter().fold(0.0, |m: f32, r| m.max(r.bottom()));
    let (todo, _) = ui.allocate_exact_size(vec2(app.medidas.interior(), total), Sense::hover());
    let pintor = ui.painter().clone();
    let puntero = ui.input(|i| i.pointer.interact_pos());

    for (g, (grupo, zona)) in app.grupos.iter().zip(zonas).enumerate() {
        let zona = zona.translate(todo.min.to_vec2());
        if let Some(rel) = &app.arrastrando
            && puntero.is_some_and(|p| zona.contains(p))
        {
            pintor.rect(
                zona.shrink(1.0),
                CornerRadius::same(10),
                tema().destino,
                Stroke::new(1.0, tema().acento),
                StrokeKind::Inside,
            );
            if !ui.input(|i| i.pointer.primary_down()) {
                acciones.push(Accion::Soltar(rel.clone(), grupo.id.clone()));
            }
        }
        let dentro = zona.shrink(ZONA);
        let punto = Rect::from_min_size(dentro.min + vec2(4.0, 9.0), vec2(9.0, 9.0));
        pintor.rect_filled(punto, CornerRadius::same(3), color(&grupo.color));
        let ancho = match app.medidas.forma {
            Forma::Filas => CABECERA_FILA - 8.0,
            _ => dentro.width(),
        };
        let y = punto.center().y;
        let inicio = punto.right() + 7.0;
        let mut fin = dentro.left() + ancho;

        if app.ajustes {
            // × (y «¿Borrar?») y el color, pegados a la derecha de la cabecera.
            let hay_etiquetas = !app.datos.etiquetas.etiquetas.is_empty();
            let pedida = app.por_borrar.as_ref() == Some(&grupo.id);
            if grupo.id.is_some() || hay_etiquetas {
                let rotulo = match (&grupo.id, pedida) {
                    (None, true) => app.t.muevelos,
                    (Some(_), true) => app.t.borrar,
                    _ => "×",
                };
                let (resp, x) = boton(
                    ui,
                    ui.scope_id().with(("borrar", g)),
                    pos2(fin, y),
                    rotulo,
                    tema().boton,
                    Color32::TRANSPARENT,
                    Color32::TRANSPARENT,
                );
                fin = x;
                if resp.clicked() {
                    acciones.push(Accion::Borrar(grupo.id.clone()));
                }
            }
            if let Some(id) = &grupo.id {
                // Un círculo grande, y el cuadrado de la izquierda, abren la paleta.
                let circulo = Rect::from_center_size(pos2(fin - 11.0, y), vec2(22.0, 22.0));
                let resp = ui.interact(circulo, ui.scope_id().with(("color", g)), Sense::click());
                let marca = ui.interact(
                    punto.expand(6.0),
                    ui.scope_id().with(("marca", g)),
                    Sense::click(),
                );
                if resp.hovered() {
                    pintor.circle_filled(circulo.center(), 11.0, Color32::from_white_alpha(31));
                }
                pintor.circle_filled(circulo.center(), 6.5, color(&grupo.color));
                pintor.circle_stroke(circulo.center(), 8.5, Stroke::new(1.0, tema().boton));
                fin = circulo.left();
                let resp = resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(app.t.elegir_color);
                if resp.clicked()
                    || marca
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                {
                    acciones.push(Accion::Color(id.clone(), circulo.center_bottom()));
                }
            }
        }

        // Una línea del color de la etiqueta bajo la cabecera.
        let linea = dentro.top() + CABECERA - 4.0;
        pintor.hline(
            dentro.left() + 4.0..=dentro.left() + ancho - 4.0,
            if app.medidas.forma == Forma::Filas {
                y + 14.0
            } else {
                linea
            },
            Stroke::new(1.0, color(&grupo.color).gamma_multiply(0.45)),
        );

        let sitio = Rect::from_min_max(pos2(inicio, y - 10.0), pos2(fin - 4.0, y + 10.0));
        match (&mut app.editando, &grupo.id) {
            (Some(edicion), Some(id)) if edicion.id == *id => {
                let caja = Id::unique(("nombre", id));
                let salida = ui.scope_builder(egui::UiBuilder::new().max_rect(sitio), |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut edicion.texto)
                            .id(caja)
                            .frame(egui::Frame::NONE)
                            .char_limit(30)
                            .font(FontId::proportional(12.5))
                            .text_color(color(&grupo.color))
                            .desired_width(sitio.width()),
                    )
                });
                let resp = salida.inner;
                pintor.hline(
                    sitio.x_range(),
                    sitio.bottom(),
                    Stroke::new(1.0, tema().borde_encima),
                );
                if edicion.pedir {
                    edicion.pedir = false;
                    resp.request_focus();
                    let mut estado =
                        egui::text_edit::TextEditState::load(ui.ctx(), caja).unwrap_or_default();
                    let todo = egui::text::CCursorRange::two(
                        egui::text::CCursor::new(0),
                        egui::text::CCursor::new(edicion.texto.chars().count()),
                    );
                    estado.cursor.set_char_range(Some(todo));
                    estado.store(ui.ctx(), caja);
                    ui.ctx().request_repaint();
                } else if resp.lost_focus() {
                    let deshacer = ui.input(|i| i.key_pressed(Key::Escape));
                    acciones.push(Accion::FinNombre(!deshacer));
                }
            }
            _ => {
                let usado = texto(
                    &pintor,
                    pos2(inicio, y),
                    Align2::LEFT_CENTER,
                    &grupo.nombre,
                    12.5,
                    tema().texto,
                    sitio.width(),
                );
                texto(
                    &pintor,
                    pos2(inicio + usado + 7.0, y),
                    Align2::LEFT_CENTER,
                    &grupo.fichas.len().to_string(),
                    11.0,
                    tema().secundario,
                    (sitio.width() - usado - 7.0).max(0.0),
                );
                if app.ajustes
                    && let Some(id) = &grupo.id
                {
                    let resp =
                        ui.interact(sitio, ui.scope_id().with(("titulo", g)), Sense::click());
                    if resp.on_hover_cursor(egui::CursorIcon::Text).clicked() {
                        acciones.push(Accion::Editar(id.clone()));
                    }
                }
            }
        }

        for (i, ficha) in grupo.fichas.iter().enumerate() {
            let r = app.medidas.tarjeta(zona, i);
            let rel = &ficha.proyecto.relativa;
            let sentido = if app.ajustes {
                Sense::click_and_drag()
            } else {
                Sense::click()
            };
            let resp = ui.interact(r, ui.scope_id().with((g, i)), sentido);
            let elegida = app.elegido == (g, i);
            resp.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::Button,
                    true,
                    elegida,
                    &ficha.proyecto.nombre,
                )
            });
            let t = tema();
            // Un oculto no se rellena: se distingue sin perder legibilidad.
            let reposo = if ficha.oculto {
                (t.fondo, t.raya)
            } else if t.claro {
                (t.tarjeta, t.raya)
            } else {
                (t.tarjeta, t.tarjeta)
            };
            let id = ui.scope_id().with((g, i, "luz"));
            let encima = ui.ctx().animate_bool_with_time(id, resp.hovered(), SUAVE);
            let (relleno, borde) = if elegida {
                (t.elegida, t.acento)
            } else {
                (
                    reposo.0.lerp_to_gamma(t.tarjeta_encima, encima),
                    reposo.1.lerp_to_gamma(t.borde_encima, encima),
                )
            };
            pintor.rect(
                r,
                CornerRadius::same(8),
                relleno,
                Stroke::new(1.0, borde),
                StrokeKind::Inside,
            );
            let (tinta, menor) = if ficha.oculto {
                (t.secundario, t.pildora)
            } else {
                (t.texto, t.secundario)
            };

            let mut derecha = r.right() - 10.0;
            if app.ajustes {
                let rotulo = if ficha.oculto {
                    app.t.mostrar
                } else {
                    app.t.ocultar
                };
                let (b, x) = boton(
                    ui,
                    ui.scope_id().with(("ojo", g, i)),
                    pos2(r.right() - 5.0, r.center().y),
                    rotulo,
                    tema().boton,
                    Color32::TRANSPARENT,
                    Color32::TRANSPARENT,
                );
                if b.clicked() {
                    acciones.push(Accion::Oculto(rel.clone()));
                }
                derecha = x - 5.0;
            }
            let mut libre = derecha - r.left() - 10.0;
            if !ficha.detalle.is_empty() {
                let usado = texto(
                    &pintor,
                    pos2(derecha, r.center().y),
                    Align2::RIGHT_CENTER,
                    &ficha.detalle,
                    11.0,
                    menor,
                    110.0_f32.min(libre * 0.4),
                );
                libre -= usado + 8.0;
            }
            texto(
                &pintor,
                r.left_center() + vec2(10.0, 0.0),
                Align2::LEFT_CENTER,
                &ficha.proyecto.nombre,
                13.5,
                tinta,
                libre,
            );

            if elegida && app.seguir {
                ui.scroll_to_rect(r, None);
            }
            if app.ajustes && resp.drag_started_by(egui::PointerButton::Primary) {
                acciones.push(Accion::Arrastrar(rel.clone()));
                acciones.push(Accion::Elegir(g, i));
            }
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            if resp.clicked() {
                acciones.push(if app.ajustes {
                    Accion::Elegir(g, i)
                } else {
                    Accion::Abrir(g, i)
                });
            }
            if app.arrastrando.is_none() {
                resp.on_hover_text(rel);
            }
        }
    }
    app.seguir = false;
}

/// Mientras se arrastra un proyecto, su nombre va con el ratón; al soltar cambia de etiqueta.
pub(super) fn arrastre(app: &mut App, ctx: &egui::Context, ui: &egui::Ui) {
    let Some(rel) = app.arrastrando.clone() else {
        return;
    };
    let (puntero, suelto) = ctx.input(|i| (i.pointer.interact_pos(), !i.pointer.primary_down()));
    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    let Some(p) = puntero else {
        app.arrastrando = None;
        return;
    };
    if !suelto {
        let nombre = rel.rsplit('\\').next().unwrap_or(&rel);
        let caja = Rect::from_min_size(
            p + vec2(12.0, 6.0),
            vec2(ancho_de(ui.painter(), nombre, 13.0) + 20.0, 28.0),
        );
        ui.painter().rect(
            caja,
            CornerRadius::same(8),
            tema().elegida,
            Stroke::new(1.0, tema().acento),
            StrokeKind::Inside,
        );
        texto(
            ui.painter(),
            caja.center(),
            Align2::CENTER_CENTER,
            nombre,
            13.0,
            tema().texto,
            caja.width(),
        );
        ctx.request_repaint();
        return;
    }
    app.arrastrando = None;
}
