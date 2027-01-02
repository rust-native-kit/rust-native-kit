<!-- english: e0705ac2bed7 -->
# Diálogos y hojas

Pantallas modales que devuelven un resultado con tipo.

El [ejemplo de la paleta](../../examples/counter/src/dialogs.rs) abre una misma pantalla de Rust de dos maneras. `navigation()` pertenece a la pantalla que lo llamó. Un hijo puede devolver un valor propio con `finish` o cancelar con `back`. Al cerrar el selector, los controles de origen y su estado siguen montados.

%%code 1%%

- Usa `modal(picker())` para un diálogo y `sheet(picker())` para una hoja. Si pasas la pantalla directamente, se usa la forma predeterminada de la plataforma. `.dismissible(false)` bloquea los toques fuera, la cancelación del sistema y los gestos equivalentes. Un botón del interior puede seguir llamando a `back()` o `finish(value)`.
- Devuelve una petición desde una acción, llama a `.send()` de forma explícita o usa `nav.present(picker()).await` en un future local. Al esperarlo obtienes `Result<Option<T>, NavigationError>`. Cancelar devuelve `Ok(None)`. Si el origen no es válido o ya hay una petición pendiente, devuelve `Err(NavigationError::Unavailable)`. Conecta un solo consumidor del resultado: llamar a `.on_result(...).await` es un error de compilación.
- UIKit usa una hoja de página o de formulario. AppKit une un panel a la ventana padre. WinUI usa el ContentDialog de la ventana y conserva el contenido anterior durante las presentaciones anidadas. En la web, el navegador se encarga de limitar el foco con un diálogo nativo.
- Android usa por defecto un Dialog de la plataforma, alineado abajo en el caso de las hojas. Activa la feature `android-material` del kit para tener una hoja Material nativa que se puede arrastrar. RNKit añade `com.google.android.material:material:1.13.0` mediante la extensión de Android; los hosts independientes tienen que incluir esa dependencia. Al reducir el APK, conserva el tema Material y las clases a las que se accede por JNI. El host de comparación en Kotlin puede aportar `bottomSheet` y `dragHandle`. Mira el [ejemplo de depuración](../../examples/counter/hosts/android/src/debug/java/dev/rnkit/CounterSheets.kt). La muestra de release usa la versión de la plataforma.

## Elegir el tamaño y la superficie de la hoja móvil

Define los valores en la presentación antes de mostrarla. Este ejemplo abre una hoja de 320
puntos en iOS o de 320 dp en Android. En pantallas pequeñas, la altura se limita al 80% del
espacio disponible. Si el contenido es más alto, se puede desplazar.

%%code 2%%

| Opción | Efecto |
| --- | --- |
| `.height(320)` o `.height(SheetHeight::Points(320))` | Pide una altura lógica fija, con el título y el tirador incluidos. |
| `.height(SheetHeight::Percent(60))` | Pide el 60% de la altura disponible. Los porcentajes se limitan a 1–100. |
| `.height(SheetHeight::Content)` | Mide a los hijos a medida que cambian. |
| `.max_height(420)` | Limita cualquier tamaño pedido. Si solo defines un límite, primero se mide el contenido. |
| `.max_width(420)` | Mantiene la hoja así de estrecha en una ventana ancha, como un teléfono en horizontal o una tableta. Queda abajo, en el centro. Sin esta opción, Android se detiene en 560 dp e iOS decide. |
| `.background(color)` | Da color a la superficie nativa, incluida la zona de detrás del tirador. |
| `.radius(26)` | Pide un radio de esquina en unidades lógicas. Omítelo en iOS para conservar las esquinas inferiores de UIKit, que se ajustan al dispositivo. |
| `.grabber(false)` | Oculta el tirador. Para impedir que se cierre con un gesto, usa aparte `.dismissible(false)`. |
| `.floating_grabber(tint)` | Fija un tirador de color encima del contenido que se desplaza, en una hoja móvil con tamaño. |

Usa `.floating_grabber(Color::rgb(28, 27, 26))` en lugar de `.grabber(true)` para que una
lista se desplace por debajo de un tirador fijo. Pon en `.background(...)` la superficie de
la lista y elige un tinte con suficiente contraste. Una hoja con tamaño ya aporta la vista de
desplazamiento vertical y el espacio del tirador, así que pásale las filas directamente. Si
añades otra vista de desplazamiento, los dos contenedores pueden disputarse el mismo gesto.

Las filas continúan por detrás de la barra inferior del sistema, y la última se detiene por
encima de ella. Cuando el contenido cambia de altura, una hoja que lo mide se adapta.

En iOS, el borde superior se funde con el fondo de la hoja mediante un desenfoque con máscara,
y un título reserva un encabezado aparte. Android sigue Material: el tirador de color tiene su
propia fila opaca y el contenido se desplaza por debajo. Una hoja sin tamaño usa el tirador
visible normal. Vale la última llamada a `.grabber(...)` o `.floating_grabber(...)`.

Con `android-material`, la hoja llega de borde a borde. Sube con el teclado a su altura
completa y solo se acorta si va a llegar a la barra de estado. Los porcentajes no
tienen en cuenta el teclado. La hoja entra y sale deslizándose, sin fundido, y el velo de
fondo sigue su posición.

Un simple `sheet(picker())` respeta la presentación nativa predeterminada de cada plataforma.
Las alturas personalizadas en iOS requieren iOS 16 o posterior. En iOS 15, la hoja mantiene
los tamaños mediano y grande del sistema. El diálogo de la plataforma en Android puede mostrar
un tirador, y Material aporta los gestos de arrastre. Los hosts de escritorio mantienen su
comportamiento modal nativo. En escritorio, las aplicaciones también pueden usar una capa
superpuesta dentro de la ventana.

Recompila el host nativo antes de usar hojas configuradas o fuentes en los editores. Para
distribuirlo por OTA, sube el requisito de API del host de la app y apunta a la nueva
compilación de tienda. Los hosts anteriores no saben interpretar los ajustes nuevos.

## Cajón lateral

Vincula el menú y la página a un mismo booleano. Los dos siguen montados cuando se cierra el
menú, así que la página conserva su posición de desplazamiento y su estado local.

%%code 3%%

Los contenedores de escritorio predeterminados son `NSSplitViewController` en AppKit y
`SplitView` en WinUI. Eligen el ancho del panel si no defines `.width(300)`. En iOS, la página
se desliza a un lado para descubrir el menú. Un cajón a pantalla completa extiende los fondos
lisos bajo las barras del sistema y mantiene los controles dentro del área segura. En Android,
el menú se desliza sobre la página y Atrás lo cierra.

Usa `.mode(DrawerMode::Reveal)` o `.mode(DrawerMode::Overlay)` para elegir la misma disposición
en todas las plataformas. Reveal admite una franja permanente con `.rail_width(64)`. Overlay
acepta un color de oscurecimiento con `.scrim(color)`. Usa `.edge_width(24)` para limitar dónde
empieza el gesto de apertura, o `.swipe_enabled(false)` para desactivar el arrastre.
`.on_open_change(...)` comunica los cambios que hace el usuario en el cajón; escribir en el
estado vinculado no lo llama.

Recompila el host nativo y sube el requisito de API del host de la app antes de distribuir un
cajón por OTA.
