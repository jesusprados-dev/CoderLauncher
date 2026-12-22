//! Colores de la ventana: claro u oscuro, con el acento de Windows.

use std::cell::Cell;

use eframe::egui::Color32;

#[derive(Clone, Copy)]
pub struct Tema {
    pub claro: bool,
    pub fondo: Color32,
    pub borde: Color32,
    pub raya: Color32,
    pub tarjeta: Color32,
    pub tarjeta_encima: Color32,
    pub borde_encima: Color32,
    pub elegida: Color32,
    pub destino: Color32,
    pub acento: Color32,
    pub texto: Color32,
    pub secundario: Color32,
    pub pildora: Color32,
    pub boton: Color32,
    pub sombra: u8,
}

const AZUL: Color32 = Color32::from_rgb(0x60, 0xA5, 0xFA);

const fn gris(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

const OSCURO: Tema = Tema {
    claro: false,
    fondo: gris(0x161922),
    borde: gris(0x2E3345),
    raya: gris(0x262B3A),
    tarjeta: gris(0x1C202D),
    tarjeta_encima: gris(0x252A3B),
    borde_encima: gris(0x3A4157),
    elegida: gris(0x2A3450),
    destino: gris(0x1C2234),
    acento: AZUL,
    texto: gris(0xEDEFF5),
    secundario: gris(0x929AB0),
    pildora: gris(0x8B93A7),
    boton: gris(0xAAB2C6),
    sombra: 165,
};

const CLARO: Tema = Tema {
    claro: true,
    fondo: gris(0xF5F6FA),
    borde: gris(0xD3D7E2),
    raya: gris(0xE2E5EE),
    tarjeta: gris(0xFFFFFF),
    tarjeta_encima: gris(0xEDF0F8),
    borde_encima: gris(0xBCC3D5),
    elegida: gris(0xE3ECFD),
    destino: gris(0xE9EFFC),
    acento: AZUL,
    texto: gris(0x1B1F2A),
    secundario: gris(0x596175),
    pildora: gris(0x5F677B),
    boton: gris(0x444C60),
    sombra: 70,
};

/// Luminancia relativa, como la define WCAG.
fn luminancia(c: Color32) -> f32 {
    let canal = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * canal(c.r()) + 0.7152 * canal(c.g()) + 0.0722 * canal(c.b())
}

fn contraste(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminancia(a), luminancia(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

impl Tema {
    /// `elegido` es `dark`, `light` o vacío (el de Windows). `acento` es un color
    /// `#RRGGBB`; vacío, el de Windows.
    pub fn de(
        elegido: &str,
        acento: &str,
        windows_claro: bool,
        de_windows: Option<[u8; 3]>,
    ) -> Self {
        let claro = match elegido {
            "light" => true,
            "dark" => false,
            _ => windows_claro,
        };
        let mut tema = if claro { CLARO } else { OSCURO };
        let pedido = Color32::from_hex(acento)
            .ok()
            .or_else(|| de_windows.map(|[r, g, b]| Color32::from_rgb(r, g, b)));
        if let Some(mut color) = pedido {
            // Un acento demasiado parecido al fondo se aclara u oscurece hasta verse.
            let hacia = if claro {
                Color32::BLACK
            } else {
                Color32::WHITE
            };
            for _ in 0..12 {
                if contraste(color, tema.fondo) >= 3.0 {
                    break;
                }
                color = color.lerp_to_gamma(hacia, 0.1);
            }
            tema.acento = color;
            tema.elegida = tema.tarjeta.lerp_to_gamma(color, 0.18);
            tema.destino = tema.fondo.lerp_to_gamma(color, 0.1);
        }
        tema
    }
}

thread_local! {
    static ACTUAL: Cell<Tema> = const { Cell::new(OSCURO) };
}

pub fn usar(tema: Tema) {
    ACTUAL.set(tema);
}

/// El tema en uso.
pub fn tema() -> Tema {
    ACTUAL.get()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sigue_a_windows_salvo_que_se_elija() {
        assert!(Tema::de("", "", true, None).claro);
        assert!(!Tema::de("dark", "", true, None).claro);
        assert!(Tema::de("light", "", false, None).claro);
    }

    #[test]
    fn el_acento_siempre_se_distingue_del_fondo() {
        for claro in [false, true] {
            for acento in ["#000000", "#FFFFFF", "#161922", "#F5F6FA", "#B146C2"] {
                let t = Tema::de("", acento, claro, None);
                assert!(contraste(t.acento, t.fondo) >= 3.0, "{acento} {claro}");
            }
        }
    }
}
