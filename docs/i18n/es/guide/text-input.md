<!-- english: 8a1a2fbd1341 -->
# Entrada de texto

Campos de una línea, la tecla Intro, el foco y la selección.

El [ejemplo de los campos](../../examples/counter/src/lib.rs) monta dos campos de texto nativos. El primero lleva los cambios a Rust automáticamente. El segundo deja que la app acepte o rechace cada valor nuevo.

%%code 1%%

Si hay a la vez `.value` y `.on_change`, el manejador escribe el valor aceptado. Si no cambia el estado, se restaura el valor anterior. Sin `.value`, el campo guarda su propio texto. El foco, la selección y el texto en composición son de la plataforma. Durante la composición, el runtime aplaza las escrituras en el campo que se edita, y no devuelve al control el texto que acaba de aceptar.

Ejecuta `cargo test --locked -p rust-native-kit --test input` para el contrato del runtime. Ejecuta `cargo run --locked -p counter-native --example appkit_input` en una sesión gráfica de macOS para la comprobación de AppKit. En Xcode, usa el argumento de inicio `-fields` o ejecuta `CounterUITests/testFields`. En Android, inicia `dev.rnkit.CounterActivity` con `--es screen fields --es mode rust`. El APK de depuración admite las tres sondas de entrada de `check.py --fields`, con el número de serie del emulador antes de la opción. En Windows, usa `--fields` con cualquiera de los dos hosts. Abre [el formulario en el navegador](http://127.0.0.1:4173/#fields) después de compilar el ejemplo web.

Las comprobaciones de geometría usan los ajustes de fuente predeterminados. Miden los dos marcos lógicos de 220 × 48 y la distancia entre sus bordes superiores (94 unidades lógicas, con una tolerancia de dos por el redondeo y las alturas de línea nativas). La tipografía del sistema y los adornos de los controles varían.

## Intro en un editor de una línea

%%code 2%%

`on_submit` recibe el texto confirmado como un `&str` prestado cuando el editor nativo de una línea
activa su acción de Intro. Funciona también sin vincular un estado. Mientras el editor tenga texto en
composición, confirmar un candidato no envía nada a través del runtime. Un campo vinculado usa el valor
que aceptó su manejador de cambios. Llamar a `set` o mover el foco no envía. El callback decide si borra
el borrador. Un `text_area` mantiene el salto de línea nativo. En la
[conversación](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs) tienes un botón de
enviar y una acción de teclado que comparten la misma validación.

## Contraseñas

`text_field().secret()` oculta lo que se escribe e indica a la plataforma que es una contraseña. El valor, `on_change`, `on_submit` y el handle funcionan como en cualquier otro campo.

%%code 3%%

Úsalo para una sola línea. Guarda el valor con `device::secrets` o en un [servicio nativo](api-functions.md#open-a-native-service-once), no en `device::storage`.

## Foco y selección

[La pantalla del foco](../../examples/counter/src/focus.rs) pasa de un campo de una línea a una nota. Toma una copia del handle del campo antes de poner la declaración en un contenedor.

%%code 4%%

`text_area()` ofrece el mismo handle. `select_all()` pide el foco y selecciona el valor confirmado, sin tocar una composición IME activa. `blur()` libera este campo solo si tiene el foco. Que se vea el teclado depende de la política del host. Para el foco inicial, pídelo en `on_appear`. Un handle no mantiene vivo su control: las llamadas antes de montar o después de quitarlo se descartan. `is_attached()` incluye las páginas conservadas, pero el runtime descarta los comandos a una página que está oculta cuando se envían.

Tocar o hacer clic en el fondo de una ventana o una hoja de RNKit quita el foco del editor; no hace falta
ningún manejador en la pantalla. Un toque dentro del editor mantiene el foco. Tocar otro editor se lo
pasa, y un botón puede actuar al primer toque. En móvil, arrastrar para desplazarse no cuenta como toque.
En la web, los cambios de foco los gestiona el navegador.

`selection(answer)` indica qué parte del texto está seleccionada, y `select(range)` la define. Las dos cuentan en bytes del texto confirmado, como un rango de un `String`. Un rango vacío es la posición del cursor, y `None` significa que nadie ha entrado todavía en el campo. El campo primero confirma la composición y comunica lo que se escribió, así que el rango siempre encaja con el valor que tiene tu estado.

%%code 5%%

Dentro de un lote, primero se aplican los cambios de contenido. Después se ejecutan las acciones de los campos en el orden de las llamadas, incluidas varias peticiones al mismo campo. Al reconectar un host se restaura el contenido sin repetir esas acciones. Para un control personalizado, usa `rust_native::command_handle::<ActionType>()`, conecta el receptor a los atributos del control e implementa la acción en el renderer nativo. El transporte de bytes admite los comandos de campo incluidos. Los datos propios de Rust necesitan un host gestionado por Rust. Ejecuta `cargo test --locked -p rust-native-kit --test commands` para comprobar la vida útil y la entrega.

Si al enviar una hoja se abre una página con un editor, pide el foco en el `on_appear` del editor nuevo.
Llamar antes a `blur()` puede hacer que el teclado empiece a cerrarse. En iOS, RNKit puede traspasar el
foco antes de liberar la hoja si los dos cambios llegan en la misma actualización y UIKit acepta al nuevo
destinatario. Una respuesta de red posterior, otro tipo de teclado o un cierre interactivo todavía pueden
producir una transición de teclado aparte. Comprueba los [fotogramas intermedios](../transition-testing.md),
además del foco final.

## El teclado en un teléfono

Por defecto, la raíz se encoge a la zona que queda por encima del teclado en iOS 17 y posteriores y en la
actividad de Android. Así, un botón inferior sube. Un `.safe_bottom()` explícito o un relleno inferior
todavía pueden dejar espacio entre el botón y el teclado. Un formulario largo puede usar un `scroll_view`.

Para que la raíz conserve toda su altura mientras se escribe, usa `.keyboard_overlay` en el `stack!` más
externo. El teclado puede tapar el botón inferior, así que ofrece una manera de enviar o de cerrar el
teclado desde el editor.

%%code 6%%

El closure puede leer estado reactivo para elegir una política por página. Este ajuste no afecta al teclado
dentro de una hoja presentada. Los hosts de iOS anteriores ya usan la altura completa. Los de escritorio y
la web lo ignoran.
