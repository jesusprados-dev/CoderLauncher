//! Todo lo que se lee en pantalla, en español y en inglés.

use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

pub struct Textos {
    pub buscar: &'static str,
    pub filtrar: &'static str,
    pub crea_aqui: &'static str,
    pub ajustes: &'static str,
    pub nueva: &'static str,
    pub nueva_nombre: &'static str,
    pub desde_carpetas: &'static str,
    pub desde_carpetas_ayuda: &'static str,
    pub filas: &'static str,
    pub columnas: &'static str,
    pub arrastra: &'static str,
    pub sin_etiqueta: &'static str,
    pub sin_proyectos: &'static str,
    pub nada_coincide: &'static str,
    pub muevelos: &'static str,
    pub borrar: &'static str,
    pub elegir_color: &'static str,
    pub mostrar: &'static str,
    pub ocultar: &'static str,
    /// `{}` son los visibles y el total.
    pub visibles: fn(usize, usize) -> String,
    /// `{}` son las teclas para cambiar de etiqueta.
    pub ayuda: fn(&str) -> String,
    pub cambiar_editor: &'static str,
    pub abrir_selector: &'static str,
    pub salir: &'static str,
    pub elige_carpeta: &'static str,
    /// `{}` es el atajo.
    pub atajo_ocupado: fn(&str) -> String,
    pub atajo: &'static str,
    pub pulsa_atajo: &'static str,
    pub atajo_en_uso: &'static str,
    pub cambiar_atajo: &'static str,
    pub iniciar_con_windows: &'static str,
    pub espacio: &'static str,
    pub preferencias: &'static str,
    pub tema: &'static str,
    pub tema_auto: &'static str,
    pub tema_oscuro: &'static str,
    pub tema_claro: &'static str,
    pub sin_editor: &'static str,
    pub no_abre: &'static str,
    pub no_guarda: &'static str,
}

pub static ES: Textos = Textos {
    buscar: "Escribe para buscar",
    filtrar: "Escribe para filtrar",
    crea_aqui: "Crea tus etiquetas aquí  →",
    ajustes: "Etiquetas, ocultos y vista",
    nueva: "+ Etiqueta",
    nueva_nombre: "Nueva etiqueta",
    desde_carpetas: "Desde carpetas",
    desde_carpetas_ayuda: "Crea una etiqueta por carpeta y coloca los proyectos sin etiqueta",
    filas: "Filas",
    columnas: "Columnas",
    arrastra: "Arrastra un proyecto para cambiarlo de etiqueta",
    sin_etiqueta: "Sin etiqueta",
    sin_proyectos: "No hay proyectos: revisa «raiz» y «marcas» en config.json",
    nada_coincide: "Ningún proyecto coincide",
    muevelos: "Muévelos antes",
    borrar: "¿Borrar?",
    elegir_color: "Elegir color",
    mostrar: "Mostrar",
    ocultar: "Ocultar",
    visibles: |v, t| format!("{v} visibles de {t}"),
    ayuda: |mover| {
        format!("Intro: ocultar o mostrar     {mover}: cambiar de etiqueta     Esc: volver")
    },
    cambiar_editor: "Cambiar de editor",
    abrir_selector: "Abrir selector",
    salir: "Salir",
    elige_carpeta: "Elige la carpeta donde están tus proyectos",
    atajo_ocupado: |a| {
        format!(
            "{a} ya lo usa otro programa. El selector seguirá funcionando desde el icono \
             del escritorio y de la bandeja."
        )
    },
    atajo: "Atajo",
    pulsa_atajo: "Pulsa las teclas nuevas (Esc cancela)",
    atajo_en_uso: "Ese atajo ya lo usa otro programa",
    cambiar_atajo: "Cambiar el atajo",
    iniciar_con_windows: "Iniciar con Windows",
    espacio: "Espacio",
    preferencias: "Preferencias",
    tema: "Tema",
    tema_auto: "Auto",
    tema_oscuro: "Oscuro",
    tema_claro: "Claro",
    sin_editor: "No se ha encontrado VS Code, Cursor, Windsurf ni VSCodium. Indica la ruta \
                 del ejecutable en «codigo», en config.json.",
    no_abre: "No se ha podido abrir el editor. Revisa la ruta «codigo» en config.json.",
    no_guarda: "No se ha podido guardar la configuración",
};

pub static EN: Textos = Textos {
    buscar: "Type to search",
    filtrar: "Type to filter",
    crea_aqui: "Create your labels here  →",
    ajustes: "Labels, hidden projects and layout",
    nueva: "+ Label",
    nueva_nombre: "New label",
    desde_carpetas: "From folders",
    desde_carpetas_ayuda: "Creates one label per folder and files unlabelled projects into it",
    filas: "Rows",
    columnas: "Columns",
    arrastra: "Drag a project to change its label",
    sin_etiqueta: "No label",
    sin_proyectos: "No projects found: check “raiz” and “marcas” in config.json",
    nada_coincide: "No matching projects",
    muevelos: "Move them first",
    borrar: "Delete?",
    elegir_color: "Pick a colour",
    mostrar: "Show",
    ocultar: "Hide",
    visibles: |v, t| format!("{v} of {t} shown"),
    ayuda: |mover| format!("Enter: hide or show     {mover}: change label     Esc: back"),
    cambiar_editor: "Switch editor",
    abrir_selector: "Open launcher",
    salir: "Quit",
    elige_carpeta: "Choose the folder that holds your projects",
    atajo_ocupado: |a| {
        format!(
            "{a} is taken by another program. You can still open the launcher from its \
             desktop and tray icons."
        )
    },
    atajo: "Shortcut",
    pulsa_atajo: "Press the new keys (Esc cancels)",
    atajo_en_uso: "That shortcut is taken by another program",
    cambiar_atajo: "Change the shortcut",
    iniciar_con_windows: "Start with Windows",
    espacio: "Space",
    preferencias: "Preferences",
    tema: "Theme",
    tema_auto: "Auto",
    tema_oscuro: "Dark",
    tema_claro: "Light",
    sin_editor: "VS Code, Cursor, Windsurf and VSCodium were not found. Set the path to the \
                 executable in “codigo”, in config.json.",
    no_abre: "The editor could not be opened. Check the “codigo” path in config.json.",
    no_guarda: "The settings could not be saved",
};

/// `es` o `en` en la configuración; si no, según el idioma de Windows.
pub fn elegir(idioma: &str) -> &'static Textos {
    // El byte bajo del identificador es el idioma; 0x0A, español.
    let de_windows = || unsafe { GetUserDefaultUILanguage() } & 0xFF == 0x0A;
    match idioma {
        "es" => &ES,
        "en" => &EN,
        _ if de_windows() => &ES,
        _ => &EN,
    }
}
