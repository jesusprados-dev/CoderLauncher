//! Colores, medidas fijas y las piezas que se repiten: texto y botón.

use super::tema::tema;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, pos2,
    vec2,
};

pub(super) const MARGEN: f32 = 24.0;
pub(super) const BARRA: f32 = 44.0;
/// Barra, separador y el aire de encima y debajo de los grupos.
pub(super) const FIJO: f32 = BARRA + 1.0 + 14.0;
/// La fila de botones y el pie, que solo salen en ajustes.
pub(super) const BOTONES: f32 = 34.0;
pub(super) const PIE: f32 = 34.0;
pub(super) const CABECERA: f32 = 32.0;
pub(super) const TARJETA_ALTO: f32 = 36.0;
pub(super) const PASO: f32 = TARJETA_ALTO + 3.0;
/// Margen y relleno de cada grupo, a cada lado.
pub(super) const ZONA: f32 = 9.0;
pub(super) const CABECERA_FILA: f32 = 168.0;
pub(super) const ANCHO_EN_FILA: f32 = 196.0;
/// Fundido al aparecer.
pub(super) const FUNDIDO: f32 = 0.09;
/// Lo que tarda en cambiar de color algo al pasar el ratón.
pub(super) const SUAVE: f32 = 0.12;

pub(super) fn color(texto: &str) -> Color32 {
    Color32::from_hex(texto).unwrap_or(tema().pildora)
}

/// Texto en una línea, recortado con «…». Devuelve el ancho que ocupa.
pub(super) fn texto(
    pintor: &egui::Painter,
    en: Pos2,
    ancla: Align2,
    contenido: &str,
    tamano: f32,
    tinta: Color32,
    maximo: f32,
) -> f32 {
    let mut trabajo = egui::text::LayoutJob::simple_singleline(
        contenido.to_owned(),
        FontId::proportional(tamano),
        tinta,
    );
    trabajo.wrap = egui::text::TextWrapping::truncate_at_width(maximo);
    let galera = pintor.layout_job(trabajo);
    let caja = ancla.anchor_size(en, galera.size());
    pintor.galley(caja.min, galera, tinta);
    caja.width()
}

pub(super) fn ancho_de(pintor: &egui::Painter, contenido: &str, tamano: f32) -> f32 {
    let fuente = FontId::proportional(tamano);
    pintor
        .layout_no_wrap(contenido.to_owned(), fuente, tema().texto)
        .size()
        .x
}

/// Botón pequeño pegado por la derecha a `derecha`. Devuelve su respuesta y su borde izquierdo.
#[allow(clippy::too_many_arguments)]
pub(super) fn boton(
    ui: &mut egui::Ui,
    id: Id,
    derecha: Pos2,
    contenido: &str,
    tinta: Color32,
    relleno: Color32,
    borde: Color32,
) -> (egui::Response, f32) {
    let ancho = ancho_de(ui.painter(), contenido, 12.0) + 16.0;
    let r = Rect::from_min_size(derecha - vec2(ancho, 11.0), vec2(ancho, 22.0));
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, contenido));
    let encima = ui.ctx().animate_bool_with_time(id, resp.hovered(), SUAVE);
    let velado = relleno.blend(tema().texto.gamma_multiply(0.1));
    let fondo = relleno.lerp_to_gamma(velado, encima);
    ui.painter().rect(
        r,
        CornerRadius::same(6),
        fondo,
        Stroke::new(1.0, borde),
        StrokeKind::Inside,
    );
    texto(
        ui.painter(),
        r.center(),
        Align2::CENTER_CENTER,
        contenido,
        12.0,
        tinta,
        ancho,
    );
    (
        resp.on_hover_cursor(egui::CursorIcon::PointingHand),
        r.left(),
    )
}

/// Interruptor de encendido y apagado.
pub(super) fn interruptor(
    ui: &mut egui::Ui,
    id: Id,
    r: Rect,
    activo: bool,
    nombre: &str,
) -> egui::Response {
    let t = tema();
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, activo, nombre));
    let paso = ui.ctx().animate_bool_with_time(id, activo, SUAVE);
    let radio = r.height() / 2.0;
    let pista = t.borde_encima.lerp_to_gamma(t.acento, paso);
    ui.painter()
        .rect_filled(r, CornerRadius::same(radio as u8), pista);
    let x = egui::lerp(r.left() + radio..=r.right() - radio, paso);
    ui.painter()
        .circle_filled(pos2(x, r.center().y), radio - 3.0, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Un panel por encima de todo. `true` si se ha pulsado fuera de él.
pub(super) fn flotante(
    ui: &egui::Ui,
    id: Id,
    caja: Rect,
    contenido: impl FnOnce(&mut egui::Ui),
) -> bool {
    let t = tema();
    egui::Area::new(id)
        .order(egui::Order::Foreground)
        .fixed_pos(caja.min)
        .show(ui.ctx(), |ui| {
            ui.allocate_rect(caja, Sense::click());
            ui.painter().rect(
                caja,
                CornerRadius::same(10),
                t.tarjeta,
                Stroke::new(1.0, t.borde_encima),
                StrokeKind::Inside,
            );
            contenido(ui);
        });
    ui.input(|i| {
        i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !caja.contains(p))
    })
}
