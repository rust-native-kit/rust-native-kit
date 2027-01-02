<!-- english: 2afb3a43e8b6 -->
# Paquetes nativos

Incluye código en Swift, Kotlin, C# o JavaScript dentro de un paquete de Rust.

Para HTTP, consultas compartidas, WebSocket, gRPC o tráfico de depuración, empieza por los
[paquetes de red de RNKit](../guide/networking.md). En una app generada con RNKit, activar uno de
estos clientes solo requiere una feature de Cargo.

Un componente hecho con vistas del kit no necesita nada de esto: [Crear un componente propio](../guide/parts.md) explica cómo escribirlo, probarlo y publicarlo. A una dependencia normal de Rust le basta con Cargo. Un paquete con imágenes las enumera en `[package.metadata.rnkit] images` y las indica con `asset!("assets/...")`; las apps las incluyen automáticamente, como se ve en [Imágenes dentro de un paquete](../guide/images.md#images-inside-a-package). Como ejemplo de paquete con archivos fuente nativos, mira [el observador para cinco plataformas](../../tools/rnkit-build/tests/fixtures/observer). Para probarlo en una app generada, añade estas secciones a su manifiesto y ajusta la ruta relativa a tu copia del SDK.

%%code 1%%

%%code 2%%

En el navegador, mira el atributo `data-extension` de `main#app`. Para quitarlo, detén el servidor y ejecuta sin `--features observer`. En macOS e iOS, busca `RnkitObserver attached` en el registro de la aplicación. Android usa la etiqueta de registro `RnkitObserver`. En Windows, la extensión añade “· Observer” al título de la ventana.

`check` ejecuta la comprobación de tipos de Cargo para el host elegido. Compara los [metadatos de Cargo](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) con los resultados compilados y recorre las dependencias normales empezando por las más internas. Una dependencia compartida con varios alias se registra una sola vez. El plan incluye un camino hasta cada paquete elegido. `build`, `run`, `dev` y la parte de host de `test` también compilan el código de la plataforma. Que esta comprobación salga bien no basta para verificar la firma de una entrada nativa ni que el SDK esté disponible al ejecutar.

El **autor del paquete** declara un solo `[package.metadata.rnkit.extension]` o una lista de tablas. Esta es la parte de Android de un paquete que solo se ejecuta cuando la app elige su feature de cámara.

%%code 3%%

- La tabla de cada plataforma acepta `sources`, con rutas relativas al paquete, y una `entry` opcional. Los módulos web necesitan una entrada de esa lista. Usa `optional = true` en la extensión para permitir que falte una plataforma; el plan enumera los ID omitidos. Las plataformas obligatorias no admitidas, los ID duplicados, las entradas en conflicto, las rutas no válidas y las versiones de dependencias incoherentes fallan antes del enlazado nativo.
- Las extensiones de Android que llaman desde Rust a clases de la JVM por su nombre pueden declarar `keep_classes = ["org.example.CameraBridge", "org.example.Camera$Listener"]`. Es mejor dar nombres exactos de la JVM. Usa un subárbol de paquetes como `org.example.camera.**` solo si lo necesitan unos bindings generados. RNKit conserva esas clases y sus miembros cuando la extensión está activa.
- Los paquetes de Android pueden añadir entradas a la aplicación en el manifiesto. `services = [{ name = "org.example.Messages", action = "org.example.EVENT" }]` declara un servicio que solo puede iniciar la propia app, y una tabla `meta_data` contiene valores simples. `providers = [{ name = "org.example.Files", authority = "example.files" }]` declara un content provider al que otras apps llegan solo mediante una dirección que entregue la tuya. Su autoridad es la de la app, un punto y la tuya, así que en un dispositivo caben dos apps con el mismo paquete. Un valor de `android.meta_data` en el Cargo.toml de la app tiene prioridad sobre el de un paquete.
- `artifacts` acepta coordenadas de Maven con versión fija en Android y pares de paquete y versión de NuGet en Windows. Los [bindings de bibliotecas de Android](../../platforms/android/rnkit-android-libraries/Cargo.toml) eligen las entradas de Maven según las features de Cargo activas. Los paquetes de Swift pueden enumerar `frameworks` de Apple. Si la compilación tiene requisitos más complejos, pon los adaptadores del SDK nativo en el código de la extensión o en el host editable.
- La app indica los permisos en su [Cargo.toml](../guide/permissions.md) o en el manifiesto del host, y conserva el control de las preguntas y de la gestión de permisos durante la ejecución.
- `rnkit dev` vigila los manifiestos de las extensiones locales elegidas y el código nativo declarado, también los archivos fuera del directorio de la app. Para otras entradas de paquetes locales, usa `--watch`. El informe de compilación está en `target/rnkit/<target>/<profile>/extensions.json`, fuera del sitio web publicado. Las entradas de host generadas pertenecen a esta compilación y nunca reemplazan archivos editables del proyecto.

| Plataforma | Contrato de entrada y limpieza |
| --- | --- |
| iOS, macOS | Un tipo de Swift expone un `install` estático en el actor principal, que recibe la UIView o NSView raíz y devuelve un closure de limpieza del actor principal |
| Android | Un objeto de Kotlin o un `install(Activity)` estático de Java devuelve `AutoCloseable` por cada actividad del lanzador |
| Windows | Un `Install(Window)` estático devuelve `IDisposable` para esa ventana de WinUI |
| Web | La exportación con nombre `install(root)` devuelve una función de limpieza. Una página guardada en la caché de atrás/adelante conserva su registro |

El host llama directamente a las entradas con tipo y, en un cierre normal, libera los registros activos en orden inverso. Si el proceso termina de golpe, no se garantizan los callbacks de limpieza. El código de una extensión tiene los privilegios de la app: revisa el código nativo y las dependencias antes de compilar un paquete que no conozcas.
