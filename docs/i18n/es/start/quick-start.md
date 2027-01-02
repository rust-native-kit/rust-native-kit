<!-- english: 58308258d2c6 -->
# Inicio rápido

Crea una app y ábrela con unos pocos comandos. Para empezar, lo más fácil es la web, la plataforma que menos herramientas necesita.

## 1. Instala

Necesitas [Rust](https://rustup.rs) y, para la web, [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/).

%%code 1%%

Ejecuta `rnkit doctor` para ver qué herramientas de cada plataforma tienes instaladas. Si falta alguna, te muestra el comando para añadirla y te pregunta si quieres ejecutarlo.

¿Ya tienes una app? Lee [Actualizar a 0.4](./upgrade) antes de migrar un
proyecto o publicar una actualización OTA.

## 2. Crea una app

%%code 2%%

Elige tus plataformas con las flechas y la barra espaciadora. La app viene con dos pestañas y una pantalla de detalle.

## 3. Ejecútala

%%code 3%%

En lugar de `web` puedes usar `ios`, `android`, `macos` o `windows`. En iOS y Android, la CLI te pregunta qué teléfono, tableta o simulador quieres usar. Deja el comando en marcha: cada vez que guardes un archivo, verás el cambio.

## Herramientas para cada plataforma

| Plataforma | Necesitas |
| --- | --- |
| Web | wasm-pack y el target de Rust `wasm32-unknown-unknown` |
| iOS | Un Mac con Xcode |
| macOS | Un Mac con Xcode |
| Android | JDK 17, Android SDK 36, NDK 27.1 y Gradle 9.4.1 |
| Windows | Windows x64 con MSVC, el Windows SDK y el SDK de .NET 8 |

En [Crear un proyecto](projects.md) tienes las versiones exactas y lo que produce cada compilación.

## Siguientes pasos

- [Crea tu primera app](first-app.md) paso a paso.
- Aprende cómo funcionan el [estado](../guide/state.md) y la [disposición](../guide/layout.md) de los elementos.
- Mira [qué contiene la app nueva](projects.md#what-you-start-with).
