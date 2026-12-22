//! Colores, medidas fijas y las piezas que se repiten: texto y botón.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, vec2,
};

pub(super) const FONDO: Color32 = Color32::from_rgb(0x16, 0x19, 0x22);
pub(super) const BORDE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x45);
pub(super) const RAYA: Color32 = Color32::from_rgb(0x26, 0x2B, 0x3A);
pub(super) const TARJETA: Color32 = Color32::from_rgb(0x1C, 0x20, 0x2D);
pub(super) const TARJETA_ENCIMA: Color32 = Color32::from_rgb(0x25, 0x2A, 0x3B);
pub(super) const BORDE_ENCIMA: Color32 = Color32::from_rgb(0x3A, 0x41, 0x57);
pub(super) const TARJETA_ELEGIDA: Color32 = Color32::from_rgb(0x2A, 0x34, 0x50);
pub(super) const DESTINO: Color32 = Color32::from_rgb(0x1C, 0x22, 0x34);
pub(super) const ACENTO: Color32 = Color32::from_rgb(0x60, 0xA5, 0xFA);
pub(super) const TEXTO: Color32 = Color32::from_rgb(0xED, 0xEF, 0xF5);
pub(super) const SECUNDARIO: Color32 = Color32::from_rgb(0x92, 0x9A, 0xB0);
pub(super) const PILDORA: Color32 = Color32::from_rgb(0x8B, 0x93, 0xA7);
pub(super) const BOTON: Color32 = Color32::from_rgb(0xAA, 0xB2, 0xC6);

pub(super) const MARGEN: f32 = 24.0;
pub(super) const BARRA: f32 = 44.0;
/// Barra, separador y el aire de encima y debajo de los grupos.
pub(super) const FIJO: f32 = BARRA + 1.0 + 14.0;
/// La fila de botones y el pie, que solo salen en ajustes.
pub(super) const BOTONES: f32 = 34.0;
pub(super) const PIE: f32 = 66.0;
pub(super) const CABECERA: f32 = 32.0;
pub(super) const TARJETA_ALTO: f32 = 36.0;
pub(super) const PASO: f32 = TARJETA_ALTO + 3.0;
/// Margen y relleno de cada grupo, a cada lado.
pub(super) const ZONA: f32 = 4.0;
pub(super) const CABECERA_FILA: f32 = 168.0;
pub(super) const ANCHO_EN_FILA: f32 = 196.0;
/// Fundido al aparecer.
pub(super) const FUNDIDO: f32 = 0.09;

pub(super) fn color(texto: &str) -> Color32 {
    Color32::from_hex(texto).unwrap_or(PILDORA)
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
        .layout_no_wrap(contenido.to_owned(), fuente, TEXTO)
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
    let fondo = if resp.hovered() {
        relleno.blend(Color32::from_white_alpha(31))
    } else {
        relleno
    };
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
