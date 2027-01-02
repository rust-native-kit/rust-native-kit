<!-- english: 54981f272333 -->
# Comandos

Todos empiezan con `rnkit game`. Dentro de la carpeta de un proyecto usan ese proyecto; si no, pasa `--project PATH`. Añade `--help` para ver todas las opciones.

| Comando | Qué hace |
| --- | --- |
| `init NAME` | Crea un proyecto. `--dimension 3d`, `--player`, `--touch`, `--tiles`, `--landscape`, `--multiplayer`, `--hz 120` |
| `add` | Añade el motor a una app |
| `run` | Ejecuta la escena guardada. `--pair` abre dos jugadores y un servidor. |
| `studio` | Abre el editor. `--with-game` incluye tu código Rust, `--check` comprueba la escena sin ventana. |
| `level NAME` | Añade una escena. `--from main` copia una; sin nombre, las lista todas. |
| `test` | Ejecuta las pruebas. `--input-script FILE` reproduce una entrada grabada. |
| `doctor` | Encuentra lo que falta o está mal. `--target android`, `--json` |
| `build` | Crea una app. `--target macos`, `windows`, `ios`, `ios-sim`, `android` |
| `profile` | Mide los fotogramas |
| `report` | Muestra y compara mediciones |
| `server` | Inicia el servidor de un proyecto multijugador |
| `sync` | Actualiza `Cargo.lock` después de un cambio en `Cargo.toml` |
| `import` | Lee un mapa de Tiled o LDtk |
| `tiles` | Escribe una capa grande de tiles como un archivo que se lee por partes |

## Las herramientas

El editor y el empaquetador son programas aparte. El primer comando que necesita uno lo instala desde crates.io en `~/.rnkit/tools`. Cada versión de `rnkit` tiene los suyos, así que un proyecto antiguo sigue funcionando. Define `RNKIT_HOME` para guardarlos en otro lugar.

## Actualizar

%%code 1%%

Después cambia la versión de `rnkit-game` en `Cargo.toml` al mismo número, y ejecuta `rnkit game sync` y `rnkit game test`.
