//! Abre VS Code y coloca su ventana, maximizada, en la pantalla del selector.
//!
//! La ventana se coloca en cuanto Windows la crea (`SetWinEventHook`) y se repasa
//! cada 30 ms hasta que lleva 2 s en su sitio (máximo 20 s). Todo ocurre en un
//! hilo propio con su bucle de mensajes, que es donde Windows entrega los avisos.

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::null_mut;

use crate::editores::{Editor, Instalado};
use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Área de trabajo de una pantalla, en píxeles reales.
#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub ancho: i32,
    pub alto: i32,
}

struct Estado {
    previas: HashSet<isize>,
    ventana: HWND,
    carpeta: String,
    editor: &'static Editor,
    area: Area,
}

thread_local! {
    static ESTADO: RefCell<Option<Estado>> = const { RefCell::new(None) };
}

fn todas_las_ventanas() -> Vec<HWND> {
    unsafe extern "system" fn anotar(h: HWND, lista: LPARAM) -> i32 {
        // SAFETY: `lista` es el `Vec` de abajo, vivo mientras dura `EnumWindows`.
        unsafe { (*(lista as *mut Vec<HWND>)).push(h) };
        1
    }
    let mut lista: Vec<HWND> = Vec::new();
    unsafe { EnumWindows(Some(anotar), &mut lista as *mut _ as LPARAM) };
    lista
}

fn es_del_editor(h: HWND, editor: &Editor) -> bool {
    unsafe {
        // WS_THICKFRAME descarta menús y avisos.
        if GetAncestor(h, GA_ROOT) != h || GetWindowLongW(h, GWL_STYLE) as u32 & WS_THICKFRAME == 0
        {
            return false;
        }
        let mut clase = [0u16; 64];
        let n = GetClassNameW(h, clase.as_mut_ptr(), clase.len() as i32);
        if String::from_utf16_lossy(&clase[..n as usize]) != "Chrome_WidgetWin_1" {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        let proceso = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if proceso.is_null() {
            return false;
        }
        let mut ruta = [0u16; 1024];
        let mut largo = ruta.len() as u32;
        let ok = QueryFullProcessImageNameW(proceso, 0, ruta.as_mut_ptr(), &mut largo);
        CloseHandle(proceso);
        ok != 0
            && Path::new(&String::from_utf16_lossy(&ruta[..largo as usize]))
                .file_stem()
                // Por el principio: también vale «Code - Insiders».
                .is_some_and(|n| n.to_string_lossy().starts_with(editor.proceso))
    }
}

/// El título es «archivo - Carpeta - Visual Studio Code» (o «- Cursor»…): se
/// compara el trozo de la carpeta, exacto.
fn titulo_es_de(titulo: &str, carpeta: &str, editor: &Editor) -> bool {
    titulo.ends_with(editor.titulo)
        && titulo
            .split(" - ")
            .any(|t| t == carpeta || t.starts_with(&format!("{carpeta} (")))
}

fn es_de_la_carpeta(h: HWND, carpeta: &str, editor: &Editor) -> bool {
    let mut titulo = [0u16; 512];
    let n = unsafe { GetWindowTextW(h, titulo.as_mut_ptr(), titulo.len() as i32) };
    titulo_es_de(
        &String::from_utf16_lossy(&titulo[..n as usize]),
        carpeta,
        editor,
    )
}

/// La ventana se deja ocupando toda el área antes de maximizarla: si naciera
/// pequeña, se la vería crecer.
fn colocar(h: HWND, a: Area) {
    unsafe {
        if IsIconic(h) != 0 {
            ShowWindow(h, SW_RESTORE);
        }
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(h, &mut r);
        let (cx, cy) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        let fuera = cx < a.x || cx >= a.x + a.ancho || cy < a.y || cy >= a.y + a.alto;
        if IsZoomed(h) != 0 {
            if !fuera {
                return;
            }
            ShowWindow(h, SW_RESTORE); // una ventana maximizada no se puede mover
        }
        SetWindowPos(
            h,
            null_mut(),
            a.x - 8,
            a.y - 8,
            a.ancho + 16,
            a.alto + 16,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        if IsWindowVisible(h) != 0 {
            ShowWindow(h, SW_MAXIMIZE);
        }
    }
}

/// Al terminar: el tamaño al que volverá si se restaura no debe ser la pantalla entera.
fn dejar_tamano_normal(h: HWND, a: Area) {
    unsafe {
        if h.is_null() || IsWindow(h) == 0 || IsZoomed(h) == 0 {
            return;
        }
        let mut w: WINDOWPLACEMENT = std::mem::zeroed();
        w.length = size_of::<WINDOWPLACEMENT>() as u32;
        if GetWindowPlacement(h, &mut w) == 0 {
            return;
        }
        let r = &mut w.rcNormalPosition;
        r.left = a.x + a.ancho / 10;
        r.top = a.y + a.alto / 10;
        r.right = r.left + a.ancho * 8 / 10;
        r.bottom = r.top + a.alto * 8 / 10;
        w.showCmd = SW_MAXIMIZE as u32;
        SetWindowPlacement(h, &w);
    }
}

unsafe extern "system" fn al_aparecer(
    _gancho: HWINEVENTHOOK,
    evento: u32,
    h: HWND,
    id_objeto: i32,
    _id_hijo: i32,
    _hilo: u32,
    _t: u32,
) {
    if id_objeto != OBJID_WINDOW || h.is_null() || evento == EVENT_OBJECT_DESTROY {
        return;
    }
    // `colocar` puede provocar otro aviso: se sale del préstamo antes de llamarla.
    let destino = ESTADO.with_borrow_mut(|e| {
        let e = e.as_mut()?;
        if e.ventana.is_null() {
            if e.previas.contains(&(h as isize)) || !es_del_editor(h, e.editor) {
                return None;
            }
            e.ventana = h;
        }
        (e.ventana == h).then_some(e.area)
    });
    if let Some(area) = destino {
        colocar(h, area);
    }
}

/// Repaso periódico. `true` cuando la ventana está visible y maximizada.
fn repasar() -> bool {
    let Some((mut h, carpeta, editor, area)) = ESTADO.with_borrow(|e| {
        e.as_ref()
            .map(|e| (e.ventana, e.carpeta.clone(), e.editor, e.area))
    }) else {
        return false;
    };
    if h.is_null() || unsafe { IsWindow(h) } == 0 {
        // Plan B: por el título (p. ej. si VS Code reutiliza una ventana vacía).
        h = buscar_abierta(&carpeta, editor).unwrap_or(null_mut());
        ESTADO.with_borrow_mut(|e| {
            if let Some(e) = e {
                e.ventana = h;
            }
        });
    }
    if h.is_null() {
        return false;
    }
    colocar(h, area);
    unsafe { IsWindowVisible(h) != 0 && IsZoomed(h) != 0 }
}

fn buscar_abierta(carpeta: &str, editor: &Editor) -> Option<HWND> {
    todas_las_ventanas().into_iter().find(|&h| {
        (unsafe { IsWindowVisible(h) != 0 })
            && es_de_la_carpeta(h, carpeta, editor)
            && es_del_editor(h, editor)
    })
}

fn lanzar(editor: &Instalado, ruta: &Path, fallo: &'static str) -> bool {
    let lanzado = Command::new(&editor.exe)
        .arg(ruta)
        .env_remove("ELECTRON_RUN_AS_NODE")
        .spawn();
    if lanzado.is_err() {
        std::thread::spawn(move || crate::sistema::avisar(fallo));
    }
    lanzado.is_ok()
}

/// Abre `ruta` en el editor, en el área dada. Si ya estaba abierta, solo la trae.
/// `fallo` es lo que se enseña si no se puede lanzar.
pub fn abrir(ruta: &Path, area: Area, editor: Instalado, maximizar: bool, fallo: &'static str) {
    if !maximizar {
        lanzar(&editor, ruta, fallo);
        return;
    }
    let carpeta = ruta
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    if let Some(h) = buscar_abierta(&carpeta, editor.editor) {
        colocar(h, area);
        unsafe { SetForegroundWindow(h) };
        return;
    }

    let ruta = ruta.to_path_buf();
    std::thread::spawn(move || vigilar(ruta, editor, carpeta, area, fallo));
}

fn vigilar(ruta: PathBuf, editor: Instalado, carpeta: String, area: Area, fallo: &'static str) {
    ESTADO.set(Some(Estado {
        previas: todas_las_ventanas().iter().map(|&h| h as isize).collect(),
        ventana: null_mut(),
        carpeta,
        editor: editor.editor,
        area,
    }));
    unsafe {
        let gancho = SetWinEventHook(
            EVENT_OBJECT_CREATE,
            EVENT_OBJECT_SHOW,
            null_mut(),
            Some(al_aparecer),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        let inicio = GetTickCount64();
        if !lanzar(&editor, &ruta, fallo) {
            UnhookWinEvent(gancho);
            return;
        }

        let reloj = SetTimer(null_mut(), 0, 30, None);
        let mut en_sitio: Option<u64> = None;
        let mut mensaje: MSG = std::mem::zeroed();
        while GetMessageW(&mut mensaje, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&mensaje);
            if mensaje.message != WM_TIMER {
                continue;
            }
            let ahora = GetTickCount64();
            if repasar() && en_sitio.is_none() {
                en_sitio = Some(ahora);
            }
            if en_sitio.is_some_and(|t| ahora - t > 2000) || ahora - inicio > 20_000 {
                break;
            }
        }
        KillTimer(null_mut(), reloj);
        UnhookWinEvent(gancho);
    }
    if let Some(e) = ESTADO.take() {
        dejar_tamano_normal(e.ventana, e.area);
    }
}
