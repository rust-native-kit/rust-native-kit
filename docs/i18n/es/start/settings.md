<!-- english: 73d4237673f4 -->
# Ajustes de la app

Nombre, icono, esquemas de URL, imágenes, fuentes y tamaño de ventana, en el Cargo.toml de la aplicación.

El [manifiesto del contador](../../examples/counter/Cargo.toml) contiene los ajustes de presentación compartidos. La compilación del host llama a [rnkit](../../tools/rnkit) automáticamente, y [rnkit-build](../../tools/rnkit-build) lee el manifiesto de la aplicación en la máquina que compila. Ninguna de las dos herramientas forma parte de las dependencias en tiempo de ejecución.

%%code 1%%

RNKit activa [`CADisableMinimumFrameDurationOnPhone`](https://developer.apple.com/documentation/bundleresources/information-property-list/cadisableminimumframedurationonphone) por defecto en las compilaciones de iOS. Así las apps pueden pedir todo el rango de ProMotion en los iPhone compatibles; la frecuencia real la elige iOS. Para desactivarlo, define `high_refresh_rate = false` en `[package.metadata.rnkit.ios]` y vuelve a compilar la app.

Si este Mac tiene certificados de varios equipos de desarrollo, define en `team` el ID de diez caracteres del tuyo. La variable de entorno `RNKIT_IOS_TEAM` tiene prioridad.

Con `rnkit run` y `rnkit dev`, el dispositivo elige la primera CPU compatible según su
orden de preferencia. Las compilaciones independientes usan ARM64 por defecto. Consulta
[CPU de destino en Android](../release.md#android-cpu-targets) para un APK con varias ABI,
un App Bundle y las comprobaciones de páginas de 16 KB.

Los hosts nuevos de Android activan la [optimización R8](https://developer.android.com/topic/performance/app-optimization/enable-app-optimization) para los APK y los app bundles de release. Define `shrink = false` para comparar con una versión sin optimizar. Si omites el ajuste, se respeta lo que diga el host de Gradle. Las compilaciones de depuración no cambian. En la [guía de publicación](../release.md) se explican los mapas de símbolos y JNI.

El nombre visible no puede estar vacío. Los esquemas de URL, opcionales, son nombres distintos en minúsculas y sin `://`. El icono, también opcional, es un PNG cuadrado con una ruta relativa al Cargo.toml de la aplicación, de hasta 4096 píxeles por lado. Para iOS usa una imagen opaca de al menos 1024 × 1024. Una app sin este ajuste recibe el [icono de RNKit](../../tools/rnkit-build/assets/icon.png). Un host que indica un icono en sus propios archivos lo conserva.

%%code 2%%

`config` muestra JSON. `doctor` comprueba los metadatos, los iconos, los directorios de los hosts elegidos, las declaraciones del lanzador de Android y la plantilla web. También informa de las herramientas de compilación, el certificado de firma y los teléfonos emparejados con este equipo. Los adaptadores de los hosts llaman a `config --target <name> --out-dir <build-directory>` para preparar archivos en un directorio dedicado a lo generado. No lo apuntes a un directorio de código fuente: la CLI se niega a usar un directorio que no esté vacío ni marcado.

| Host | Integración con la compilación |
| --- | --- |
| iOS y iPadOS | [build.sh](../../examples/counter/hosts/ios/build.sh) pasa a Xcode la familia de dispositivos pedida antes de planificar la compilación. La fase de compilación de Rust del proyecto genera la entrada del plist y, si procede, compila el catálogo de iconos del ejemplo. Si abres Xcode directamente, mantén Targeted Device Family acorde con `supports_tablet`. Si no coinciden, la compilación se detiene. |
| Android | Gradle fusiona en el host la etiqueta generada, el icono opcional del lanzador, la orientación y los filtros de URI. Los esquemas y la orientación usan la única actividad MAIN/LAUNCHER. Si hay declaraciones en conflicto en el host, la compilación falla. |
| macOS | El script del bundle fusiona el nombre visible, el icono y los esquemas con la información de bundle de la app. La ventana principal lee su título del bundle. |
| Windows | MSBuild compila el título y la lista de esquemas generados e incluye el ICO opcional. Registrar los protocolos en el equipo de cada usuario queda a cargo del instalador de este host sin empaquetar. |
| Web | El script de compilación inserta el título, el enlace al manifiesto y el icono opcional en `<!-- rnkit:head -->`, en una copia de la plantilla del host. Sirve `target/counter-web`. El registro de esquemas nativos no se aplica a este ejemplo. |

Los archivos de los hosts siguen siendo tuyos. La compilación aplica encima lo que define `Cargo.toml` y nunca escribe en ellos. Los proyectos nuevos pueden [dirigir una URL entrante](../guide/navigation.md#opening-a-linked-screen) a una pestaña conservada. El ejemplo de configuración del contador registra su esquema aparte de la demo de rutas. Otros proyectos de host tienen que conectar sus propias fases de compilación.

## Identificador y versión

%%code 3%%

`id` identifica la app en todas las tiendas y no se puede cambiar después del primer envío. Sus partes solo llevan letras y dígitos, porque ningún otro carácter funciona en todas partes. `ios.id`, `macos.id` y `android.id` lo reemplazan en una plataforma. Windows toma su [identidad](release-app.md#windows) de Partner Center.

Con `build`, la versión del paquete y este número se incluyen en la app en todas las plataformas. Sin los dos ajustes siguen mandando los valores de `hosts`, así que una app existente no cambia.

Si cambias el identificador, obtienes otra app: se instala junto a la anterior y no ve sus datos.

## Pantalla de inicio

%%code 4%%

`background` puede ser un solo color. La imagen es un PNG cuadrado y `size` es su ancho en puntos. Se muestra en iOS, en Android y en el navegador hasta que aparece la primera pantalla. macOS y Windows no tienen pantalla de inicio.

Mantenla mientras la primera pantalla carga sus datos:

%%code 5%%

Todos los caminos tienen que llegar a `splash::hide()`. En un navegador, `keep` no hace nada.

## Icono de Android por capas

Android recorta el icono con la forma que usa el teléfono y lo tiñe con los colores del usuario.

%%code 6%%

`background` es un color o un PNG. Deja la parte importante de cada imagen en los dos tercios centrales. De `monochrome` solo cuenta la transparencia, y también es el icono pequeño de las notificaciones.

## Entornos

Instala una versión de prueba junto a la real, con su propio servidor.

%%code 7%%

%%code 8%%

`RNKIT_ENV=dev` hace lo mismo. Lee los valores con `rust_native::app`:

%%code 9%%

`app::id()` y `app::environment()` dan el resto. Cualquiera que tenga la app puede leer estas variables, así que no son lugar para un secreto. La recarga en caliente conserva los valores de la app instalada.

## Servicios push

`google_services`, en `[package.metadata.rnkit.android]`, es la ruta del `google-services.json` de Firebase. `profile`, en `[package.metadata.rnkit.macos]`, es el perfil de aprovisionamiento de una app de Mac firmada. [Notificaciones push](../guide/push.md) explica ambos.

## Enlaces web

%%code 10%%

Con esto, un enlace como `https://example.com/note/7` abre la app y `on_open_url` lo recibe. El sitio tiene que dar su conformidad con un archivo para cada sistema.

`https://example.com/.well-known/apple-app-site-association`, servido como JSON y sin redirección:

%%code 11%%

`https://example.com/.well-known/assetlinks.json`:

%%code 12%%

Play Console muestra la huella digital de la clave con la que firma Google. Un entorno con `id_suffix` necesita su propia entrada.

Un host de iOS creado antes de esta versión necesita las dos funciones con `NSUserActivity` del [App.swift actual](../../tools/rnkit-build/templates/hosts/ios/App.swift); la compilación te avisa. En macOS, el permiso (entitlement) para enlaces web exige un perfil de Developer ID o de la App Store, así que añádelo tú en `macos.entitlements`. Windows necesita un MSIX y un [archivo en el sitio](https://learn.microsoft.com/en-us/windows/apps/develop/launch/web-to-app-linking).

## Tamaño inicial en escritorio

La tabla opcional `[package.metadata.rnkit.window]` se aplica a la ventana inicial de las
aplicaciones generadas para macOS y Windows.

%%code 13%%

Usa pares positivos de ancho y alto de hasta 65 535. Los límites incluyen sus extremos.
Todos los campos son opcionales. Las dimensiones describen el contenido en puntos o DIP,
sin el marco nativo ni la barra de título. El sistema puede imponer sus propios límites;
usa `environment().size()` para conocer las dimensiones reales. Una ventana fija también
desactiva la maximización interactiva en Windows.

Una app nueva empieza con `size = [960, 640]` y `min_size = [360, 480]`. Si no hay un
tamaño explícito, AppKit mide la raíz una vez antes de mostrarla y agranda el área de
contenido inicial de 400 × 280 dentro de la pantalla visible. Los cambios posteriores no
tocan el tamaño que haya elegido el usuario. WinUI empieza con su tamaño nativo, salvo
que una petición o un límite obligue a cambiarlo. Los límites se convierten para el
monitor actual. Los hosts móviles y de navegador ignoran esta tabla.

Compila con la CLI para aplicar los ajustes. `rnkit init` escribe los puntos de entrada
una sola vez. Para incorporar esta función a una app más antigua, fusiona los cambios de
[la entrada de macOS](../../tools/rnkit-build/templates/hosts/macos/entry.rs), o bien los de
[la entrada Rust de Windows](../../tools/rnkit-build/templates/hosts/windows/entry.rs) y
[su host en C#](../../tools/rnkit-build/templates/hosts/windows/Program.cs). Conserva tu
propia lógica de arranque y activación. Las funciones anteriores `macos::run` y
`windows::mount_window` siguen disponibles para los hosts personalizados.
