//! Todo lo que se pinta, en la vista normal y en ajustes.

mod ajustes;
mod barra;
mod grupos;
mod medidas;
mod paleta;
mod piezas;
mod teclado;
mod tema;

pub use medidas::Medidas;
pub use tema::{Tema, usar};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Id, Pos2, Rect, Sense, Stroke, StrokeKind,
    ViewportCommand, pos2, vec2,
};

use crate::App;
use piezas::*;
use tema::tema;

/// Lo que se ha pedido con el ratón: se aplica al acabar de pintar.
pub(super) enum Accion {
    Abrir(usize, usize),
    Elegir(usize, usize),
    Arrastrar(String),
    Soltar(String, Option<String>),
    Oculto(String),
    Editar(String),
    FinNombre(bool),
    Color(String, Pos2),
    Borrar(Option<String>),
}

pub fn pintar(app: &mut App, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let buscador = Id::unique("buscador");

    let fundido = (app.desde.elapsed().as_secs_f32() / FUNDIDO).min(1.0);
    if fundido < 1.0 {
        ui.multiply_opacity(fundido);
        ctx.request_repaint();
    }

    teclado::teclado(app, &ctx, buscador);
    if !app.visible {
        return;
    }

    let alto = app.medidas.alto_de(&app.grupos).min(app.medidas.lista);
    let marco = Rect::from_min_size(
        ui.max_rect().min + vec2(MARGEN, MARGEN),
        vec2(
            app.medidas.ancho - 2.0 * MARGEN,
            FIJO + app.medidas.extra() + alto,
        ),
    );
    let pintor = ui.painter().clone();
    let esquinas = CornerRadius::same(14);
    let sombra = egui::Shadow {
        offset: [0, 0],
        blur: 22,
        spread: 2,
        color: Color32::from_black_alpha(tema().sombra),
    };
    pintor.add(sombra.as_shape(marco, esquinas));
    pintor.rect(
        marco,
        esquinas,
        tema().fondo,
        Stroke::new(1.0, tema().borde),
        StrokeKind::Inside,
    );

    // El fondo se registra antes que lo demás: así solo arrastra desde los huecos.
    let fondo = ui.interact(marco, ui.scope_id().with("fondo"), Sense::click_and_drag());
    if fondo.double_clicked() {
        app.recentrar();
    } else if fondo.drag_started_by(egui::PointerButton::Primary) {
        app.movida = true;
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    // La parte transparente de la ventana cuenta como «fuera».
    let fuera = ctx.input(|i| {
        i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !marco.contains(p))
    });
    if fuera {
        app.ocultar(&ctx);
        return;
    }

    let barra = Rect::from_min_size(marco.min, vec2(marco.width(), BARRA));
    barra::barra_superior(app, ui, barra, buscador);
    pintor.hline(
        marco.x_range(),
        barra.bottom(),
        Stroke::new(1.0, tema().raya),
    );

    let mut arriba = barra.bottom() + 1.0;
    if app.ajustes {
        ajustes::botones(
            app,
            ui,
            Rect::from_min_size(pos2(marco.left(), arriba), vec2(marco.width(), BOTONES)),
        );
        arriba += BOTONES;
    }

    let lista = Rect::from_min_size(
        pos2(marco.left() + 8.0, arriba + 7.0),
        vec2(app.medidas.interior(), alto),
    );
    if app.grupos.is_empty() {
        let aviso = if app.proyectos.is_empty() {
            app.t.sin_proyectos
        } else {
            app.t.nada_coincide
        };
        texto(
            &pintor,
            lista.center(),
            Align2::CENTER_CENTER,
            aviso,
            14.0,
            tema().secundario,
            lista.width(),
        );
    }
    let mut acciones = Vec::new();
    ui.scope_builder(egui::UiBuilder::new().max_rect(lista), |ui| {
        egui::ScrollArea::vertical()
            .max_height(alto)
            .auto_shrink(false)
            .show(ui, |ui| grupos::grupos(app, ui, &mut acciones))
    });

    if app.ajustes {
        ajustes::pie(app, &pintor, marco);
    }
    grupos::arrastre(app, &ctx, ui);
    paleta::pintar(app, ui, marco);
    if app.ajustes {
        ajustes::preferencias(app, ui, marco);
    }

    for accion in acciones {
        match accion {
            Accion::Abrir(g, i) => {
                app.elegido = (g, i);
                app.abrir(&ctx);
            }
            Accion::Elegir(g, i) => app.elegido = (g, i),
            Accion::Arrastrar(rel) => app.arrastrando = Some(rel),
            Accion::Soltar(rel, id) => app.etiquetar(&rel, id.as_deref()),
            Accion::Oculto(rel) => app.alternar_oculto(&rel),
            Accion::Editar(id) => app.editar_nombre(&id),
            Accion::FinNombre(guardar) => app.terminar_nombre(guardar),
            Accion::Color(id, donde) => {
                app.eligiendo = (app.eligiendo.as_ref() != Some(&id)).then_some(id);
                ui.data_mut(|d| d.insert_temp(paleta::ancla(), donde));
            }
            Accion::Borrar(id) => app.borrar(id.as_deref()),
        }
        ctx.request_repaint();
    }
}
