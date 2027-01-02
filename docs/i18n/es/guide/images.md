<!-- english: c92bd4926c8a -->
# Imágenes

Imágenes incluidas en la app e imágenes de la red.

Declara los recursos públicos en `[package.metadata.rnkit.app]`, en el Cargo.toml de la app,
con rutas relativas a la raíz de la app.

%%code 1%%

%%code 2%%

Escribe la ruta exactamente igual en los dos sitios, con las mismas mayúsculas y con barras
normales. Las rutas van dentro de `assets/`. La compilación rechaza componentes ocultos,
enlaces simbólicos, resultados duplicados y archivos de más de 16 MiB. Comprueba las firmas de
PNG, JPEG, GIF y WebP, pero la decodificación depende del host; para que funcione en todas
partes, usa PNG o JPEG sin animación. Una firma correcta no garantiza que la imagen sea válida.
Si un recurso falta o no se puede leer, el runtime deja vacío el marco reservado.

RNKit copia los archivos enumerados en `rnkit-images/` con nombres portables. El componente de
imagen decodifica cuando hace falta y comparte las imágenes decodificadas hasta que se expulsan
de la caché, falta memoria o la limpias tú. Las apps nativas usan los recursos empaquetados sin
permiso de red. La compilación web mantiene las imágenes fuera del Wasm. Sirve el sitio
completo, incluido `rnkit-images/`, desde un mismo origen. El nombre de un recurso se deriva de
su ruta: si cambias el contenido de una ruta, revalida el archivo o usa un nombre con versión. El
navegador necesita que el sitio le sirva la imagen la primera vez.

La [comprobación de imágenes sin conexión](../../scripts/pictures/README.md) explica cómo
inspeccionar una versión y probar la misma pantalla en varios hosts.

## Imágenes dentro de un paquete

Un paquete de biblioteca puede traer sus propias imágenes. Todas las apps que dependen de él las
incluyen sin copiar archivos. Enuméralas en el Cargo.toml del paquete, no en `app`:

%%code 3%%

En el código del paquete, indícalas con `asset!`. Apunta a la carpeta `assets/` del propio
paquete, así que la misma ruta en la app o en otro paquete nunca entra en conflicto.

%%code 4%%

La compilación sigue las dependencias normales de la app, incluidos los paquetes de crates.io, y
aplica las mismas comprobaciones que a las imágenes de la app. Mantén `assets/` entre los
archivos publicados. Cargo lo incluye, salvo que el paquete defina `include` o `exclude` de una
manera que lo deje fuera. En el código de la propia app, sigue usando `image("assets/...")`.

## Imágenes de la red

%%code 5%%

Una imagen reserva por defecto un marco de 48 × 48. Usa `.size(40)` para un cuadrado. `Cover` centra y recorta el contenido; `Contain` muestra la imagen completa. Usa `image(move || url.get())` con un texto reactivo para actualizar el control existente. Si una imagen no está disponible, el marco queda vacío. Pon una etiqueta accesible al contenido que tenga significado.

## Mientras carga una imagen, y cuando falla

`.on_load` avisa cuando la imagen ha llegado (`true`) o no se ha podido cargar (`false`): no hay red, no existe el archivo o no es una imagen. Mientras tanto, muestra lo que quieras.

%%code 6%%

El manejador recibe un aviso por cada origen, también si la imagen ya se había cargado antes o si viene incluida en la app. Con un origen reactivo, restablece tu propio estado cuando cambies de origen.

- En Android, la app necesita permiso para usar la red: `internet = true` en `[package.metadata.rnkit.permissions]`, en Cargo.toml; consulta [Permisos](permissions.md). Una app nueva con host de Android ya trae la línea. Sin ella fallan todas las imágenes de la red, y el registro indica la línea que falta.
- Para una imagen estática pública, da una URL HTTPS absoluta. Durante el desarrollo, el componente también acepta HTTP en `127.0.0.1` y `localhost` si la política del host lo permite. El navegador admite URL blob y exige acceso CORS para peticiones a otros orígenes. Esta API no permite cabeceras propias en la petición. Usa URL con versión para el contenido que cambia.
- El [pool de Rust](../../crates/rnkit-image/src/pool.rs) comparte las descargas y decodificaciones pendientes por URL, tamaño de destino en píxeles y ajuste, en cada hilo de interfaz. Al quitar el último vínculo se pide la cancelación. Un resultado tardío no puede actualizar una celda reciclada. Las listas nativas pueden conservar el vínculo de una fila precargada o visible hace poco.
- La caché predeterminada de imágenes decodificadas guarda hasta 32 MiB y 256 entradas por hilo de interfaz. Las entradas HTTP usan un `max-age` explícito con un tope de cinco minutos, y excluyen `private`, `no-cache` y `no-store`. Los controles activos, los búferes temporales del decodificador y la caché HTTP consumen memoria adicional. Apple y Android configuran cachés HTTP en disco de 64 MiB. Windows y los navegadores usan la caché HTTP del sistema. Que se reutilice entre un inicio y otro depende de las cabeceras del servidor y de la política del host.
- Apple usa miniaturas de ImageIO; Android, ImageDecoder o BitmapFactory con submuestreo, y WinUI, Windows Imaging Component. El navegador dibuja un ImageBitmap asíncrono en un lienzo del tamaño del dispositivo y libera el bitmap. Puede decodificar temporalmente el original a resolución completa, así que sirve miniaturas si los originales son grandes.
- En hosts personalizados de Android, incluye [RnkitImages.kt](../../platforms/android/rnkit-android/kotlin/dev/rnkit/RnkitImages.kt), `android.permission.INTERNET` y `com.squareup.okhttp3:okhttp:4.12.0`. En un host personalizado de WinUI, incluye [RnkitImage.cs](../../platforms/windows/rnkit-windows/RnkitImage.cs) y llama a `RnkitImage.Install(module, window)` en el dispatcher antes de montar, junto a `RnkitList.Install(module)` para las listas. El ejemplo usa la vía de controles en Rust en los dos sistemas.

Usa `rust_native::image_cache()` en el hilo de la interfaz para gestionar la reutilización. Su
`stats()` informa de los bytes decodificados, el presupuesto, el número de entradas y las
peticiones pendientes. `set_budget(bytes)` expulsa de inmediato las miniaturas usadas hace más
tiempo, si hace falta. Con cero se desactiva la reutilización. `clear()` conserva el presupuesto.
Las peticiones que empezaron antes de una limpieza pueden actualizar las vistas montadas sin
volver a llenar la caché.

La primera petición se conecta a los [avisos de memoria de iOS](https://developer.apple.com/documentation/uikit/uiapplication/didreceivememorywarningnotification),
los [eventos de presión de macOS](https://developer.apple.com/documentation/dispatch/dispatchsource/makememorypressuresource%28eventmask%3Aqueue%3A%29)
o los [callbacks de memoria de Android](https://developer.android.com/reference/android/content/ComponentCallbacks2).
Las imágenes reutilizables se liberan con una presión de advertencia o crítica en macOS, con un
aviso de iOS o cuando una app de Android oculta su interfaz. Las vistas activas conservan las
suyas. Windows y el navegador ofrecen los mismos controles explícitos de la caché.

Ejecuta `cargo test --locked -p rnkit-image` para las [pruebas del pool y del marco](../../crates/rnkit-image/tests/pipeline.rs). Para abrir el [ejemplo de 100 000 filas](../../examples/counter/src/lib.rs), inicia `python3 examples/counter/photos.py` en el equipo que atiende la dirección loopback de la app. Sirve 16 PNG generados en el puerto 18637 y retrasa el primero a propósito. Cada par de filas contiguas comparte una URL. Swap cambia solo la primera imagen. Mid, End y Back ponen a prueba el reciclaje.

| Host | Ejecución con el servidor de prueba activo |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_history` |
| Simulador de iOS | Inicia Counter con el argumento de Xcode `-photos`. |
| Android, depuración | Ejecuta `adb -s emulator-5554 reverse tcp:18637 tcp:18637` y después `python3 examples/counter/hosts/android/check.py emulator-5554 --photos`. Para usarlo a mano, inicia CounterActivity con `--es screen photos`. Al terminar, quita la redirección con `adb -s emulator-5554 reverse --remove tcp:18637`. Solo el ejemplo de depuración permite HTTP a 127.0.0.1. |
| Windows | Ejecuta el ejemplo de WinUI con `--photos --check` en una sesión de escritorio interactiva. |
| Web | Abre [la pantalla de fotos](http://127.0.0.1:4173/#photos) después de la [compilación para el navegador](../counter.md#browser). Las pruebas de Chromium inician un servidor HTTP aparte para comprobar la decodificación, las peticiones compartidas, la cancelación y la reutilización de filas con 50 000 URL distintas. |

Las [sondas de rendimiento de la lista de fotos](../../examples/counter/bench/README.md) comparan abrir, desplazar y cerrar la misma lista con código directo de la plataforma.
