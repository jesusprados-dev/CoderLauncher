<p align="center"><img src="recursos/icono.png" width="96" alt=""></p>

<h1 align="center">CoderLauncher</h1>

<p align="center"><b>All your coding projects, one shortcut away.</b><br>
A small, fast project picker for Windows: press Ctrl+Alt+Space, click, and your editor opens.</p>

<p align="center"><a href="README.es.md">Leer en español</a></p>

![The launcher with projects grouped in three labels](docs/launcher.png)

![Demo: Ctrl+Alt+Space, type a few letters, Enter, and the project opens](docs/demo.gif)

## Why

If you jump between many projects, finding the folder is the slow part. CoderLauncher finds them for you, groups them by your own colour labels and opens them maximised on the screen you are using.

- **No setup.** Point it at a folder. A project is the first folder with a `CLAUDE.md`, an `AGENTS.md` or a `.git`.
- **Made for the mouse and the keyboard.** Click a card, or type and press Enter.
- **Your labels, your colours.** Create them by hand, or from your folders in one click, then drag projects around.
- **Columns or rows**, and you can hide what you do not need.
- **Light and dark**, following Windows and its accent colour.
- **Stays out of the way.** It lives in the tray and closes when you click elsewhere.
- **Fast.** It appears in a few milliseconds and uses no CPU while idle.
- **Small.** A single executable of about 8 MB, written in Rust. No account, no telemetry, no network.

![Settings, with the colour palette open](docs/settings.png)

![Light theme, with the preferences panel](docs/light.png)

## Editors

VS Code is tested. Cursor, Windsurf and VSCodium are detected but not yet tested; with more than one installed you can switch in the settings.

## Install

1. Download `CoderLauncher.exe` from the [latest release](https://github.com/jesusprados-dev/CoderLauncher/releases/latest).
2. Put it in a folder where it can stay, for example `%LOCALAPPDATA%\Programs\CoderLauncher\`, and run it.
3. Choose the folder that holds your projects.
4. To have it always ready, turn on **Start with Windows** under Preferences, inside the settings (the gear icon).

The executable is not code-signed, so Windows SmartScreen may warn you the first time: choose **More info** and then **Run anyway**. Each release lists the SHA-256 of the file.

It has been built and used on Windows 11.

### Build from source

You need [Rust](https://rustup.rs) and the Visual Studio Build Tools with the "Desktop development with C++" workload.

```powershell
git clone https://github.com/jesusprados-dev/CoderLauncher.git
cd CoderLauncher
cargo build --release
```

The executable is `target\release\coderlauncher.exe`.

## Use

| Action | How |
|---|---|
| Show or hide | Ctrl+Alt+Space (change it in Preferences, inside the settings) |
| Search | Just type |
| Move | Arrow keys |
| Open | Click, or Enter |
| Close | Esc, or click elsewhere |
| Change a project's label | In settings, drag it, or Ctrl+arrows |
| Quit | Right-click the tray icon |

## Configuration

Settings and data live in `%APPDATA%\CoderLauncher\`. Most things are changed from the window; `config.json` holds the rest and is read every time the launcher is shown.

| Key | Meaning | Default |
|---|---|---|
| `raiz` | Folder that is scanned | asked on first run |
| `excluir` | Paths to skip, relative to `raiz` | `[]` |
| `profundidad` | How many levels deep to look | `4` |
| `marcas` | What makes a folder a project | `["CLAUDE.md", "AGENTS.md", ".git"]` |
| `editor` | `vscode`, `cursor`, `windsurf` or `vscodium` | first one found |
| `codigo` | Full path to an editor executable | auto |
| `idioma` | `en` or `es` | Windows language |
| `atajo` | Global shortcut | `Ctrl+Alt+Space` |
| `tema` | `light` or `dark` | follows Windows |
| `acento` | Colour of the selection, as `#RRGGBB` | Windows accent |
| `maximizar` | Open the editor maximised on the current screen | `true` |

Folders named `node_modules`, `target`, `vendor`, `venv` and `__pycache__` are not searched.

The key names are in Spanish, the language this project started in.

## Uninstall

Turn off **Start with Windows**, quit from the tray, then delete the executable and `%APPDATA%\CoderLauncher\`. Your projects are never modified.

## License

[MIT](LICENSE). Not affiliated with Anthropic, Microsoft or any editor vendor.
