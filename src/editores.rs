//! Editores compatibles (VS Code y los que salen de él) y cuál se usa.

use std::path::{Path, PathBuf};

use coderlauncher::datos::Config;

pub struct Editor {
    /// Lo que se escribe en `editor` de la configuración.
    pub id: &'static str,
    pub nombre: &'static str,
    /// Nombre del `.exe`, sin extensión.
    pub proceso: &'static str,
    /// En qué acaba el título de sus ventanas.
    pub titulo: &'static str,
    /// Dónde se instala, bajo las carpetas de programas.
    carpeta: &'static str,
}

pub static EDITORES: [Editor; 4] = [
    Editor {
        id: "vscode",
        nombre: "VS Code",
        proceso: "Code",
        titulo: "Visual Studio Code",
        carpeta: "Microsoft VS Code",
    },
    Editor {
        id: "cursor",
        nombre: "Cursor",
        proceso: "Cursor",
        titulo: "Cursor",
        carpeta: "cursor",
    },
    Editor {
        id: "windsurf",
        nombre: "Windsurf",
        proceso: "Windsurf",
        titulo: "Windsurf",
        carpeta: "Windsurf",
    },
    Editor {
        id: "vscodium",
        nombre: "VSCodium",
        proceso: "VSCodium",
        titulo: "VSCodium",
        carpeta: "VSCodium",
    },
];

/// Un editor y su ejecutable.
#[derive(Clone)]
pub struct Instalado {
    pub editor: &'static Editor,
    pub exe: PathBuf,
}

fn buscar(editor: &'static Editor) -> Option<Instalado> {
    let exe = format!("{}.exe", editor.proceso);
    let programas = [
        std::env::var_os("LOCALAPPDATA").map(|d| Path::new(&d).join("Programs")),
        std::env::var_os("ProgramFiles").map(PathBuf::from),
    ];
    let habitual = programas
        .into_iter()
        .flatten()
        .map(|d| d.join(editor.carpeta).join(&exe))
        .find(|r| r.is_file());
    // VS Code instalado en otro sitio: por su `code.cmd`, que está en el PATH.
    let del_path = || {
        let path = std::env::var_os("PATH").filter(|_| editor.id == "vscode")?;
        std::env::split_paths(&path)
            .filter(|d| d.join("code.cmd").is_file())
            .filter_map(|d| Some(d.parent()?.join(&exe)))
            .find(|r| r.is_file())
    };
    habitual
        .or_else(del_path)
        .map(|exe| Instalado { editor, exe })
}

pub fn instalados() -> Vec<Instalado> {
    EDITORES.iter().filter_map(buscar).collect()
}

/// La ruta `codigo` si está puesta; si no, el `editor` elegido; si no, el primero
/// que haya. `None` si no hay ninguno.
pub fn elegido(config: &Config, instalados: &[Instalado]) -> Option<Instalado> {
    let ruta = Path::new(&config.codigo);
    if ruta.is_file() {
        let nombre = ruta.file_stem()?.to_string_lossy();
        let editor = EDITORES
            .iter()
            .find(|e| e.proceso.eq_ignore_ascii_case(&nombre))
            .unwrap_or(&EDITORES[0]);
        return Some(Instalado {
            editor,
            exe: ruta.to_path_buf(),
        });
    }
    instalados
        .iter()
        .find(|i| i.editor.id == config.editor)
        .or_else(|| instalados.first())
        .cloned()
}
