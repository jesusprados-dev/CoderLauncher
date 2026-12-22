//! Lo que hace el programa: mostrar, filtrar, abrir y cambiar etiquetas y ocultos.

use std::time::Instant;

use coderlauncher::datos::{self, Datos, Etiqueta};
use coderlauncher::proyectos::{self, Proyecto};
use coderlauncher::vista::{self, Ficha, PALETA};
use eframe::egui::{self, ViewportCommand};

use crate::{App, Aviso, Edicion, atajo, colocador, dibujo, editores, sistema, textos};

impl App {
    pub fn mostrar(&mut self, ctx: &egui::Context) {
        let delante = sistema::delante();
        if delante != self.ventana {
            self.previa = delante;
        }
        self.punto = sistema::raton();
        self.movida = false;
        self.ajustes = false;
        self.recargar();
        self.visible = true;
        self.pedir_foco = true;
        self.tenia_foco = false;
        self.desde = Instant::now();
        // Se destapa cuando ya esté pintado lo nuevo.
        self.destapar = true;
        sistema::traer_delante(self.ventana);
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.request_repaint();
    }

    /// Cierra la ventana y devuelve el foco a la que estaba delante.
    pub fn ocultar(&mut self, ctx: &egui::Context) {
        let tenia_el_foco = sistema::esta_delante(self.ventana);
        self.tapar(ctx);
        if tenia_el_foco && !self.previa.is_null() {
            sistema::traer_delante(self.previa);
        }
    }

    /// Cierra sin mover el foco: al abrir un proyecto lo va a tomar el editor.
    fn tapar(&mut self, ctx: &egui::Context) {
        self.terminar_nombre(true);
        self.visible = false;
        self.texto.clear();
        self.arrastrando = None;
        self.capturando = false;
        self.preferencias = false;
        self.destapar = false;
        sistema::tapar(self.ventana, true);
        ctx.request_repaint();
    }

    /// Relee los datos, cada vez que se muestra, y reescanea por detrás: se enseña
    /// al momento lo del último escaneo.
    pub fn recargar(&mut self) {
        self.datos = Datos::cargar(&self.carpeta);
        self.t = textos::elegir(&self.datos.config.idioma);
        self.datos.nombre_sin = self.t.sin_etiqueta.into();
        self.editores = editores::instalados();
        self.inicia = sistema::arranca_con_windows(sistema::ARRANQUE);
        self.capturando = false;
        self.atajo_en_uso = false;
        self.reescanear();
        for e in std::mem::take(&mut self.datos.errores) {
            self.anotar(&e);
        }
        self.texto.clear();
        self.editando = None;
        self.por_borrar = None;
        self.eligiendo = None;
        self.preferencias = false;
        self.poner_tema();
        self.filtrar(None);
        self.medir();
    }

    fn reescanear(&mut self) {
        if std::mem::replace(&mut self.escaneando, true) {
            return;
        }
        let config = self.datos.config.clone();
        let (envio, ctx) = (self.envio.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let _ = envio.send(Aviso::Proyectos(proyectos::escanear(&config)));
            ctx.request_repaint();
        });
    }

    /// Lo que ha encontrado el escaneo; solo repinta si ha cambiado algo.
    pub fn llegan(&mut self, lista: Vec<Proyecto>) {
        self.escaneando = false;
        if lista == self.proyectos {
            return;
        }
        let seguir = self.ficha().map(|f| f.proyecto.relativa.clone());
        self.proyectos = lista;
        self.filtrar(seguir.as_deref());
        if self.visible {
            self.medir();
        }
    }

    fn poner_tema(&self) {
        let config = &self.datos.config;
        let tema = dibujo::Tema::de(
            &config.tema,
            &config.acento,
            sistema::windows_claro(),
            sistema::acento_de_windows(),
        );
        dibujo::usar(tema);
        self.ctx.set_theme(if tema.claro {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        });
    }

    pub fn cambiar_tema(&mut self, tema: &str) {
        self.datos.config.tema = tema.into();
        self.comprobar(self.datos.guardar_config());
        self.poner_tema();
    }

    pub fn anotar(&self, mensaje: &str) {
        datos::registrar(&self.carpeta, &format!("{}  {mensaje}", sistema::ahora()));
    }

    fn comprobar(&self, resultado: Result<(), String>) {
        if let Err(e) = resultado {
            self.anotar(&e);
        }
    }

    /// Rehace los grupos. Deja elegido el proyecto `seguir`, si sigue a la vista.
    pub fn filtrar(&mut self, seguir: Option<&str>) {
        self.grupos = vista::agrupar(&self.proyectos, &self.datos, &self.texto, self.ajustes);
        let donde = seguir.and_then(|rel| {
            self.grupos.iter().enumerate().find_map(|(g, grupo)| {
                let i = grupo
                    .fichas
                    .iter()
                    .position(|f| f.proyecto.relativa == rel)?;
                Some((g, i))
            })
        });
        self.elegido = donde.unwrap_or_else(|| {
            if self.ajustes {
                let g = self.grupos.iter().position(|g| !g.fichas.is_empty());
                (g.unwrap_or(0), 0)
            } else {
                vista::mejor(&self.grupos)
            }
        });
        self.seguir = true;
    }

    /// Ajusta la ventana a todo lo que hay (no a lo filtrado).
    pub fn medir(&mut self) {
        let todo = vista::agrupar(&self.proyectos, &self.datos, "", self.ajustes);
        let punto = if self.movida {
            sistema::centro(self.ventana)
        } else {
            self.punto
        };
        let (area, escala) = sistema::monitor(punto);
        self.medidas = dibujo::Medidas::de(&todo, &self.datos, area, escala, self.ajustes);
        if self.movida {
            sistema::redimensionar(self.ventana, self.medidas.ventana());
        } else {
            self.recentrar();
        }
    }

    pub fn recentrar(&mut self) {
        self.movida = false;
        sistema::centrar(self.ventana, self.medidas.ventana(), self.punto);
    }

    pub fn alternar_ajustes(&mut self) {
        self.terminar_nombre(true);
        self.ajustes = !self.ajustes;
        self.preferencias = false;
        self.capturando = false;
        self.atajo_en_uso = false;
        if self.ajustes && self.datos.etiquetas.guia {
            self.datos.etiquetas.guia = false;
            self.comprobar(self.datos.guardar_etiquetas());
        }
        self.texto.clear();
        self.por_borrar = None;
        self.eligiendo = None;
        self.filtrar(None);
        self.medir();
    }

    pub fn ficha(&self) -> Option<&Ficha> {
        self.grupos.get(self.elegido.0)?.fichas.get(self.elegido.1)
    }

    pub fn abrir(&mut self, ctx: &egui::Context) {
        let Some(p) = self.ficha().map(|f| f.proyecto.clone()) else {
            return;
        };
        // VS Code va a la pantalla donde esté el selector (se puede haber arrastrado).
        let area = sistema::monitor(sistema::centro(self.ventana)).0;
        self.tapar(ctx);
        let config = &self.datos.config;
        let Some(editor) = editores::elegido(config, &self.editores) else {
            let aviso = self.t.sin_editor;
            std::thread::spawn(move || sistema::avisar(aviso));
            return;
        };
        colocador::abrir(&p.ruta, area, editor, config.maximizar, self.t.no_abre);
        self.datos.uso.insert(p.relativa, sistema::ahora());
        self.comprobar(self.datos.guardar_uso());
    }

    /// Tras un cambio guardado en ajustes.
    fn repintar(&mut self, seguir: Option<&str>) {
        self.por_borrar = None;
        self.filtrar(seguir);
        self.medir();
    }

    pub fn alternar_oculto(&mut self, relativa: &str) {
        if !self.datos.ocultos.remove(relativa) {
            self.datos.ocultos.insert(relativa.to_owned());
        }
        self.comprobar(self.datos.guardar_ocultos());
        self.repintar(Some(relativa));
    }

    pub fn etiquetar(&mut self, relativa: &str, id: Option<&str>) {
        let asignaciones = &mut self.datos.etiquetas.asignaciones;
        match id {
            Some(id) => asignaciones.insert(relativa.to_owned(), id.to_owned()),
            None => asignaciones.remove(relativa),
        };
        self.comprobar(self.datos.guardar_etiquetas());
        self.repintar(Some(relativa));
    }

    /// Ctrl+flecha: pasa el proyecto a la etiqueta anterior o siguiente.
    pub fn mover_etiqueta(&mut self, paso: isize) {
        let Some(relativa) = self.ficha().map(|f| f.proyecto.relativa.clone()) else {
            return;
        };
        let actual = self.grupos[self.elegido.0].id.clone();
        let e = &self.datos.etiquetas;
        let mut ids: Vec<Option<String>> = e.etiquetas.iter().map(|t| Some(t.id.clone())).collect();
        if e.sin_etiqueta || actual.is_none() {
            ids.push(None);
        }
        let Some(i) = ids.iter().position(|id| *id == actual) else {
            return;
        };
        let destino = i.checked_add_signed(paso).and_then(|n| ids.get(n).cloned());
        if let Some(id) = destino {
            self.etiquetar(&relativa, id.as_deref());
        }
    }

    pub fn nueva_etiqueta(&mut self) {
        self.terminar_nombre(true);
        let n = self.datos.etiquetas.etiquetas.len();
        let id = format!("{}-{n}", sistema::ahora());
        self.datos.etiquetas.etiquetas.push(Etiqueta {
            id: id.clone(),
            nombre: self.t.nueva_nombre.into(),
            color: PALETA[n % PALETA.len()].into(),
        });
        self.comprobar(self.datos.guardar_etiquetas());
        self.texto.clear();
        self.repintar(None);
        self.editar_nombre(&id);
    }

    pub fn editar_nombre(&mut self, id: &str) {
        self.terminar_nombre(true);
        let etiqueta = self.datos.etiquetas.etiquetas.iter().find(|t| t.id == id);
        self.editando = etiqueta.map(|t| Edicion {
            id: t.id.clone(),
            texto: t.nombre.clone(),
            pedir: true,
        });
    }

    pub fn terminar_nombre(&mut self, guardar: bool) {
        let Some(edicion) = self.editando.take() else {
            return;
        };
        let nombre = edicion.texto.trim();
        if !guardar || nombre.is_empty() {
            return;
        }
        let etiquetas = &mut self.datos.etiquetas.etiquetas;
        if let Some(t) = etiquetas.iter_mut().find(|t| t.id == edicion.id) {
            t.nombre = nombre.to_owned();
            self.comprobar(self.datos.guardar_etiquetas());
            let seguir = self.ficha().map(|f| f.proyecto.relativa.clone());
            self.filtrar(seguir.as_deref());
        }
    }

    /// Pone el color; con `guardar` a `false` solo se ve (mientras se arrastra).
    pub fn poner_color(&mut self, id: &str, color: &str, guardar: bool) {
        let etiquetas = &mut self.datos.etiquetas.etiquetas;
        if let Some(t) = etiquetas.iter_mut().find(|t| t.id == id) {
            t.color = color.to_owned();
            if let Some(g) = self.grupos.iter_mut().find(|g| g.id.as_deref() == Some(id)) {
                g.color = color.to_owned();
            }
            if guardar {
                self.comprobar(self.datos.guardar_etiquetas());
            }
        }
    }

    /// Pasa al siguiente editor instalado y lo recuerda.
    pub fn cambiar_editor(&mut self) {
        let Some(actual) = editores::elegido(&self.datos.config, &self.editores) else {
            return;
        };
        let i = self
            .editores
            .iter()
            .position(|e| e.editor.id == actual.editor.id);
        let n = i.map_or(0, |i| (i + 1) % self.editores.len());
        if let Some(siguiente) = self.editores.get(n) {
            self.datos.config.editor = siguiente.editor.id.into();
            self.datos.config.codigo.clear();
            self.comprobar(self.datos.guardar_config());
        }
    }

    /// Registra el atajo nuevo y lo guarda. Si está ocupado, se queda el que había.
    pub fn cambiar_atajo(&mut self, nuevo: &str) {
        self.capturando = false;
        let Some(tecla) = atajo::tecla(nuevo) else {
            return;
        };
        if self.registrado != Some(tecla) {
            if let Err(e) = self.atajos.register(tecla) {
                self.anotar(&format!("atajo: {e}"));
                self.atajo_en_uso = true;
                return;
            }
            if let Some(antes) = self.registrado.replace(tecla) {
                let resultado = self.atajos.unregister(antes);
                self.comprobar(resultado.map_err(|e| e.to_string()));
            }
        }
        self.atajo_en_uso = false;
        self.datos.config.atajo = nuevo.into();
        self.comprobar(self.datos.guardar_config());
        let pista = format!("CoderLauncher ({})", atajo::nombre(nuevo, self.t));
        let resultado = self.bandeja.set_tooltip(Some(pista));
        self.comprobar(resultado.map_err(|e| e.to_string()));
    }

    pub fn alternar_arranque(&mut self) {
        self.comprobar(sistema::poner_arranque(sistema::ARRANQUE, !self.inicia));
        self.inicia = sistema::arranca_con_windows(sistema::ARRANQUE);
    }

    pub fn desde_carpetas(&mut self) {
        self.terminar_nombre(true);
        let marca = sistema::ahora();
        vista::etiquetar_por_carpetas(&self.proyectos, &mut self.datos.etiquetas, &marca);
        self.comprobar(self.datos.guardar_etiquetas());
        self.texto.clear();
        self.repintar(None);
    }

    /// La ✕ de una etiqueta: la primera vez pregunta, la segunda borra.
    pub fn borrar(&mut self, id: Option<&str>) {
        let clave = id.map(str::to_owned);
        let e = &mut self.datos.etiquetas;
        match id {
            None => {
                let ocupada = vista::agrupar(&self.proyectos, &self.datos, "", true)
                    .iter()
                    .any(|g| g.id.is_none() && !g.fichas.is_empty());
                if ocupada {
                    // La cabecera pasa a decir «Muévelos antes».
                    self.por_borrar = Some(None);
                    return;
                }
                self.datos.etiquetas.sin_etiqueta = false;
            }
            Some(id) => {
                if self.por_borrar.as_ref() != Some(&clave) {
                    self.por_borrar = Some(clave);
                    return;
                }
                e.etiquetas.retain(|t| t.id != id);
                e.asignaciones.retain(|_, v| v != id);
            }
        }
        self.comprobar(self.datos.guardar_etiquetas());
        self.repintar(None);
    }

    pub fn cambiar_vista(&mut self, vista: &str) {
        self.datos.etiquetas.vista = vista.into();
        self.comprobar(self.datos.guardar_etiquetas());
        let seguir = self.ficha().map(|f| f.proyecto.relativa.clone());
        self.repintar(seguir.as_deref());
    }
}
