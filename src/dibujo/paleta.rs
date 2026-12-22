//! La paleta que se abre sobre la cabecera de una etiqueta: colores fijos y,
//! debajo, una franja para elegir cualquiera.

use coderlauncher::vista::PALETA;
use eframe::egui::{
    self, Color32, CornerRadius, Id, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2,
};

use super::piezas::flotante;
use super::tema::tema;
use crate::App;

/// Otros ocho, además de los que se dan solos.
const MAS: [&str; 8] = [
    "#EF4444", "#FB923C", "#FACC15", "#14B8A6", "#3B82F6", "#818CF8", "#EC4899", "#9CA3AF",
];
const CASILLA: f32 = 24.0;
const FRANJA: f32 = 56.0;
/// Divisiones de la franja: los colores se funden entre un punto y el siguiente.
const TRAMOS: (u32, u32) = (24, 4);

/// Bajo qué punto se abre.
pub fn ancla() -> Id {
    Id::unique("ancla-paleta")
}

/// Color de la franja: el matiz va de izquierda a derecha; arriba claro, abajo intenso.
fn en_franja(x: f32, y: f32) -> Color32 {
    let hsva = egui::ecolor::Hsva::new(
        x.clamp(0.0, 0.999),
        0.3 + 0.6 * y.clamp(0.0, 1.0),
        0.95,
        1.0,
    );
    Color32::from(hsva)
}

fn hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

fn degradado(franja: Rect) -> egui::Mesh {
    let (columnas, filas) = TRAMOS;
    let mut malla = egui::Mesh::default();
    for j in 0..=filas {
        for i in 0..=columnas {
            let (x, y) = (i as f32 / columnas as f32, j as f32 / filas as f32);
            let punto = franja.min + vec2(x * franja.width(), y * franja.height());
            malla.colored_vertex(punto, en_franja(x, y));
        }
    }
    for j in 0..filas {
        for i in 0..columnas {
            let a = j * (columnas + 1) + i;
            let b = a + columnas + 1;
            malla.add_triangle(a, a + 1, b);
            malla.add_triangle(a + 1, b + 1, b);
        }
    }
    malla
}

pub fn pintar(app: &mut App, ui: &egui::Ui, marco: Rect) {
    let Some(id) = app.eligiendo.clone() else {
        return;
    };
    let actual = app
        .datos
        .etiquetas
        .etiquetas
        .iter()
        .find(|t| t.id == id)
        .map(|t| t.color.clone());
    let Some(actual) = actual else {
        app.eligiendo = None;
        return;
    };
    let debajo: Pos2 = ui.data(|d| d.get_temp(ancla())).unwrap_or(marco.center());
    let tamano = vec2(8.0 * CASILLA + 16.0, 2.0 * CASILLA + FRANJA + 24.0);
    // Sin salirse de la ventana: fuera de ella no se vería.
    let x = (debajo.x - tamano.x + 20.0)
        .min(marco.right() - tamano.x - 8.0)
        .max(marco.left() + 8.0);
    let y = (debajo.y + 4.0)
        .min(marco.bottom() - tamano.y - 8.0)
        .max(marco.top() + 8.0);
    let caja = Rect::from_min_size(pos2(x, y), tamano);

    let mut elegido: Option<(String, bool)> = None;
    let fuera = flotante(ui, Id::unique("paleta"), caja, |ui| {
        let inicio = caja.min + vec2(8.0, 8.0);
        for (i, color) in PALETA.iter().chain(&MAS).enumerate() {
            let esquina = inicio + vec2((i % 8) as f32, (i / 8) as f32) * CASILLA;
            let r = Rect::from_min_size(esquina, vec2(CASILLA, CASILLA));
            let resp = ui
                .interact(r, ui.scope_id().with(i), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, *color));
            let tinta = Color32::from_hex(color).unwrap_or(Color32::GRAY);
            let radio = if resp.hovered() { 9.5 } else { 8.0 };
            ui.painter().circle_filled(r.center(), radio, tinta);
            if actual == *color {
                ui.painter()
                    .circle_stroke(r.center(), 11.0, Stroke::new(1.5, tema().texto));
            }
            if resp.clicked() {
                elegido = Some(((*color).to_owned(), true));
            }
        }

        let franja = Rect::from_min_size(
            inicio + vec2(2.0, 2.0 * CASILLA + 8.0),
            vec2(8.0 * CASILLA - 4.0, FRANJA),
        );
        ui.painter().add(egui::Shape::mesh(degradado(franja)));
        ui.painter().rect_stroke(
            franja,
            CornerRadius::same(2),
            Stroke::new(1.0, tema().borde),
            StrokeKind::Outside,
        );
        let resp = ui
            .interact(
                franja,
                ui.scope_id().with("franja"),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(egui::CursorIcon::Crosshair);
        if let Some(p) = resp.interact_pointer_pos() {
            let color = en_franja(
                (p.x - franja.left()) / franja.width(),
                (p.y - franja.top()) / franja.height(),
            );
            // Al soltar se guarda.
            elegido = Some((hex(color), resp.clicked() || resp.drag_stopped()));
        }
    });

    if let Some((color, guardar)) = elegido {
        app.poner_color(&id, &color, guardar);
        ui.ctx().request_repaint();
    }
    // Un clic fuera la cierra.
    if fuera {
        app.eligiendo = None;
        ui.ctx().request_repaint();
    }
}
