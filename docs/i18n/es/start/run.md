<!-- english: 579bc3a85992 -->
# Ejecutar y editar una app

Elige un dispositivo, mantén la app en marcha mientras editas y descubre qué se puede cambiar sin reiniciar.

%%code 1%%

Todos los comandos funcionan desde cualquier carpeta de la app.

`dev --locked` puede [recargar pantallas](hot-reload.md) en el proceso nativo. Descarga
las dependencias que falten para las pantallas con las versiones fijadas de la aplicación.
Para trabajar sin conexión, ejecuta `cargo fetch --locked` mientras todavía la tengas.
Para un servicio HTTP local, `rust_native::dev::local_server(8080)` devuelve
`http://10.0.2.2:8080` en el emulador estándar de Android y `http://127.0.0.1:8080` en
los demás hosts. Un teléfono real necesita una dirección del servidor a la que pueda llegar.

## Teclas durante `rnkit dev`

Guardar un archivo recarga la app. Del resto se encargan estas teclas.

| Tecla | Qué hace |
| --- | --- |
| `r` | Vuelve a compilar el código y recarga la app, conservando su estado |
| `R` | Vuelve a compilar la app nativa y la inicia con el estado de cero |
| `d` | Abre [DevTools](../devtools.md) para esta app |
| `h` | Muestra las teclas |
| `q` | Termina la sesión |

Si el código nuevo entra en panic al arrancar, la app conserva la última pantalla que funcionaba. Corrige el código y vuelve a guardar.

## Imprimir desde la app

`println!`, `eprintln!`, `dbg!` y los mensajes de panic aparecen en la misma terminal en todas las plataformas, marcados con `app |`. En la web también aparecen `console.log` y los errores del navegador.

%%code 2%%

En un iPhone real, la salida necesita la conexión en vivo que `rnkit dev` abre por USB o Wi-Fi. Una compilación de release no imprime nada ahí.

## Elegir un dispositivo

`rnkit devices` enumera los teléfonos, simuladores y emuladores que están listos, y marca los emuladores que funcionan sin ventana. Solo una sesión puede usar un dispositivo a la vez. Si empiezas otra, toma el control del dispositivo y la anterior termina sola.

En una terminal interactiva, `rnkit dev ios` y `rnkit run ios` muestran los iPhone y iPad emparejados y los simuladores disponibles. Escribe un modelo, una versión del sistema o el comienzo de un ID para filtrar, y pulsa Intro para elegir. Un dispositivo real necesita estar emparejado con Xcode, el modo de desarrollador y un certificado de Apple Development; `rnkit doctor ios` comprueba las tres cosas. Si ningún perfil de firma cubre la app, la CLI ofrece crear uno mediante Xcode, lo que registra la app y el dispositivo en tu cuenta de Apple. Si tienes varios equipos de desarrollo, define `team` en [`[package.metadata.rnkit.ios]`](settings.md). La CLI firma una copia temporal. El servicio de dispositivos de iOS admite dispositivos por USB y dispositivos inalámbricos emparejados con Xcode.

En Android, elige un dispositivo autorizado en adb, un emulador en marcha o un AVD instalado. Si eliges un AVD detenido, la CLI lo inicia. Los dispositivos inalámbricos ya tienen que estar emparejados y ser visibles para adb. Ejecuta `rnkit devices ios` o `rnkit devices android` para ver los ID. Si no hay nadie para elegir, como en un script, pasa `--device ID`. Una sesión en marcha sigue ligada al dispositivo elegido. Las pruebas de interfaz usan simuladores arrancados y dispositivos autorizados en adb.

`rnkit test` ejecuta las pruebas de Cargo en el workspace de la app. Si indicas una plataforma, después de las pruebas también se compila el host. Pasa el nombre de un [escenario de interfaz](../testing.md) para abrir la app compilada y verificar su comportamiento. El escenario `open_details` de una app nueva abre la pantalla de detalle y vuelve atrás mediante el driver de accesibilidad o de navegador del host.

Para una [prueba de regresión visual](../testing.md#compare-rendered-pixels), añade
`app.element("note.title").expect_snapshot("title")` después de una aserción estable y
elige un perfil con `--snapshots`. La primera ejecución guarda imágenes para revisar e
informa de las referencias que faltan. Las siguientes comparan los píxeles con las
imágenes revisadas. La [muestra de disposición](../../scripts/layout/README.md) incluye
tanto comprobaciones de distancia como comparaciones recortadas.

`rnkit dev` vigila el código de la app, los recursos, el manifiesto, el lockfile y el host elegido. Añade `--watch PATH` para una dependencia local. Para probar una actualización sin reinicio, avanza dos veces en el lector y después edita solo el título de `button("Next page")` en `src/screens/reader.rs`. Para este experimento, no cambies las aserciones de las pruebas. El botón debe conservar su identidad y el lector debe seguir en la página 3.

- Dentro de `#[screen]` y `#[component]` pueden cambiar sin reinicio las etiquetas literales directas de `text`, `button` y `.label(...)`, los colores RGB, el radio, la elevación, el tamaño de fuente de las etiquetas y el espaciado y el relleno uniformes de filas y columnas. Esta vía admite constructores directos y las macros de contenedor incluidas. Un closure o una constante usados como valor siguen bajo el control de Rust.
- `Patched` envía cambios de propiedades con tipo al guest montado. `Updated` reemplaza el guest después de recompilar una acción, una función auxiliar o la estructura de las vistas. Ambos conservan el host en marcha. Los cambios en el host nativo, las dependencias o los recursos pueden provocar una compilación completa. Para continuar tras un error del compilador, corrígelo y vuelve a guardar.
- Cada cambio de propiedad lleva un ID de compilación, las coordenadas en el código, los valores originales, los reemplazos con tipo y una secuencia creciente. Una pestaña nueva del navegador recibe el guest actual y su última instantánea. El tiempo que muestra la CLI nativa incluye la compilación y la confirmación del host. En el navegador, la publicación termina antes de que se aplique el cambio. Ninguno de los dos mide el tiempo hasta que un fotograma llega a la pantalla.
- Para valores pequeños que no sean sensibles, actívalo con `let page = rust_native::dev::state("reader.page", 1, || 1_u32);`. La app antigua lee el valor cuando la nueva compilación tiene éxito. La app nueva lo restaura una vez si coinciden la clave, el tipo de Rust y la versión. Usa una clave estable y única para cada instancia montada. Sube la versión cuando cambie el significado. El valor tiene que conservarse al pasar por `Display` y `FromStr`. Las entradas duplicadas, ausentes, ilegibles o incompatibles empiezan con el inicializador. Una clave puede ocupar 160 bytes, un valor 8 KiB y el traspaso codificado completo 64 KiB. Nunca incluyas credenciales ni datos personales. Los hosts nativos usan archivos temporales o cachés de la app. Cada pestaña web usa su propio almacenamiento de sesión.
- Al guardar se vuelven a comprobar los archivos Rust modificados y cualquier cambio anterior sin resolver. El host nativo confirma cada modificación con el número de ranuras montadas que cambiaron, incluidas las que vuelven a su valor anterior. Esta confirmación es anterior al compositor del sistema.
- Solo el comando de desarrollo activa la feature `live`. Los puntos de entrada de release no incluyen el registro en vivo. `rnkit run` y `rnkit build` usan el host normal, sin vigilancia de archivos. Los archivos fuente nativos siguen siendo de la aplicación.

Para probar en local el lector web generado, instala la configuración de Playwright del [flujo de trabajo del navegador](../../.github/workflows/ci.yml) y ejecuta `NODE_PATH="$PWD/target/browser-tests/node_modules" RNKIT_CHECK_BROWSER=1 sh tools/rnkit/check-build.sh web` desde la raíz del kit.

## Previsualizar cambios de estructura

Instala el target de Rust `wasm32-unknown-unknown`. Ejecuta `rnkit dev ios`, `rnkit dev android`, `rnkit dev macos`, `rnkit dev windows` o `rnkit dev web`. Cuando aparezca `VM ready`, prueba a editar un callback, añadir un botón o reorganizar la pantalla. Si la app necesita otro host, la CLI avisa de que recurre a la compilación nativa. Para elegir un teléfono, consulta [la guía de dispositivos](../sdk.md#choose-a-development-device).

Al cambiar entre guests compatibles se pueden conservar la pestaña elegida, la ruta de detalle, los argumentos de pantalla admitidos y las posiciones de desplazamiento identificadas de forma única. El foco nativo, los objetos arbitrarios, las rutas que devuelven un resultado con tipo y las vistas de desplazamiento ambiguas pueden restablecerse. Prueba en la plataforma de destino el traspaso de estado que te interesa.

El puente maneja contenido con estilos, botones con contenido, imágenes empaquetadas, medidas de la ventana, edición de texto, niveles, desplazamiento, navegación y parte de las operaciones de listas. Consulta [identidad del estado, requisitos de compilación y límites](../../vm/README.md#local-macos-preview).

## Mirar dentro de la app

Pulsa `d` para abrir [DevTools](../devtools.md): haz clic en una vista de la pantalla en vivo para ver su tamaño, sus colores, su estado y su línea de código.

En una terminal, `rnkit look` enumera lo que muestra la app, y `rnkit press "Save"` pulsa un botón. Un [asistente de IA](ai.md) usa las mismas herramientas.
