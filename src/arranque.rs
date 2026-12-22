//! Lo que se monta una vez: tipografía, icono, atajo, bandeja y primera ejecución.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Instant;

use coderlauncher::datos::{self, Datos};
use eframe::egui::{self};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows_sys::Win32::Foundation::HWND;
use winit::platform::windows::WindowExtWindows as _;

use crate::{App, Aviso, atajo, dibujo, sistema, textos};

/// Segoe UI para el texto y la tipografía de iconos de Windows para la rueda.
fn tipografia(ctx: &egui::Context) {
    let mut fuentes = egui::FontDefinitions::default();
    let mut cargar = |nombre: &str, rutas: &[&str]| {
        let datos = rutas
            .iter()
            .find_map(|r| std::fs::read(Path::new(r"C:\Windows\Fonts").join(r)).ok());
        datos.map(|d| {
            fuentes
                .font_data
                .insert(nombre.into(), egui::FontData::from_owned(d).into());
        })
    };
    let texto = cargar("segoe", &["segoeui.ttf"]).is_some();
    let iconos = cargar("iconos", &["SegoeIcons.ttf", "segmdl2.ttf"]).is_some();
    let normal = fuentes
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default();
    if texto {
        normal.insert(0, "segoe".into());
    }
    let mut para_iconos = normal.clone();
    if iconos {
        para_iconos.insert(0, "iconos".into());
    }
    fuentes
        .families
        .insert(egui::FontFamily::Name("iconos".into()), para_iconos);
    ctx.set_fonts(fuentes);
}

/// El icono que va dentro del `.exe`.
fn icono() -> Icon {
    Icon::from_resource(1, Some((32, 32))).unwrap_or_else(|_| {
        let punto = [0x60, 0xA5, 0xFA, 0xFF];
        Icon::from_rgba(punto.repeat(32 * 32), 32, 32).expect("icono de 32×32")
    })
}

type Error = Box<dyn std::error::Error + Send + Sync>;

pub fn crear(
    cc: &eframe::CreationContext<'_>,
    evento: isize,
    silencioso: bool,
    carpeta: PathBuf,
) -> Result<App, Error> {
    let RawWindowHandle::Win32(manija) = cc.window_handle()?.as_raw() else {
        return Err("no es una ventana de Windows".into());
    };
    let ventana = manija.hwnd.get() as HWND;
    // Tapada desde el principio: se destapa al mostrarla y ya no se oculta nunca.
    let previa = sistema::delante();
    sistema::tapar(ventana, true);
    // Sin la sombra de Windows, que deja una línea arriba: la sombra la pinta la ventana.
    if let Some(w) = cc.winit_window() {
        w.set_undecorated_shadow(false);
    }
    tipografia(&cc.egui_ctx);

    // Todo lo de fuera (atajo, bandeja, segunda instancia) llega por este canal
    // y despierta a egui, aunque la ventana esté oculta.
    let (envio, avisos) = channel();
    let avisar = {
        let ctx = cc.egui_ctx.clone();
        let envio = envio.clone();
        move |aviso| {
            let _ = envio.send(aviso);
            ctx.request_repaint();
        }
    };

    // Menús y avisos se fijan al arrancar; la ventana relee el idioma al abrirse.
    let config = Datos::cargar(&carpeta).config;
    let t = textos::elegir(&config.idioma);
    let atajos = GlobalHotKeyManager::new()?;
    let a = avisar.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.state == HotKeyState::Pressed {
            a(Aviso::Alternar);
        }
    }));
    let mut registrado = atajo::tecla(&config.atajo);
    if let Some(Err(e)) = registrado.map(|k| atajos.register(k)) {
        datos::registrar(&carpeta, &format!("{}  atajo: {e}", sistema::ahora()));
        registrado = None;
        let aviso = (t.atajo_ocupado)(&atajo::nombre(&config.atajo, t));
        std::thread::spawn(move || sistema::avisar(&aviso));
    }

    let menu = Menu::new();
    let abrir = MenuItem::new(t.abrir_selector, true, None);
    let salir = MenuItem::new(t.salir, true, None);
    menu.append_items(&[&abrir, &salir])?;
    let (id_abrir, id_salir) = (abrir.id().clone(), salir.id().clone());
    let a = avisar.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
        if e.id == id_abrir {
            a(Aviso::Mostrar);
        } else if e.id == id_salir {
            a(Aviso::Salir);
        }
    })));
    let a = avisar.clone();
    TrayIconEvent::set_event_handler(Some(move |e| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = e
        {
            a(Aviso::Mostrar);
        }
    }));
    let bandeja = TrayIconBuilder::new()
        .with_icon(icono())
        .with_tooltip(format!(
            "CoderLauncher ({})",
            atajo::nombre(&config.atajo, t)
        ))
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()?;

    std::thread::spawn(move || {
        while sistema::esperar(evento) {
            avisar(Aviso::Mostrar);
        }
    });

    let mut app = App {
        ventana,
        avisos,
        envio,
        ctx: cc.egui_ctx.clone(),
        previa,
        destapar: !silencioso,
        escaneando: false,
        preferencias: false,
        visible: !silencioso,
        pedir_foco: !silencioso,
        tenia_foco: false,
        movida: false,
        punto: sistema::raton(),
        desde: Instant::now(),
        carpeta,
        datos: Datos::default(),
        t,
        editores: Vec::new(),
        proyectos: Vec::new(),
        grupos: Vec::new(),
        medidas: dibujo::Medidas::default(),
        ajustes: false,
        texto: String::new(),
        elegido: (0, 0),
        seguir: false,
        editando: None,
        eligiendo: None,
        por_borrar: None,
        arrastrando: None,
        primer_fotograma: true,
        atajos,
        registrado,
        capturando: false,
        atajo_en_uso: false,
        inicia: false,
        bandeja,
    };
    app.datos = Datos::cargar(&app.carpeta);
    app.proyectos = coderlauncher::proyectos::escanear(&app.datos.config);
    app.recargar();
    Ok(app)
}

/// La primera vez se pregunta qué carpeta contiene los proyectos.
pub fn primera_vez(carpeta: &Path) -> bool {
    if carpeta.join("config.json").is_file() {
        return true;
    }
    let t = textos::elegir("");
    let Some(raiz) = rfd::FileDialog::new()
        .set_title(t.elige_carpeta)
        .pick_folder()
    else {
        return false;
    };
    let mut datos = Datos::cargar(carpeta);
    datos.config.raiz = raiz;
    if let Err(e) = datos.guardar_config() {
        sistema::avisar(&format!("{}: {e}", t.no_guarda));
        return false;
    }
    true
}
