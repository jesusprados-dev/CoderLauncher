<p align="center"><img src="recursos/icono.png" width="96" alt=""></p>

<h1 align="center">CoderLauncher</h1>

<p align="center"><b>Todos tus proyectos a un atajo.</b><br>
Un selector de proyectos pequeño y rápido para Windows: Ctrl+Alt+Espacio, un clic y se abre tu editor.</p>

<p align="center"><a href="README.md">Read in English</a></p>

![El selector con los proyectos agrupados en tres etiquetas](docs/launcher.png)

![Demo: Ctrl+Alt+Espacio, unas letras, Intro, y se abre el proyecto](docs/demo.gif)

## Para qué

Si saltas entre muchos proyectos, lo lento es encontrar la carpeta. CoderLauncher los encuentra, los agrupa con tus etiquetas de colores y los abre maximizados en la pantalla que estás usando.

- **Sin configurar.** Le dices la carpeta. Un proyecto es la primera carpeta con un `CLAUDE.md`, un `AGENTS.md` o un `.git`.
- **Con ratón o con teclado.** Clic en una tarjeta, o escribe y pulsa Intro.
- **Tus etiquetas y tus colores.** Créalas a mano, o desde tus carpetas con un clic, y arrastra los proyectos.
- **Columnas o filas**, y puedes ocultar lo que no quieras ver.
- **Claro y oscuro**, según Windows y con su color de acento.
- **No estorba.** Vive en la bandeja y se cierra al hacer clic fuera.
- **Rápido.** Aparece en unos milisegundos y en reposo no gasta CPU.
- **Pequeño.** Un solo ejecutable de unos 8 MB, escrito en Rust. Sin cuenta, sin telemetría y sin conexión.

![Ajustes, con la paleta de colores abierta](docs/settings.png)

![Tema claro, con el panel de preferencias](docs/light.png)

## Editores

VS Code está probado. Cursor, Windsurf y VSCodium se detectan pero aún no están probados; con más de uno instalado se cambia en los ajustes.

## Instalación

1. Descarga `CoderLauncher.exe` de la [última versión](https://github.com/jesusprados-dev/CoderLauncher/releases/latest).
2. Déjalo en una carpeta donde pueda quedarse, por ejemplo `%LOCALAPPDATA%\Programs\CoderLauncher\`, y ejecútalo.
3. Elige la carpeta donde tienes tus proyectos.
4. Para tenerlo siempre a mano, activa **Iniciar con Windows** en Preferencias, dentro de los ajustes (la rueda).

El ejecutable no está firmado, así que Windows SmartScreen puede avisar la primera vez: pulsa **Más información** y luego **Ejecutar de todas formas**. Cada versión indica el SHA-256 del archivo.

Se ha compilado y usado en Windows 11.

### Compilarlo

Hace falta [Rust](https://rustup.rs) y las Build Tools de Visual Studio con «Desarrollo para el escritorio con C++».

```powershell
git clone https://github.com/jesusprados-dev/CoderLauncher.git
cd CoderLauncher
cargo build --release
```

El ejecutable queda en `target\release\coderlauncher.exe`.

## Uso

| Acción | Cómo |
|---|---|
| Mostrar u ocultar | Ctrl+Alt+Espacio (se cambia en Preferencias, dentro de los ajustes) |
| Buscar | Escribe |
| Moverse | Flechas |
| Abrir | Clic o Intro |
| Cerrar | Esc o clic fuera |
| Cambiar de etiqueta un proyecto | En ajustes, arrástralo o usa Ctrl+flechas |
| Salir | Clic derecho en el icono de la bandeja |

## Configuración

Los ajustes y datos están en `%APPDATA%\CoderLauncher\`. Casi todo se cambia desde la ventana; el resto va en `config.json`, que se lee cada vez que se muestra el selector.

| Clave | Qué es | Por defecto |
|---|---|---|
| `raiz` | Carpeta que se escanea | se pregunta la primera vez |
| `excluir` | Rutas que se saltan, relativas a `raiz` | `[]` |
| `profundidad` | Niveles que se miran | `4` |
| `marcas` | Lo que convierte una carpeta en proyecto | `["CLAUDE.md", "AGENTS.md", ".git"]` |
| `editor` | `vscode`, `cursor`, `windsurf` o `vscodium` | el primero que haya |
| `codigo` | Ruta a un ejecutable de editor | automática |
| `idioma` | `es` o `en` | el de Windows |
| `atajo` | Atajo global | `Ctrl+Alt+Space` |
| `tema` | `light` (claro) o `dark` (oscuro) | el de Windows |
| `acento` | Color de lo seleccionado, como `#RRGGBB` | el de Windows |
| `maximizar` | Abrir el editor maximizado en la pantalla actual | `true` |

Las carpetas `node_modules`, `target`, `vendor`, `venv` y `__pycache__` no se recorren.

## Desinstalar

Apaga **Iniciar con Windows**, sal desde la bandeja y borra el ejecutable y `%APPDATA%\CoderLauncher\`. Tus proyectos no se modifican nunca.

## Licencia

[MIT](LICENSE). Sin relación con Anthropic, Microsoft ni ningún fabricante de editores.
