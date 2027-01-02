<!-- english: a7b9bcb4b7f3 -->
# Probar una app generada

Elige la comprobación que responde a tu pregunta. Para cambios interactivos, usa las
[comprobaciones de transición de pantalla](transition-testing.md), que ponen a prueba durante el cambio el teclado, la
entrada rápida, la cancelación, el cambio de tamaño y la restauración.

| Comando | Qué tiene que pasar |
| --- | --- |
| `rnkit test --locked` | Las pruebas de Cargo del workspace de la app, incluidas las que no usan ventana |
| `rnkit test --target web --locked` | Las pruebas de Cargo y una compilación del host |
| `rnkit test open_details --target web --locked` | Un escenario de interfaz concreto, observado en el sitio en marcha |

En un proyecto nuevo, ejecuta `cargo generate-lockfile` antes del primero de estos comandos. En CI, ejecuta tanto
las pruebas del workspace como los escenarios que te interesen: indicar un escenario no ejecuta las demás pruebas.
`--filter` selecciona pruebas normales de Rust.

## Escribir un escenario

La plantilla predeterminada incluye [open_details](../tools/rnkit-build/templates/app/tests/ui.rs). Comprueba el botón
de Home, abre Details, comprueba el botón de volver, vuelve atrás y comprueba Home otra vez. Un selector como
`app.button("Go back")` no registra nada por sí solo. Llama a `.expect_enabled()` para comprobar que el botón está
listo.

Pon los demás escenarios en `tests/ui.rs`. La plantilla importa `App` e incluye `rnkit-test` como dependencia de
desarrollo. Este ejemplo usa el [contador de páginas](../tools/rnkit-build/templates/tests/ui.rs) del ejemplo Reader.

%%code 1%%

La macro registra una secuencia en una prueba de Cargo ignorada. La CLI la selecciona por su nombre exacto, compila el
host y entrega los pasos registrados a un driver aparte. Describe la secuencia con bucles y funciones normales de
Rust. Las aserciones y las pulsaciones ocurren durante la reproducción, así que un sleep al registrar solo hace más
lento el registro. Para esperar el resultado de cada acción, usa expectativas. Un escenario tiene entre 1 y 1024 pasos
y necesita al menos una expectativa.

Cada paso vuelve a buscar el elemento. En `expect_text`, usa un fragmento único del texto simple que se muestra. En
`button`, usa el nombre accesible del botón. Si dos botones comparten nombre, asígnales en la app un ID estable con
`.test_id("reader.next")` y haz coincidir **los dos** valores en la prueba.

%%code 2%%

El botón tiene que estar activado antes de pulsarlo. El driver se detiene si hay varias coincidencias o si no está
seguro de la pulsación. Nunca elige la primera coincidencia ni repite una pulsación que quizá ya llegó. No pongas datos
privados en los selectores. Para más aserciones de disposición, consulta las
[comprobaciones de Reader](../scripts/reader/README.md).

## Probar la entrada física en el móvil

%%code 3%%

Ejecuta un escenario con `rnkit test login_rotation --target ios --json` o `--target android`. En el dispositivo de
prueba, activa un teclado en pantalla acoplado. Antes de empezar, cierra los avisos de primer uso, como el tutorial de
escritura a mano de Gboard: un teclado flotante o un tutorial pueden tapar los controles que se prueban. En móvil,
`.tap()` apunta al centro del botón con una secuencia de toque. Comprueba el estado que resulta, porque inyectar el
toque con éxito no demuestra qué vista lo recibió. En Android, `.press()` usa una acción de accesibilidad. El comando
del inspector `rnkit press` envía un evento. El informe JSON indica el método de activación de cada pulsación o toque
previsto. Al terminar con normalidad, los drivers móviles restauran la orientación original. Durante la transición de un
cajón en Android, las acciones de botón esperan a que el destino sea accesible. El contenido detrás de un cajón abierto
no aparece en las búsquedas de botones, pero el botón de cerrar sigue disponible.

Si `rnkit press` o `rnkit type` indican que la entrada se confirmó pero no se pudo leer la pantalla actualizada, usa
`rnkit look` para ver el resultado: la app ya recibió la entrada. Si se agotó el tiempo antes de la confirmación, mira la
pantalla antes de decidir si lo repites.

## Comprobar tamaños y espaciado

Da nombre a un elemento visible con `.test_id("note.title")`. Vuelve a buscar el mismo ID después de una interacción,
aunque el elemento original se haya reemplazado.

%%code 4%%

Cada dimensión es una aserción. Una separación horizontal es el borde izquierdo del elemento de destino menos el derecho
del otro. Una vertical es el borde superior del destino menos el inferior del otro. Las dos usan direcciones físicas en
cualquier sistema de escritura. Da ID distintos a los dos elementos. Cada ID tiene que encontrarse exactamente una vez.

Estas comprobaciones usan los límites que puede observar un cliente de accesibilidad nativo o el navegador. Apple da
puntos, Android convierte los píxeles de pantalla en dp, Windows convierte los rectángulos de UI Automation en píxeles
efectivos según los DPI de la ventana y el navegador lee píxeles CSS. El recorte, las transformaciones y los márgenes de
accesibilidad del sistema pueden influir en el resultado. Una vista decorativa puede no estar en el árbol de
accesibilidad, así que elige para la prueba un control visible.

La tolerancia predeterminada es de una unidad lógica por medición. `title.within(0).expect_width(96)` exige el ancho
exacto en esa aserción. El [ejemplo de disposición](../scripts/layout/README.md) usa `app.target()` para dar un margen
explícito al marco de accesibilidad de AppKit. El ejecutable de la prueba se ejecuta en la máquina que compila, así que
su propio `cfg(target_os)` puede ser distinto del de la app.

El informe JSON enumera cada paso medido en `ui.measurements`, con la distancia esperada, la real y la tolerancia. Una
diferencia que persiste devuelve `LAYOUT` con el último valor. Un elemento que falta devuelve `MISSING`. El ejecutor
comprueba las mediciones por su cuenta antes de dar la prueba por buena.

## Comparar mediciones entre hosts

Guarda el JSON de un escenario en cada host. La comparación se hace en local, sin manifiesto, sin dispositivo y sin
volver a compilar. Puedes comparar dos dispositivos de una plataforma o poner un límite para toda la matriz.

%%code 5%%

Para revisar una versión, reúne los informes de la **misma revisión** e incluye al menos uno de cada plataforma. Usa
nombres coherentes para los archivos al traerlos de las otras máquinas.

%%code 6%%

* Cada entrada tiene que ser un informe de esquema 1, correcto y con mediciones. Deben coincidir el nombre del escenario,
  el número de pasos, el ajuste de release, los números de los pasos medidos, los tipos de medición y los valores
  esperados. La herramienta compara cada resultado con su tolerancia original. Las tolerancias nativas pueden ser
  distintas. El informe no identifica la revisión del código ni los selectores de la prueba.
* En cada paso, la dispersión es el mayor valor observado menos el menor, en unidades lógicas. `--max-spread` es un límite
  adicional, inclusive. Por ejemplo, 6 y 10 cumplen los dos una expectativa de 8 ± 2, pero su dispersión es 4, y un límite
  de 2 rechaza esa pareja. Sin límite se obtiene un resumen.
* `--require-all` comprueba que estén iOS, Android, macOS, Windows y la web. Acepta varios informes de una misma
  plataforma. El orden de entrada determina el orden de los valores en cada lista `actual`. La comparación omite las
  rutas, los identificadores de dispositivo y los textos. Acepta 2–64 archivos de hasta 4 MiB cada uno.
* Una dispersión por encima del límite termina con error y el código `LAYOUT_SPREAD`. Las entradas incompletas o
  incompatibles dan `LAYOUT_REPORT`. El comando nunca envía informes a un servidor.

Estos valores describen marcos de accesibilidad o límites del DOM. Un control del sistema puede dibujar dentro de esos
límites. Revisa aparte, con capturas, los recortes, el color y la forma de las letras.

Por ejemplo, ejecuta la comprobación de alineación de macOS desde una copia del código.

%%code 7%%

Usa los mismos proyectos de prueba de página y márgenes que las pruebas de interfaz. Lee el rectángulo de alineación
nativo con `alignmentRectForFrame:` y muestra tanto el marco de la vista como el de accesibilidad. En una ejecución, una
etiqueta de 284 × 40 tenía un rectángulo de alineación de 284 × 40, un marco de vista de 288 × 40 y un marco de
accesibilidad de 286 × 42. Dos etiquetas contiguas con una separación de cero daban una separación de accesibilidad de
−2. Android, además, redondea las posiciones lógicas a píxeles físicos. En los proyectos de página y de márgenes, las
mayores dispersiones entre hosts fueron 2.38 y 2.19. Las dos siguen sin cumplir un límite de 2. Antes de cambiar una
tolerancia, inspecciona el control afectado y cada medición.

La sonda de alineación pulsa los mismos botones en el mismo orden, también al recuperar el ancho completo con la segunda
pestaña elegida. Al localizar etiquetas se salta las páginas ocultas, e informa de cada separación de accesibilidad junto
a la de alineación. En una comprobación cruzada aparte de las 71 distancias y dimensiones, los valores de accesibilidad
de la sonda coincidieron con los del driver de AppKit. Al usar para ese diagnóstico los rectángulos de alineación de
AppKit junto con los valores de los demás drivers, la dispersión máxima fue de 0.381 unidades lógicas. Los informes de
accesibilidad originales conservan sus resultados.

## Desplazar un área identificada

Da al contenedor de desplazamiento un ID estable con `.test_id("page")`. Pide un solo movimiento y observa después un
cambio en la aplicación. La dirección describe el contenido que quieres ver: un desplazamiento hacia abajo usa en iOS un
gesto del dedo hacia arriba.

%%code 8%%

Para un área horizontal, usa `scroll_right()` y `scroll_left()`. El driver vuelve a buscar el ID en cada acción. UIKit
usa un deslizamiento; Android, la acción de accesibilidad con dirección; Windows, el patrón de desplazamiento de UI
Automation; AppKit, los botones de página de su barra, y el navegador se desplaza el ancho o el alto del cliente. Un
control sin una interfaz de desplazamiento admitida puede devolver `UNSUPPORTED`. En macOS, deja activada la barra de
desplazamiento nativa.

La distancia y la inercia dependen del host. Una petición correcta puede dejar el área en un borde. Comprueba un resultado
visible, como un indicador que actualiza `.on_scroll(...)` o la distancia entre dos elementos. Un escenario que solo
contiene desplazamientos no es válido. Mira el
[proyecto de prueba de desplazamiento](../scripts/layout/README.md#scroll-on-both-axes).

## Editar una nota

Identifica un campo o un área de texto con el ID de `.test_id("note.title")`. El ID es independiente del valor actual y del
texto de ejemplo.

%%code 9%%

`fill` pone el foco en el control y reemplaza su contenido. `clear()` es una forma corta de `fill("")`. Observa el valor
que queda en el campo, o un cambio aparte en la interfaz, sobre todo si la app puede rechazar ediciones.
`expect_focused()` observa el foco del teclado sin pedirlo. Usa `expect_unfocused()` después de pasar el foco a otro sitio
o de tocar el fondo: exige que el editor siga existiendo y no tenga el foco. Ninguna de las dos aserciones comprueba si se
ve el teclado en pantalla. Cada paso vuelve a buscar el editor. Las entradas aceptan hasta 4096 bytes UTF-8. Usa `\n` para
los saltos de línea en un área de texto. Los demás caracteres de control se rechazan al registrar.

Usa `field.submit()` para enviar una vez la acción nativa de Intro a un campo con foco. Sigue con una expectativa sobre el
estado de la aplicación. En el ejemplo de arriba, añade un manejador de envío al campo del título antes de registrar la
prueba.

%%code 10%%

Las pruebas de navegador pulsan Intro en la entrada elegida. AppKit se dirige solo al proceso iniciado. Windows se dirige al
hijo nativo con foco de la ventana nueva, y comprueba su proceso y su hilo. XCTest escribe un Intro en el control con foco.
Android usa la acción de accesibilidad del IME a partir de la API 30. Una acción no disponible informa de `UNSUPPORTED`.
Reserva los teclados físicos y la selección de candidatos del IME para el plan de pruebas en dispositivos.

El [proyecto de prueba de la nota](../scripts/fields/README.md) comprueba los dos tipos de editor y el estado de Rust
vinculado. Los drivers usan el reemplazo de texto por accesibilidad de AppKit, seleccionar todo y escribir en XCTest, las
acciones de accesibilidad de Android, el patrón de valor de UI Automation en Windows o Playwright. Así se prueban los
cambios confirmados. La composición del IME, los teclados físicos y la selección de candidatos se prueban aparte, en cada
plataforma.

* XCTest puede exponer el mismo valor para un campo vacío y para una copia literal de su texto de ejemplo. Cuando no se
  pueden distinguir, una aserción directa de cualquiera de los dos valores devuelve `UNSUPPORTED`. Comprueba en su lugar un
  contador vinculado o un botón que dependa del campo. El ejecutor externo de XCTest sondea durante la ejecución el
  predicado opcional `hasKeyboardFocus`; si no existe, también da `UNSUPPORTED`. La aplicación no contiene consultas de
  XCTest.
* Android compila un APK de instrumentación temporal, solo para pruebas, con la toolchain de Gradle del host. En los
  escenarios sin imágenes, instrumenta su propio paquete y observa la app mediante
  [UiAutomation](https://developer.android.com/reference/android/app/UiAutomation). La CLI usa un nombre de paquete nuevo,
  se niega a reemplazar un ejecutor existente e intenta quitarlo después de cada prueba, también si falla el driver. El
  ejecutor lleva el escenario como recurso privado de la prueba. Usa datos ficticios en los dispositivos de prueba. El APK
  de la app no incluye ni el ejecutor ni el escenario.

## Ejecutar en un host

Usa la CLI en una máquina que pueda compilar la plataforma elegida, con un ID de app y unos datos dedicados a las pruebas.
Una ejecución en móvil se instala encima de la app con ese ID y puede conservar sus datos locales. Las pruebas de escritorio
inician una instancia nueva. Una ejecución en el navegador recibe un contexto nuevo y un sitio temporal en loopback. La CLI
controla la aplicación compilada normal mediante estas interfaces.

| Plataforma | Driver | Preparación adicional |
| --- | --- | --- |
| macOS | API de accesibilidad | Escritorio de Mac interactivo, herramientas de Xcode y permiso de accesibilidad para el proceso que la invoca |
| Windows | UI Automation | Escritorio interactivo del usuario actual y el SDK de .NET 8. Un ejecutor en la sesión cero o no interactivo informa de `INTERACTIVE_DESKTOP_REQUIRED` antes de iniciar la app. |
| iOS | XCUITest | Xcode y un solo simulador de iPhone o iPad arrancado, o un `--device` explícito |
| Android | UiAutomation en un APK de prueba aparte | Emulador desbloqueado o dispositivo autorizado. El APK se tiene que poder instalar. Usa una compilación de depuración, tu versión firmada o una [copia temporal de la versión de release](#test-an-android-release-apk). |
| Web | Playwright | Node.js, el paquete `playwright` visible desde la app y los binarios del navegador elegido |

%%code 11%%

Las ejecuciones en escritorio y móvil necesitan acceso sin interrupciones al escritorio o al dispositivo elegido. Ejecuta
una sola prueba a la vez en cada dispositivo. Chromium es el navegador predeterminado. `--browser webkit` y
`--browser firefox` eligen los motores correspondientes de Playwright. `--release` se aplica al plan de la prueba y a la
compilación de la app. Los comandos de prueba quedan fuera de la app desplegada.

### Restaurar una sesión entre inicios

Usa una cuenta de prueba y un backend aislado. Abre un segundo escenario con el mismo ID de paquete, endpoint, perfil,
features e identidad de firma. Comprueba que abre la cuenta y el contenido esperados antes de interactuar. Prueba también a
iniciar sin conexión. Un cambio de backend puede elegir a propósito otra base de datos en el dispositivo.

En macOS, una firma ad hoc puede cambiar entre `rnkit dev` y `rnkit test`. Un host que espera un aviso de Keychain puede
quedarse en su pantalla de inicio, y la primera expectativa de interfaz puede agotar el tiempo. Mira si hay un aviso del
sistema y consulta la [firma de desarrollo](./native/apple.md#development-signing). Si vas a probar entre compilaciones
nativas, usa la misma identidad de desarrollo en los dos comandos. Conserva la base de datos y su clave.

En iOS, un campo de texto puede aparecer en el árbol de accesibilidad durante la transición de una hoja. En un formulario que
pide el foco al aparecer, espera a `field.expect_focused()` antes de rellenarlo, y comprueba el valor antes de enviar.
Verifica también la pantalla que resulta.

## Probar un APK de release de Android

En un escenario con nombre, `--android-test-key` crea una copia temporal del APK de release. El ejecutor independiente usa
su clave de depuración de Android y verifica la copia con
[apksigner](https://developer.android.com/tools/apksigner) antes de instalarla. El APK preparado y la configuración de firma
de tu host no cambian. El resultado incluye `ui.androidTestKey = true`. Al terminar se eliminan el ejecutor y los archivos
temporales, pero la app instalada se queda en el dispositivo. Usa un dispositivo dedicado a pruebas, con una identidad de
firma compatible. Si la instalación entra en conflicto, falla sin borrar los datos de la app.

%%code 12%%

Cuando un selector agota el tiempo en un ejecutor de Android independiente, la CLI comprueba el proceso predeterminado del
paquete antes de detener la app. Si se confirma que no existe, informa de `APP_EXITED`. Si el proceso sigue vivo o la
consulta no es concluyente, se mantiene `MISSING`. Los lanzadores personalizados con otro nombre de proceso deben comprobarlo
aparte.

Si tu host ya firmó el APK, omite la opción. Las capturas de referencia siguen necesitando una compilación de depuración. En
[la comprobación de la conversación](../scripts/inbox/README.md) tienes un ejemplo con una lista virtualizada, imágenes de la
red, pestañas y entrada de texto. La [app de cuatro pestañas](../scripts/layout/README.md#switch-between-retained-pages)
combina aserciones de disposición, desplazamientos nativos y ediciones en 100 000 filas. Los mismos pasos se ejecutan en cada
host mediante la CLI pública.

## Comparar píxeles renderizados

Para comprobar la disposición entre plataformas, usa distancias lógicas. Usa capturas cuando un defecto pueda esconderse dentro
de un control con el tamaño correcto, como un texto recortado. Guarda una referencia independiente por cada combinación de
sistema, renderer, tamaño de ventana o dispositivo, densidad de píxeles, tema, idioma, ajustes de fuente y versión del driver.

En el [ejemplo de disposición](../scripts/layout/README.md), espera a que aparezca el contenido y captura solo los controles
identificados. Una ventana completa puede incluir la barra de título, el reloj del sistema, los anillos de foco u otro contenido
que cambia.

%%code 13%%

%%code 14%%

1. Empieza con una app dedicada a pruebas y datos ficticios. Da a cada paso un nombre distinto. Para capturar hacen falta tanto un
   paso `expect_snapshot` como `--snapshots PROFILE`. Un perfil separa los archivos de referencia; no cambia los ajustes del
   dispositivo. Los nombres y los perfiles aceptan de 1 a 64 letras ASCII minúsculas, dígitos, guiones bajos y guiones. Un
   escenario puede capturar 16 imágenes.
2. La primera vez, lo normal es una salida distinta de cero y `NO_BASELINE`. Inspecciona cada PNG `actual` de `ui.snapshots` antes
   de copiarlo a la ruta `baseline` indicada. Para el encabezado de arriba, esa ruta es
   `tests/snapshots/web/chromium/profile-wide-light/case-note_details/shot-header.png`.
   Las rutas son relativas al directorio del manifiesto de la app. Guarda en el repositorio las referencias revisadas, junto a la
   prueba. La CLI nunca escribe en el árbol de referencias.
3. Repite el mismo comando. Una coincidencia exacta da `matched` con cero píxeles cambiados. Si el resultado es distinto, devuelve
   `SNAPSHOT_MISMATCH`. Abre las imágenes `expected`, `actual` y `diff` en `target/rnkit/test-results/`. Cada vez se usa una carpeta
   nueva, así que los fallos anteriores se conservan. Estos archivos pueden contener texto que se ve en la app: revísalos en local
   antes de compartirlos.

`app.expect_snapshot("expanded")` captura la ventana de prueba o el área visible del navegador.
`app.element("note.title").expect_snapshot("title")` necesita un ID único. Después de cada interacción, espera a que el contenido sea
estable con una aserción de texto, estado o geometría. Desactiva en el proyecto de prueba el contenido que se mueve. Una captura no
espera a que termine una animación, un reloj o una petición de red cualquiera.

| Driver | Qué captura y qué más necesita |
| --- | --- |
| macOS | ScreenCaptureKit, macOS 14 o posterior, una sola ventana visible de la app y el permiso de captura de pantalla ya concedido |
| Windows | Windows Graphics Capture en la ventana iniciada, Windows 10 compilación 19041 o posterior, .NET 8 y un dispositivo gráfico compatible |
| iOS | XCTest en un simulador, con una sola ventana de la app en primer plano, sin teclado ni alertas |
| Android | PixelCopy de la actividad con foco en la API 28 o posterior. Usa un APK depurable y la misma clave de firma de depuración para el ejecutor temporal. Las ventanas seguras quedan excluidas. |
| Web | El área visible o un elemento visible del sitio temporal, con Playwright. El cursor de texto se oculta durante la captura. |

El ejecutor de imágenes de Android instrumenta la app de depuración para leer su propia ventana. Los pasos normales de Android, sin
imágenes, usan un paquete de ejecutor independiente. Las compilaciones de release de Android con capturas devuelven
`SNAPSHOTS_REQUIRE_DEBUG`. Los drivers no recurren a una captura del escritorio o del dispositivo entero.

La comparación usa píxeles RGBA decodificados. Los valores RGB totalmente transparentes se ignoran. Si cambia el tamaño, cuentan todos
los píxeles que quedan fuera de la intersección de los marcos. Las imágenes tienen que ser archivos PNG de hasta 48 MiB, con cada lado
entre 1 y 8192 píxeles y un total de 16 777 216 píxeles como máximo. Una captura o una referencia no válida informa de
`SNAPSHOT_UNAVAILABLE`. El rosa marca los píxeles que cambiaron. Si las proporciones son muy distintas, solo la imagen de diferencias se
puede reducir a la mitad. `changedPixels` siempre cuenta los píxeles originales.

La comparación se hace después de la reproducción. Un fallo del driver sigue siendo el resultado principal aunque una imagen anterior sea
distinta. En los demás casos, `ui.observed` registra el número de pasos reproducidos, `ui.completed` se detiene antes del primer fallo de
imagen y `ui.snapshots` enumera todas las capturas terminadas.

## Leer un resultado

`--json` escribe un resultado en stdout. Los registros de la compilación y del driver van a stderr. Mira el estado de salida, `ok`,
`ui.status` y el número de pasos completados: una compilación puede salir bien antes de que falle un driver. Cuando falla una acción,
`ui.failedStep.number` cuenta desde uno y `ui.completed` cuenta solo los pasos anteriores que salieron bien. `MISSING`, `AMBIGUOUS` y
`STATE` distinguen un elemento que falta, varias coincidencias y un control que nunca llegó al estado pedido. Un dispositivo, un driver o un
permiso no disponibles, o un host no admitido, no cuentan como prueba superada.

Para probar la búsqueda por ID y la ambigüedad en una app desechable desde el árbol del SDK, ejecuta
`RNKIT_CHECK_UI=1 sh tools/rnkit/check-build.sh macos`. Elige otra plataforma si lo necesitas. `RNKIT_DEVICE` y `RNKIT_BROWSER`
seleccionan el dispositivo o el navegador de prueba para ese script.
