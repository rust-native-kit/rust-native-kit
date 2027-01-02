<!-- english: 8253f896debc -->
# Controles

Los controles incluidos, los botones con iconos y su aspecto.

## Cómo se ve un control antes de darle estilo

Un control no dibuja nada que no hayas pedido. `button("Save")` y `text_field()` son texto simple de 17 unidades en todas las plataformas, sin la caja, el subrayado, el relleno ni el color que añadiría cada sistema. De la interacción se sigue encargando el control del propio sistema.

%%code 1%%

Un botón con fondo, borde, degradado o sombra recibe 16 unidades de espacio a los lados del título y 10 arriba y abajo. Cámbialo con `.padding(...)`, o quítalo con `.padding(0)`. Si una dimensión tiene un tamaño exacto, no se le añade espacio.

Un interruptor, un deslizador o una barra de progreso necesitan una forma para verse. Todas las plataformas usan la misma, en gris neutro. Cambia su color con `.tint(...)`.

iOS fija las proporciones de su interruptor, así que ahí puede quedar un poco más estrecho o más bajo que 44 × 24.

## Opciones y selectores nativos

%%code 2%%

| | iOS | macOS | Android | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `checkbox` | `UIButton` con el símbolo del sistema | `NSButton` | `CheckBox` | `CheckBox` | `input` |
| `radio` | `UIButton` con el símbolo del sistema | `NSButton` | `RadioButton` | `RadioButton` | `input` |
| `select` | `UIButton` con un `UIMenu` | `NSPopUpButton` | `Spinner` | `ComboBox` | `select` |
| `date_picker`, `time_picker` | `UIDatePicker` | `NSDatePicker` | `Button` con el diálogo del sistema | `DatePicker`, `TimePicker` | `input` |

Son los controles de cada sistema, así que su forma varía. Para que un menú de selección o un selector tenga una caja a tu gusto, añade `.border`, `.radius`, `.background` y `.padding`. `.tint(...)` da color a la parte activa donde el sistema lo permite. macOS mantiene su color de acento en las casillas.

## Cuadrículas

Usa una cuadrícula sin clave para una sección pequeña de una página. Una cuadrícula con claves tiene su propia área visible y construye solo las filas que se piden. [Los dos ejemplos](../../examples/counter/src/grid.rs) usan el mismo renderer de celdas.

%%code 3%%

- La cuadrícula define las dimensiones de las celdas. Hazlas lo bastante grandes para la zona táctil mínima del control nativo. Cada host mide las filas y alinea la última, si está incompleta, al inicio lógico.
- Las cuadrículas con claves guardan los datos y un índice de claves de toda la colección. Usa el handle para añadir, reemplazar o desplazarte hasta una clave. Con `try_render` puedes tratar una geometría no válida o claves duplicadas sin un panic.
- `width`, `height`, `size` y `dimensions` piden dimensiones fijas. Un `min_width` o `min_height` posterior devuelve ese eje a la medición nativa, con un límite inferior. Las unidades son pt, dp, DIP o px de CSS lógicos.

%%code 4%%

- `spinner()` es el indicador de actividad de la plataforma: `UIActivityIndicatorView`, un `NSProgressIndicator` que gira, un `ProgressBar` indeterminado en Android, un `ProgressRing` de WinUI y un anillo de CSS en el navegador. Gira mientras está en pantalla, así que muéstralo con `when` mientras se carga algo. `.large()` es el mayor de los dos tamaños, `.tint(color)` es su color y `.label("Loading messages")`, lo que dice un lector de pantalla. AppKit dibuja su anillo solo en el color del sistema.
- Los textos que se pasan a `switch`, `slider` y `progress` son etiquetas de accesibilidad. Los rótulos visibles se ponen aparte. Los valores numéricos son pasos enteros. Un manejador de cambios vinculado pasa a encargarse de escribir el estado; si no lo cambia, la edición se rechaza y el control vuelve a su valor. En los controles interactivos sin vincular, usa `initial`.
- `text_area` usa el mismo modelo de edición que `text_field`. Su área visible con desplazamiento mide 240 × 112 por defecto. AppKit usa un NSTextView dentro de un NSScrollView; UIKit, un UITextView; Android, un EditText; WinUI, un TextBox, y la web, un textarea. El texto que WinUI envía a Rust usa LF.
- En escritorio, inicia el contador con `--grid`, `--gallery`, `--levels` o `--notes`. En iOS usa un solo guion; en Android, el nombre de la pantalla, y en el navegador, un fragmento de URL. Las cuadrículas virtuales necesitan la vía de controles en Rust en Android y Windows.
- Recompila los hosts junto con la biblioteca. El [formato de comandos](../../crates/rnkit-renderer/src/commands.rs) usa la etiqueta 15 antes del id y un opcode extendido. Los códigos 16–18 crean los tres controles de valor, el 19 establece el valor y el 20 crea el editor multilínea.

## Botones con iconos y otro contenido

`button` acepta un título, un icono o cualquier vista que no lleve dentro otro control.

%%code 5%%

- `icon` es una imagen de la que solo cuenta la forma. Mide 24 unidades por lado si no defines `.size(...)`.
- El `foreground` del botón da color a todos los textos e iconos que contiene. Si uno tiene su propio `foreground`, lo conserva. Lo mismo ocurre con los colores de `pressed`, `hovered`, `focused` y `disabled`.
- El texto del interior da nombre al botón para los lectores de pantalla. A un botón sin texto, ponle nombre con `.label("Save")`.
- Un botón con título es el botón con título de la plataforma. Con una vista dentro, es el mismo botón nativo con tu contenido en lugar del título.

Una tarjeta entera puede ser un solo botón:

%%code 6%%

- `.on_press` atiende la activación nativa, también la del teclado y la de accesibilidad. Al mover el dedo para desplazarse, el estado de pulsado puede quitarse sin que se active nada. Usa `.enabled(false)` o `.enabled(move || can_open.get())` para desactivar el botón.
- `.on_interaction` es opcional. Comunica un `PressState` cada vez que cambia si está pulsado, con el puntero encima o con el foco. Úsalo para mover otra cosa a la vez que la pulsación, y deja la acción en `.on_press`.
- Un botón no puede contener otro botón, un campo de texto ni una vista de desplazamiento. Montar uno provoca un panic, aunque sea a través de un componente. Para una tarjeta con un botón de favorito aparte, coloca los dos como hermanos en un `stack!`.
- AppKit y UIKit usan subclases de botón. Android usa un FrameLayout que admite clics y foco, con la clase de accesibilidad de botón. WinUI usa un Button con Content propio. El navegador monta un `<button>` con un hijo inerte. El [ejemplo](../../examples/counter/src/press.rs) y las [pruebas del runtime](../../crates/rust-native-kit/tests/button_content.rs) cubren el contenido, los colores y los nombres.

Para quienes escriben adaptadores: `Kind::Pressable` es un botón con contenido. Usa el opcode de creación 14, y el bit 0 del gap activa los informes de interacción. El comando de texto actualiza el nombre accesible y deja intacto al hijo.

## Aspecto personalizado y estilos web

Pasa un valor, o un closure que lea el estado, a `.background`, `.foreground` o `.radius` en los controles que admitan esa propiedad. El radio se aplica a un fondo explícito. Un único vínculo de pintura combinado actualiza la superficie existente y omite los resultados que no cambian. Los estilos constantes no necesitan suscribirse al estado. Mira las [pruebas de pintura](../../crates/rust-native-kit/tests/appearance.rs). Para el comportamiento propio de una plataforma, usa las opciones de plataforma. Los hosts directos también pueden exponer el objeto nativo mediante [with_native y bind_native](../native/index.md).

En las vistas que implementan `SizeExt`, `.web(...)` se aplica al elemento real. En las demás plataformas se comprueban los tipos del closure, pero no se ejecuta su cuerpo. Las llamadas estáticas `.class`, `.attr` y `.css` añaden clases, establecen un atributo de texto de confianza o una propiedad CSS en línea. Usa `.class_if` para una clase condicional, `.attr_by` para un atributo de texto y `.css_by` para un estilo en línea que depende del estado. Los valores vinculados se actualizan por separado. Cada propiedad en línea debe tener un solo responsable, porque una pintura nativa posterior puede volver a escribirla.

%%code 7%%

Los fondos, los colores de primer plano, los radios y los bordes de botón pintados aceptan variables CSS. Los valores de Rust son los de reserva. Estas variables las heredan los descendientes: limítalas al selector que te interesa, o restablece una con `initial` para usar el valor de Rust.

%%code 8%%
