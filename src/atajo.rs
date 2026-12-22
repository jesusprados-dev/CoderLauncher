//! El atajo global: se guarda como texto (`Ctrl+Alt+Space`) y se puede cambiar.

use std::str::FromStr;

use eframe::egui::{Key, Modifiers};
use global_hotkey::hotkey::HotKey;

use crate::textos::Textos;

pub const PREDETERMINADO: &str = "Ctrl+Alt+Space";

/// El configurado, o el de siempre si está vacío o no se entiende.
pub fn texto(configurado: &str) -> &str {
    if HotKey::from_str(configurado).is_ok() {
        configurado
    } else {
        PREDETERMINADO
    }
}

pub fn tecla(configurado: &str) -> Option<HotKey> {
    HotKey::from_str(texto(configurado)).ok()
}

/// Como se enseña en pantalla.
pub fn nombre(configurado: &str, t: &Textos) -> String {
    texto(configurado).replace("Space", t.espacio)
}

/// El atajo de lo que se acaba de pulsar. Hace falta Ctrl o Alt, y una letra,
/// un número, una tecla F o el espacio.
pub fn de_teclas(tecla: Key, m: Modifiers) -> Option<String> {
    let nombre = tecla.name();
    let vale = nombre == "Space"
        || (nombre.len() == 1 && nombre.chars().all(|c| c.is_ascii_alphanumeric()))
        || nombre
            .strip_prefix('F')
            .is_some_and(|n| n.parse::<u8>().is_ok_and(|n| n <= 12));
    if !vale || !(m.ctrl || m.alt) {
        return None;
    }
    let mut partes = Vec::new();
    for (pulsada, parte) in [(m.ctrl, "Ctrl"), (m.alt, "Alt"), (m.shift, "Shift")] {
        if pulsada {
            partes.push(parte);
        }
    }
    partes.push(nombre);
    let atajo = partes.join("+");
    HotKey::from_str(&atajo).is_ok().then_some(atajo)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_lo_pulsado_y_lo_vuelve_a_entender() {
        let ctrl_alt = Modifiers {
            ctrl: true,
            alt: true,
            ..Modifiers::NONE
        };
        for (k, esperado) in [
            (Key::Space, "Ctrl+Alt+Space"),
            (Key::P, "Ctrl+Alt+P"),
            (Key::Num1, "Ctrl+Alt+1"),
            (Key::F12, "Ctrl+Alt+F12"),
        ] {
            assert_eq!(de_teclas(k, ctrl_alt).as_deref(), Some(esperado));
        }
        assert_eq!(de_teclas(Key::P, Modifiers::SHIFT), None);
        assert_eq!(de_teclas(Key::Enter, ctrl_alt), None);
        assert_eq!(texto("no vale"), PREDETERMINADO);
    }
}
