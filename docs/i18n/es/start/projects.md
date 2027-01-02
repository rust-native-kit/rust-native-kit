<!-- english: 038210911216 -->
# Crear un proyecto

Qué escribe `rnkit init`, las herramientas de compilación de cada plataforma y las plantillas iniciales.

Instala la CLI con `cargo install rnkit`. Las apps nuevas usan entonces los crates publicados de la misma versión. Una CLI compilada desde una copia del código con `./scripts/install.sh` usa en cambio rutas locales a esa copia, así que no borres el directorio. Elige una de las dos opciones con `--registry` o `--kit-path PATH`. Para probar versiones exactas de Cargo con crates empaquetados en local, consulta el [ensayo de publicación](../release.md).

%%code 1%%

Ejecuta `rnkit init my-app` en una terminal interactiva para elegir las plataformas con las flechas, la barra espaciadora e Intro. Con `--targets` te saltas el selector, y `--id com.example.reader` establece el [identificador para las tiendas](settings.md#identifier-and-version). La app predeterminada tiene las pestañas Home y Docs. Para usar el directorio actual, ejecuta `rnkit init . --name reader --targets web`. Todas las apps reciben un [AGENTS.md y una conexión para asistentes de IA](ai.md); pasa `--no-ai` si no los quieres. Init comprueba si hay conflictos antes de escribir. Usa `--kit-path <checkout>` si la CLI se compiló en otro lugar. Mantén el SDK y la app en las mismas ubicaciones relativas, o actualiza las rutas de las dependencias locales del workspace en Cargo.toml.

La CLI, el README generado y la guía del asistente proponen la primera plataforma elegida si corresponde a tu sistema operativo. Si no, buscan la versión de escritorio local y después otra plataforma elegida que se pueda usar en este sistema. `rnkit doctor <platform>` comprueba las herramientas.

Empieza con las plataformas que necesites. Más adelante, ejecuta `rnkit target add ios,android` desde el directorio de la aplicación. El comando conserva los hosts, los archivos fuente y los ajustes de perfil que ya tengas. Si un archivo nuevo entra en conflicto, se detiene antes de instalar los hosts pedidos. Antes de usar `--locked`, ejecuta `rnkit check --target ios` con la toolchain adecuada, o `cargo generate-lockfile`, para resolver las dependencias nuevas, y revisa el lockfile resultante.

La aplicación nueva tiene su propio workspace de Cargo. Todos los [puntos de entrada nativos](../../tools/rnkit-build/templates/hosts) enlazan el mismo crate de la app. Empieza por la [pantalla Home](../../tools/rnkit-build/templates/app/src/screens/home/mod.rs). La [entrada de la app](../../tools/rnkit-build/templates/app/src/app.rs) generada conecta las pestañas y sus rutas.

Ejecuta `rnkit doctor` desde cualquier directorio para ver qué necesita cada plataforma. Dentro de una app, también comprueba los ajustes y los archivos de host de ese proyecto. Encuentra el SDK de Android, el JDK y Gradle donde los dejan Android Studio, Homebrew y el wrapper de Gradle, así que `ANDROID_HOME` y `JAVA_HOME` son opcionales. Los scripts de instalación añaden el directorio de binarios de Cargo al PATH del usuario si falta. Si Cargo ya está en el PATH, también puedes usar `cargo install --locked --path tools/rnkit`.

| Plataforma | Desarrollar | Compilar para publicar |
| --- | --- | --- |
| iOS | `rnkit dev ios` | `rnkit build ios` |
| Android | `rnkit dev android` | `rnkit build android` |
| macOS | `rnkit dev macos` | `rnkit build macos` |
| Windows | `rnkit dev windows` | `rnkit build windows` |
| Web | `rnkit dev web` | `rnkit build web` |

Usa `--debug` para compilar sin optimizar. Compilar nunca instala la app. La forma antigua `rnkit build --target PLATFORM` sigue compilando por defecto en modo de depuración y, en iOS, para el simulador.

Si solo hay una plataforma, `rnkit build` la elige automáticamente. Con varias, usa `--target` o el selector de la terminal. Fuera de la aplicación, usa `--manifest-path <app>/Cargo.toml`. Ejecuta `cargo generate-lockfile` o `cargo test` una vez y guarda Cargo.lock en el repositorio antes de usar `--locked`. Esta opción comprueba el lockfile de Cargo; las herramientas nativas resuelven sus propias dependencias. Los comandos posicionales como `rnkit build ios` producen compilaciones de release. Usa `--debug` para depurar. La forma antigua con `--target` mantiene el modo de depuración por defecto. Al terminar, se muestra la ruta del resultado en `target/rnkit`; instalarlo y abrirlo queda en tus manos.

| Plataforma | Herramientas de compilación que usa la plantilla | Resultado |
| --- | --- | --- |
| macos | Mac con Xcode y la toolchain nativa de Rust | .app de AppKit con firma local ad hoc |
| ios | Mac con Xcode y `aarch64-apple-ios` | .app para dispositivo, sin firmar. Usa `--simulator` con `aarch64-apple-ios-sim` para compilar para el simulador |
| android | `aarch64-linux-android`, JDK 17, SDK 36, NDK 27.1.12297006, Gradle 9.4.1 | APK ARM64 para API 28 y posteriores por defecto. [Elige otras ABI](../release.md#android-cpu-targets). Usa `--release --android-bundle` para un AAB. Los resultados de release no van firmados por defecto |
| windows | Windows x64 con MSVC, Windows SDK, .NET 8 Desktop y `x86_64-pc-windows-msvc` | App.exe de WinUI con sus archivos al lado. Usa `--release --windows-msix` para un [MSIX sin firmar](../release.md#windows-packages) o `--release --windows-portable` para un ZIP con los runtimes incluidos |
| web | `wasm32-unknown-unknown` y wasm-pack | Sirve por HTTP el directorio del sitio que se muestra |

Para Android, define `ANDROID_HOME` y, si quieres, `ANDROID_NDK_HOME`. La compilación usa el ejecutable indicado en `GRADLE`, un wrapper añadido al host o el Gradle del PATH. La plantilla declara su MainActivity en el manifiesto y la registra en Rust con `components!`. En iOS, edita el delegado de Swift en App.swift. En macOS, la entrada de Rust llama a AppKit mediante `macos::run_with_window`.

La CLI compila la estructura de workspace que crea `init`. Los proyectos nativos que ya existían, incluido el contador que aparece más abajo, conservan sus propios comandos de host.

## Con qué empiezas

La app nueva tiene dos pestañas, Home y Docs, y una pantalla de detalle que se abre desde Home. Se adapta al modo claro y al oscuro.

| Archivo | Qué contiene |
| --- | --- |
| `src/app.rs` | La pantalla raíz que compone la app |
| `src/screens/home/mod.rs` | La entrada `#[screen]` de Home |
| `src/screens/details/mod.rs` | La pantalla de detalle y su acción de volver |
| `src/screens/docs/mod.rs` | La pestaña Docs |
| `src/screens/docs/link.rs` | El `#[component]` de un enlace a la documentación |
| `src/router/tabs.rs` | Las pestañas con sus títulos e iconos |
| `src/router/routes.rs` | Las direcciones, como `/home/details` |
| `src/components/` | Lo que comparten las pantallas |
| `src/theme.rs` | Los colores del modo claro y del oscuro |
| `tests/ui.rs` | La prueba `open_details`, que maneja la app en marcha |

### Añadir una función

Pon cada pantalla en `src/screens/<name>/mod.rs`. Un componente que solo se usa en esa
pantalla va en un archivo contiguo. Por ejemplo, `screens/docs/mod.rs` declara
`mod link;` para usar el enlace de `screens/docs/link.rs`. Los controles que usan varias
pantallas van en `src/components/`.

El componente compartido `page` da a cada pantalla 20 unidades de relleno horizontal. Su
contenido usa `.fill_width().max_width(480)`. El contenedor nativo lo mide en el primer
fotograma y cada vez que cambia el tamaño, también durante la recarga en caliente.

Añade estos módulos cuando necesites estado compartido o trabajo nativo. Decláralos en
`src/lib.rs` con `mod models;` y `mod api;`.

| Añade cuando haga falta | Ejemplo |
| --- | --- |
| `src/models/inbox.rs`, exportado por `src/models/mod.rs` | Define `#[model] struct Inbox` y un `impl Inbox` con un método `mark_read`. Un botón puede llamar a `model::<Inbox>().mark_read(id)`. |
| `src/api.rs` | Pon aquí las funciones `#[api]`. Usa `Service` para un cliente nativo compartido y `Callback::forward` para observar sus cambios. |

Consulta [métodos del modelo y guardado en orden](../guide/state.md#model-methods-and-ordered-saves)
y [servicios nativos](../guide/api-functions.md#open-a-native-service). Estas ubicaciones
son una convención: las mismas macros funcionan en proyectos que organizan sus módulos de
otra manera.

La app incluye un `AGENTS.md` para [asistentes de IA](ai.md). Ejecuta `rnkit ai` para
actualizar los comandos después de cambiar de plataformas.
