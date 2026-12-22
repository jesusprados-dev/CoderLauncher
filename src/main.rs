//! CoderLauncher: selector rápido de proyectos para VS Code.
//!
//! `CoderLauncher.exe [--silencioso] [--datos <carpeta>]`
//!
//! Se queda residente; Ctrl+Alt+Espacio lo muestra u oculta. Sus datos van en
//! `%APPDATA%\CoderLauncher`.

#![windows_subsystem = "windows"]

mod acciones;
mod arranque;
mod atajo;
mod colocador;
mod dibujo;
mod editores;
mod sistema;
mod textos;

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use coderlauncher::datos::{self, Datos};
use coderlauncher::proyectos::Proyecto;
use coderlauncher::vista::Grupo;
use eframe::egui::{self, ViewportCommand};
use global_hotkey::GlobalHotKeyManager;
use global_hotkey::hotkey::HotKey;
use tray_icon::TrayIcon;
use windows_sys::Win32::Foundation::{HWND, POINT};

enum Aviso {
    Alternar,
    Mostrar,
    Salir,
    /// Ha terminado un escaneo.
    Proyectos(Vec<Proyecto>),
}

/// El nombre de etiqueta que se está escribiendo.
struct Edicion {
    id: String,
    texto: String,
    /// Falta darle el foco y seleccionar el nombre.
    pedir: bool,
}

struct App {
    ventana: HWND,
    avisos: Receiver<Aviso>,
    envio: Sender<Aviso>,
    ctx: egui::Context,
    /// La que estaba delante antes: ahí vuelve el foco al cerrar.
    previa: HWND,
    /// Ya se ha pintado lo nuevo: en la siguiente pasada se destapa.
    destapar: bool,
    /// Hay un escaneo en marcha.
    escaneando: bool,
    /// Panel de preferencias abierto.
    preferencias: bool,
    visible: bool,
    /// Falta traerla al frente en cuanto esté a la vista.
    pedir_foco: bool,
    tenia_foco: bool,
    /// Se ha arrastrado: ya no se recentra hasta la próxima vez.
    movida: bool,
    /// Dónde estaba el ratón al mostrarla.
    punto: POINT,
    desde: Instant,
    carpeta: PathBuf,
    datos: Datos,
    t: &'static textos::Textos,
    editores: Vec<editores::Instalado>,
    proyectos: Vec<Proyecto>,
    grupos: Vec<Grupo>,
    medidas: dibujo::Medidas,
    ajustes: bool,
    texto: String,
    /// Grupo y posición de la tarjeta elegida.
    elegido: (usize, usize),
    /// Hay que desplazar la lista hasta la elegida.
    seguir: bool,
    editando: Option<Edicion>,
    /// Etiqueta con la paleta de colores abierta.
    eligiendo: Option<String>,
    /// Etiqueta cuya ✕ se ha pulsado una vez (`None` dentro = «Sin etiqueta»).
    por_borrar: Option<Option<String>>,
    /// Ruta relativa del proyecto que se está arrastrando.
    arrastrando: Option<String>,
    primer_fotograma: bool,
    atajos: GlobalHotKeyManager,
    /// El que está registrado; `None` si estaba ocupado.
    registrado: Option<HotKey>,
    /// Esperando las teclas del nuevo atajo.
    capturando: bool,
    /// El último que se intentó poner estaba ocupado.
    atajo_en_uso: bool,
    /// Está apuntado para arrancar con Windows.
    inicia: bool,
    bandeja: TrayIcon,
}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if std::mem::take(&mut self.destapar) {
            sistema::tapar(self.ventana, false);
        }
        while let Ok(aviso) = self.avisos.try_recv() {
            match aviso {
                // Mientras se elige atajo, pulsar el actual no la cierra.
                Aviso::Alternar if self.capturando => {}
                Aviso::Alternar if self.visible => self.ocultar(ctx),
                Aviso::Alternar | Aviso::Mostrar => self.mostrar(ctx),
                Aviso::Salir => ctx.send_viewport_cmd(ViewportCommand::Close),
                Aviso::Proyectos(lista) => self.llegan(lista),
            }
        }

        if !self.visible {
            // Al arrancar en silencio, eframe activa la ventana (tapada): se devuelve el foco.
            if sistema::esta_delante(self.ventana) && !self.previa.is_null() {
                sistema::traer_delante(std::mem::replace(&mut self.previa, std::ptr::null_mut()));
            }
            return;
        }
        if self.destapar {
            ctx.request_repaint();
            return;
        }
        if sistema::esta_delante(self.ventana) {
            self.pedir_foco = false;
            self.tenia_foco = true;
        } else if self.pedir_foco {
            sistema::traer_delante(self.ventana);
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            ctx.request_repaint_after(Duration::from_millis(15));
        } else if self.tenia_foco {
            self.ocultar(ctx);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        if std::mem::take(&mut self.primer_fotograma) {
            // Una segunda pasada: la primera es la que hace que eframe enseñe la ventana.
            ui.ctx().request_repaint();
        }
        if self.visible {
            dibujo::pintar(self, ui);
        }
    }
}

fn main() -> eframe::Result {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let silencioso = argumentos.iter().any(|a| a == "--silencioso");
    let carpeta = argumentos
        .iter()
        .position(|a| a == "--datos")
        .and_then(|i| argumentos.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("CoderLauncher")
        });

    let Some(evento) = sistema::instancia_unica(silencioso) else {
        return Ok(());
    };
    if !arranque::primera_vez(&carpeta) {
        return Ok(());
    }

    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([708.0, 400.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_always_on_top()
            .with_active(!silencioso)
            .with_taskbar(false),
        ..Default::default()
    };
    let registro = carpeta.clone();
    let resultado = eframe::run_native(
        "CoderLauncher",
        opciones,
        Box::new(move |cc| Ok(Box::new(arranque::crear(cc, evento, silencioso, carpeta)?))),
    );
    if let Err(e) = &resultado {
        datos::registrar(&registro, &format!("{}  fatal: {e}", sistema::ahora()));
    }
    resultado
}
