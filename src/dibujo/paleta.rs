//! La paleta que se abre sobre la cabecera de una etiqueta: colores fijos y,
//! debajo, una franja para elegir cualquiera.

use coderlauncher::vista::PALETA;
use eframe::egui::{
    self, Color32, CornerRadius, Id, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2,
};

use crate::App;

/// Otros ocho, además de los que se dan solos.
const MAS: [&str; 8] = [
    "#EF4444", "#FB923C", "#FACC15", "#14B8A6", "#3B82F6", "#818CF8", "#EC4899", "#E5E7EB",
];
const CASILLA: f32 = 24.0;
const FRANJA: f32 = 56.0;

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
    egui::Area::new(Id::unique("paleta"))
        .order(egui::Order::Foreground)
        .fixed_pos(caja.min)
        .show(ui.ctx(), |ui| {
            ui.allocate_rect(caja, Sense::click());
            let pintor = ui.painter();
            pintor.rect(
                caja,
                CornerRadius::same(10),
                Color32::from_rgb(0x20, 0x25, 0x33),
                Stroke::new(1.0, Color32::from_rgb(0x3A, 0x41, 0x57)),
                StrokeKind::Inside,
            );
            let inicio = caja.min + vec2(8.0, 8.0);
            for (i, color) in PALETA.iter().chain(&MAS).enumerate() {
                let esquina = inicio + vec2((i % 8) as f32, (i / 8) as f32) * CASILLA;
                let r = Rect::from_min_size(esquina, vec2(CASILLA, CASILLA));
                let resp = ui
                    .interact(r, ui.scope_id().with(i), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                let tinta = Color32::from_hex(color).unwrap_or(Color32::GRAY);
                let radio = if resp.hovered() { 9.5 } else { 8.0 };
                ui.painter().circle_filled(r.center(), radio, tinta);
                if actual == *color {
                    ui.painter()
                        .circle_stroke(r.center(), 11.0, Stroke::new(1.5, Color32::WHITE));
                }
                if resp.clicked() {
                    elegido = Some(((*color).to_owned(), true));
                }
            }

            let franja = Rect::from_min_size(
                inicio + vec2(2.0, 2.0 * CASILLA + 8.0),
                vec2(8.0 * CASILLA - 4.0, FRANJA),
            );
            let (columnas, filas) = (48, 8);
            let paso = vec2(
                franja.width() / columnas as f32,
                franja.height() / filas as f32,
            );
            for i in 0..columnas {
                for j in 0..filas {
                    let r = Rect::from_min_size(
                        franja.min + vec2(i as f32 * paso.x, j as f32 * paso.y),
                        paso + vec2(0.5, 0.5),
                    );
                    let color = en_franja(
                        (i as f32 + 0.5) / columnas as f32,
                        (j as f32 + 0.5) / filas as f32,
                    );
                    ui.painter().rect_filled(r, CornerRadius::ZERO, color);
                }
            }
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
    // Un clic fuera la cierra (el que la abre no cuenta).
    let fuera = ui.input(|i| {
        i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !caja.contains(p))
    });
    if fuera {
        app.eligiendo = None;
        ui.ctx().request_repaint();
    }
}
