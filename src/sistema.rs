//! Lo que es propio de Windows: pantallas, ventana, instancia única y hora.

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    ERROR_ALREADY_EXISTS, ERROR_SUCCESS, GetLastError, HANDLE, HWND, POINT, RECT, SYSTEMTIME,
    WAIT_OBJECT_0,
};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows_sys::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
    RegSetKeyValueW,
};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, INFINITE, SetEvent, WaitForSingleObject,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetForegroundWindow, GetWindowRect, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SetForegroundWindow, SetWindowPos,
};

use crate::colocador::Area;

/// Nombre de Windows terminado en cero.
fn ancho(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Devuelve el evento «muéstrate», o `None` si ya hay otra instancia (a la que avisa).
pub fn instancia_unica(silencioso: bool) -> Option<isize> {
    unsafe {
        let evento = CreateEventW(null(), 0, 0, ancho(r"Local\CoderLauncher.Mostrar").as_ptr());
        CreateMutexW(null(), 1, ancho(r"Local\CoderLauncher").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !silencioso {
                SetEvent(evento);
            }
            return None;
        }
        Some(evento as isize)
    }
}

/// Espera a que otra instancia pida mostrarse; `false` si ya no se puede esperar.
pub fn esperar(evento: isize) -> bool {
    unsafe { WaitForSingleObject(evento as HANDLE, INFINITE) == WAIT_OBJECT_0 }
}

pub fn raton() -> POINT {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    p
}

/// Área de trabajo y escala del monitor donde está el punto.
pub fn monitor(punto: POINT) -> (Area, f32) {
    unsafe {
        let m = MonitorFromPoint(punto, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(m, &mut info);
        let (mut x, mut y) = (96, 96);
        GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        let r = info.rcWork;
        let area = Area {
            x: r.left,
            y: r.top,
            ancho: r.right - r.left,
            alto: r.bottom - r.top,
        };
        (area, x as f32 / 96.0)
    }
}

fn rectangulo(h: HWND) -> RECT {
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(h, &mut r);
        r
    }
}

/// Punto central de la ventana: dice en qué pantalla está ahora.
pub fn centro(h: HWND) -> POINT {
    let r = rectangulo(h);
    POINT {
        x: (r.left + r.right) / 2,
        y: (r.top + r.bottom) / 2,
    }
}

fn poner(h: HWND, x: i32, y: i32, ancho: i32, alto: i32, que: u32) {
    let que = que | SWP_NOZORDER | SWP_NOACTIVATE;
    unsafe { SetWindowPos(h, null_mut(), x, y, ancho, alto, que) };
}

/// Cambia el tamaño sin moverla.
pub fn redimensionar(h: HWND, tamano: [f32; 2]) {
    let escala = monitor(centro(h)).1;
    let (w, a) = ((tamano[0] * escala) as i32, (tamano[1] * escala) as i32);
    poner(h, 0, 0, w, a, SWP_NOMOVE);
}

/// Centra la ventana en el monitor del punto. Primero la lleva a ese monitor y,
/// ya con su escala aplicada, le da tamaño y la vuelve a centrar.
pub fn centrar(h: HWND, tamano: [f32; 2], punto: POINT) {
    let (area, escala) = monitor(punto);
    let (w, a) = ((tamano[0] * escala) as i32, (tamano[1] * escala) as i32);
    let mover = || {
        let x = area.x + (area.ancho - w) / 2;
        let y = area.y + ((area.alto - a) / 2).max(0);
        poner(h, x, y, 0, 0, SWP_NOSIZE);
    };
    mover();
    poner(h, 0, 0, w, a, SWP_NOMOVE);
    mover();
}

/// Tapa o destapa la ventana. Tapada no se ve ni recibe el ratón, pero Windows la
/// sigue dando por visible: así reacciona al instante y aparece ya pintada.
pub fn tapar(h: HWND, tapada: bool) {
    let valor = i32::from(tapada);
    unsafe {
        DwmSetWindowAttribute(h, DWMWA_CLOAK as u32, (&raw const valor).cast(), 4);
    }
}

/// La ventana que está delante ahora.
pub fn delante() -> HWND {
    unsafe { GetForegroundWindow() }
}

fn numero_del_registro(clave: &str, valor: &str) -> Option<u32> {
    let mut dato = 0u32;
    let mut largo = 4u32;
    let resultado = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            ancho(clave).as_ptr(),
            ancho(valor).as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut dato).cast(),
            &mut largo,
        )
    };
    (resultado == ERROR_SUCCESS).then_some(dato)
}

/// Si Windows usa el tema claro en las aplicaciones.
pub fn windows_claro() -> bool {
    let clave = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    numero_del_registro(clave, "AppsUseLightTheme") == Some(1)
}

/// El color de acento elegido en Windows, como rojo, verde y azul.
pub fn acento_de_windows() -> Option<[u8; 3]> {
    let guardado = numero_del_registro(r"Software\Microsoft\Windows\DWM", "AccentColor")?;
    // Se guarda como 0xAABBGGRR.
    let [r, g, b, _] = guardado.to_le_bytes();
    Some([r, g, b])
}

pub fn esta_delante(h: HWND) -> bool {
    unsafe { GetForegroundWindow() == h }
}

pub fn traer_delante(h: HWND) {
    unsafe { SetForegroundWindow(h) };
}

/// Hora local como `yyyyMMddHHmmss`.
pub fn ahora() -> String {
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    format!(
        "{:04}{:02}{:02}{:02}{:02}{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

pub fn avisar(mensaje: &str) {
    rfd::MessageDialog::new()
        .set_title("CoderLauncher")
        .set_description(mensaje)
        .show();
}

/// Nombre con el que se apunta para arrancar con Windows.
pub const ARRANQUE: &str = "CoderLauncher";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

pub fn arranca_con_windows(nombre: &str) -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            ancho(RUN).as_ptr(),
            ancho(nombre).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        ) == ERROR_SUCCESS
    }
}

/// Apunta o quita este ejecutable del arranque de Windows (solo para este usuario).
pub fn poner_arranque(nombre: &str, activo: bool) -> Result<(), String> {
    let (clave, valor) = (ancho(RUN), ancho(nombre));
    let resultado = if activo {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let orden = ancho(&format!("\"{}\" --silencioso", exe.display()));
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                clave.as_ptr(),
                valor.as_ptr(),
                REG_SZ,
                orden.as_ptr().cast(),
                (orden.len() * 2) as u32,
            )
        }
    } else {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, clave.as_ptr(), valor.as_ptr()) }
    };
    match resultado {
        ERROR_SUCCESS => Ok(()),
        e => Err(format!("arranque con Windows: error {e}")),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    #[ignore = "escribe en el registro de Windows: cargo test -- --ignored"]
    fn apunta_y_quita_el_arranque() {
        let nombre = "CoderLauncher.Prueba";
        poner_arranque(nombre, true).unwrap();
        assert!(arranca_con_windows(nombre));
        poner_arranque(nombre, false).unwrap();
        assert!(!arranca_con_windows(nombre));
    }
}
