<!-- english: 97c9ed744c7d -->
# Disposición

Filas, columnas, tamaños, espaciado, capas y contenido que aparece y desaparece.

Las dos primeras filas usan el aspecto de botón del sistema. La tercera define un relleno de color, un color de título y un radio de esquina sobre el mismo tipo de botón nativo. La interacción y el foco siguen a cargo de la plataforma. El ejemplo usa las mismas restricciones en todas las plataformas. La zona que pinta un control estándar puede ser menor que su rectángulo de disposición.

Usa `.gap()` para separar hermanos, `.padding()` para un relleno interior uniforme en una pila, y `.min_width()` o `.min_height()` para los límites inferiores. Las longitudes son unidades lógicas enteras (pt, dp, DIP o px de CSS). La medición del texto y la colocación final corresponden a cada host. Los tamaños sin especificar usan el tamaño intrínseco del host, y los botones móviles conservan su zona táctil mínima. Por defecto, las pilas centran a los hijos en el eje secundario. Para repartir el espacio sobrante del eje principal, usa hijos con peso.

## Límites de la ventana y de la página

El host da a una fila, columna, capa superpuesta o vista de desplazamiento raíz los límites disponibles de la ventana o la página. Tienen prioridad las dimensiones fijas y un `.viewport(width, height)` explícito. Usa `.intrinsic()` para que un contenedor raíz conserve el tamaño de su contenido. Las pilas anidadas y los controles sueltos mantienen su tamaño normal.

%%code 1%%

El contenido de una pantalla evita por sí solo el reloj, el indicador de inicio y los recortes, y su fondo llega hasta los bordes. El contenido de arriba conserva al menos 16 unidades lógicas a cada lado, y un margen inferior del sistema de 34 puntos produce 34 puntos de relleno inferior. Pon `.edge_to_edge()` en el contenedor exterior para llenar toda la pantalla, por ejemplo con un mapa o una foto. En un `stack!`, las capas con `.fill()` llegan a los bordes y el contenido de cada una respeta el área segura.

Para colocar los bordes tú mismo, aplica `.safe_area()` a una fila, columna o capa superpuesta, o elige los bordes con `.safe_top()`, `.safe_bottom()` y `.safe_horizontal()`. Una pantalla que empieza con uno de ellos, o que lee `environment().safe_area()`, no recibe relleno automático. Aplica cada borde una sola vez en cada camino del árbol de vistas. Los hosts incrustados y las presentaciones nativas pueden haber reservado ya ese espacio. Android, antes de la API 30, mantiene el ajuste de ventana del sistema.

El teclado en pantalla sigue una política distinta de la de las áreas seguras. Usa
[`.keyboard_overlay(|| true)`](text-input.md#the-keyboard-on-a-phone)
en la pila raíz para que la página conserve toda su altura mientras se escribe.

Al cambiar el tamaño, el host mide y coloca las mismas vistas. Para un desplazamiento vertical con pie, usa `scroll_view(col! { body, view().grow(1), footer }.fill())`. La columna llena un área visible corta y se desplaza cuando el contenido necesita más espacio. Usa una propiedad reactiva para el espaciado, y reserva `switch_view` para los cambios de estructura. Si usas las dimensiones de la ventana como clave de un formulario, sus campos nativos se pierden con cada cambio de tamaño.

### Mantener el ancho de una página tras una recarga

La [página inicial](../../tools/rnkit-build/templates/app/src/components/page.rs) pone 20
unidades de relleno a cada lado. Dentro del relleno, `.fill_width().max_width(480)` deja que el
contenedor defina el ancho desde la primera pasada. Un botón con `.fill_width().height(52)`
sigue a la página cuando la ventana cambia de tamaño. También funciona dentro de un panel más
pequeño.

La primera llamada a `environment().width()` puede devolver cero antes de que el host comunique
su tamaño. Un `.width(...)` fijo calculado en ese momento se queda con el valor inicial. Lo mismo
pasa con `.bind_width(...)` y `.bind_dimensions(...)` cuando `rust_native::LIVE_SIZING` es false,
como ocurre con el código de pantalla que se ejecuta en la VM de desarrollo o de actualización.
Las compilaciones directas para macOS, WinUI y el navegador admiten tamaños vinculados en vivo.
Para una página redimensionable en todos los hosts, usa llenado, relleno y tamaños máximos
nativos.

### Actualizar proyectos antiguos

En los proyectos generados antes de la 0.1.7, fusiona la [configuración de la actividad de Android](../../tools/rnkit-build/templates/hosts/android/src/main/AndroidManifest.xml) para que la actividad siga viva al girar. Conserva el [fondo raíz de iOS](../../tools/rnkit-build/templates/hosts/ios/App.swift) si ya está definido. Un [host web](../../tools/rnkit-build/templates/hosts/web/index.html) personalizado necesita una raíz con límites y `viewport-fit=cover` para el contenido de borde a borde.

## Hijos

Usa `.fill()`, `.fill_width()` y `.fill_height()` para estirar dentro de un padre con límites. Una capa llena el espacio interior al relleno del padre y a sus propios márgenes. En una columna usa `.fill_width()`, y en una fila, `.fill_height()`. Usa `.grow(1)` para compartir el eje principal con los hermanos. Un ancho, un alto o un mínimo explícitos que pongas después anulan el llenado en ese eje. Si ya había un mínimo cuando añades el llenado, se conserva. Consulta [llenado y límites fijos](../../scripts/layout/README.md#fill-and-fixed-bounds).

El [selector de color](../../examples/counter/src/swatches.rs) usa `.align(Align::End)` en una fila para alinear abajo. En una columna, el inicio y el final siguen la dirección de lectura. `.padding_x(8)`, `.padding_y(12)` y `.padding_edges(start, top, end, bottom)` funcionan en pilas y capas superpuestas. En cada borde vale la última asignación. El relleno se mide por dentro del borde dibujado.

La [vista previa de lectura](../../examples/counter/src/spacing.rs) cambia el espaciado, el relleno uniforme y el tamaño de la letra sin perder su campo de texto nativo. Una longitud fija no necesita suscripción. Cuando cambia el estado, al host solo se le envía la disposición o el estilo afectados.

Los tres contenedores aceptan relleno fijo o reactivo. Vincula el mismo valor a todos los bordes con `.padding(edge)`, ajusta un eje con `.padding_x(edge)` o mezcla valores con `.padding_edges(edge, 6, move || edge.get() + 4, 10)`. Cada ajuste posterior reemplaza al anterior en los bordes afectados. Mira el [ejemplo de márgenes en vivo](../../scripts/layout/insets.rs).

%%code 2%%

`view()` crea un contenedor vertical. Las [pruebas de aspecto](../../crates/rust-native-kit/tests/appearance.rs) prueban este patrón con un fondo reactivo. Los cambios de color actualizan la superficie existente. Si un lote termina con el color original, no se emite ninguna actualización de pintura.

%%code 3%%

La prueba de navegador comprueba tres tamaños de área visible y fuentes raíz de 16, 20 y 32 píxeles CSS. En macOS también ejecuta el comando de medición de AppKit que aparece abajo y compara los 13 rectángulos de alineación con el tamaño de fuente predeterminado. Los centros y anchos de las etiquetas tienen una tolerancia de media unidad. Las alturas de línea, que dependen de la fuente, tienen que caber en sus filas. Esta comparación usa rectángulos lógicos y no mide los tiempos de fotograma.

%%code 4%%

## Filas y columnas con pesos

%%code 5%%

Da a la fila un ancho con límite, o a la columna un alto con límite. Los elementos sin peso conservan su tamaño intrínseco o explícito. `spacer()` ocupa una parte. Pon `.grow(weight)` al final en cualquier hijo directo de una fila o columna. Con cero, el hijo queda sin peso. En el segundo ejemplo, las 258 unidades restantes se dividen en 86 y 172. Cuando el espacio es escaso, un mínimo o las restricciones del control nativo pueden alterar el reparto. Para una distribución proporcional, no especifiques la longitud del eje principal. Los modificadores de tamaño en un `#[component]` se aplican a su control raíz y no añaden una vista padre.

Los mecanismos nativos son restricciones proporcionales de Auto Layout, pesos de LinearLayout en Android, pistas de Grid en WinUI y flex en CSS. Las pilas simples de WinUI siguen usando StackPanel. Abre el [ejemplo](../../examples/counter/src/shares.rs) con `--shares`, o `#shares` en la web. Hace falta un adaptador a juego. El bit 6 de los indicadores de disposición pone un peso en la palabra de márgenes, y el bit 7 marca la pila padre.

## Contenido condicional

%%code 6%%

Usa `when(condition, build)` para mostrar u ocultar una vista. Sin `otherwise`, la región vacía mantiene el espacio entre hermanos que la rodea.

Da a la región un tamaño en **los dos ejes** cuando su contenido incluya un panel con
desplazamiento. Sirve una longitud fija, una longitud vinculada, el llenado o una parte
ponderada del padre. Un mínimo por sí solo todavía deja crecer el contenido. RNKit pasa el área
visible resultante a la rama activa de `when` o `switch_view`, y respeta las longitudes
explícitas de los hijos y `.intrinsic()`. En este ejemplo, solo la zona de desplazamiento ocupa
la altura restante.

%%code 7%%

En los hosts con tamaños en vivo, el ancho vinculado de arriba elimina el espacio reservado. En
los que solo leen el ancho inicial, pon la estructura que cambia dentro de una región con clave.
Para un conjunto grande de datos, usa `list`, que reutiliza las filas visibles.

Usa `switch_view` para mostrar la vista que corresponde a un valor, como la página elegida o el ID de un registro.

%%code 8%%

La región llama al builder una vez con el valor actual. Mientras el valor sea igual, conserva el mismo hijo, con sus campos de entrada y su estado local. Cuando cambia, elimina ese hijo y construye uno nuevo. El estado compartido, como el borrador de arriba, va fuera del builder. Al volver al valor anterior se crea un estado local nuevo. Para mantener vivas varias pantallas, usa `tabs()`.

El runtime evalúa los selectores de los padres antes que los selectores y las escrituras de los hijos. Si un lote vuelve a la misma clave, los controles quedan intactos. Los valores que deben actualizarse sin reemplazar nada se leen dentro de closures de propiedades. Mira [regions](../../examples/counter/src/regions.rs) y ejecuta `cargo run --release -p counter --example region_cost` para medir por separado la parte de Rust.

## Hijos superpuestos

%%code 9%%

`stack!` coloca al primer hijo al fondo. Su contenedor nativo se ajusta al hijo más grande en cada dimensión, más el relleno, dentro del tamaño mínimo declarado y del espacio disponible. La posición predeterminada es el centro. Define una posición común con `.align()`, y usa `.at()` en un hijo para cambiar la suya. Los componentes pasan la colocación al primer control nativo sin añadir un envoltorio. Si necesitas flujo y separación, usa `row!` o `col!`.

| Inicio | Centro | Final |
|---|---|---|
| TopStart | Top | TopEnd |
| Start | Center | End |
| BottomStart | Bottom | BottomEnd |

El inicio y el final siguen la dirección de lectura. Son nueve posiciones discretas. La plataforma se encarga de medir y de determinar qué vista recibe el toque. Un hijo puede tener además un comportamiento propio de la plataforma: controles desactivados, una posición z personalizada o una vista nativa que intercepta la entrada.

## Posiciones precisas en una pila

%%code 10%%

- Aplica el tamaño, la pintura y los manejadores de eventos antes que los modificadores de capa. El resultado va directamente en `stack!` o en `.child()` de una capa superpuesta.
- `.inset().start(8).top(6).end(8).bottom(4)` reserva espacio alrededor de un hijo. Los bordes que omitas valen cero. Estas longitudes lógicas enteras cuentan para el tamaño medido del padre. En cada borde vale la última asignación.
- `.offset(dx, dy)` añade una traslación física después de la alineación. Una x positiva va a la derecha y una y positiva, hacia abajo. Varios offsets se suman. `.offset_by(move || (dx.get(), dy.get()))` vincula la traslación al estado.
- `.position(x, y)` alinea la esquina superior izquierda del hijo con la esquina superior izquierda física del área de contenido y suma la traslación indicada. El origen incluye el relleno del padre y los márgenes del hijo. Sigue a la izquierda en las disposiciones de derecha a izquierda. El tamaño del control nativo sin desplazar sigue contando en la medición; el movimiento no cambia el tamaño medido, así que reserva espacio para todo el recorrido. El recorte y los toques fuera del padre dependen del host.
- `.position_by(move || point.get())` acepta un closure que devuelve un `Point` o un par de coordenadas. Los dos ejes se actualizan a la vez. Las coordenadas son unidades lógicas `f32` finitas con signo, y el host puede redondearlas a su cuadrícula de píxeles. Los valores no finitos y el desbordamiento provocan un panic al construir. Si el punto es igual, no se escribe nada en el host.
- El [ejemplo](../../examples/counter/src/overlay.rs) mueve un botón al activarlo en todas las plataformas. En el navegador, el botón muestra además la captura nativa del puntero en un control que también se activa con el teclado. Para una superficie personalizada en todas las plataformas, consulta [Gestos](gestures.md). AppKit actualiza las restricciones de posición existentes, UIKit usa una transformación de la vista, Android y WinUI definen la traslación y el navegador usa `translate` de CSS.

El [ejemplo de superposición](../../examples/counter/src/overlay.rs) prueba dos controles pequeños encima de un botón grande de restablecer. Abre el ejemplo de AppKit con `cargo run --locked -p counter --example macos -- --layers`, añade `#layers` a la URL del contador web o inicia el contador de iOS con `-layers`. En Android, `python3 examples/counter/hosts/android/check.py emulator-5554 --layers` comprueba las tres vías con el APK de depuración instalado. En Windows, ejecuta el contador con `--layers --check` y otra vez con `--rust --layers --check`.

Para quienes escriben adaptadores: `Kind::Overlay` usa el opcode de creación 10. Usa `Command::wire_tag()` para el transporte. El nibble alto es 0 fuera de una capa superpuesta, 1–9 para la alineación lógica, 10 para la esquina superior izquierda física o 15 para un hijo con márgenes. El código 15 añade el byte de alineación y cuatro longitudes u16 little-endian (inicio, arriba, final, abajo) después de la palabra de disposición existente y antes del marcador de texto del campo. El opcode 11 escribe x e y como f32 little-endian. Los renderers personalizados tienen que implementar `set_translation`. Usa `..Default::default()` en los literales de `Layout` para dar a `placement` e `insets` su valor predeterminado. Recompila los hosts de comandos de Android y Windows junto con la biblioteca de Rust. El método de creación de JNI sin lotes también recibe una palabra de márgenes.

## Títulos largos e ilustraciones

El [perfil](../../examples/counter/src/profile.rs) mantiene un avatar de 40 unidades y una acción de
64 unidades en una fila de 268. Dos separaciones de 10 unidades dejan un hueco de 144 para el
título. El host puede dibujar menos de 144 unidades de texto en ese hueco. El texto completo se
conserva en la etiqueta original.

%%code 11%%

El texto ocupa tantas líneas como necesite. Usa `.lines(1)` para una sola línea, `.ellipsis()` para terminarla
con puntos suspensivos, y un ancho explícito o una parte de una fila
con límites para que los cortes sean predecibles. Un `TextStyle` nuevo empieza con 17 unidades
lógicas, centrado y con peso normal. Usa `.text_style(move || ...)` para cambiar
varias propiedades con una sola escritura nativa. Las métricas de la fuente, la escala y los
pesos disponibles dependen del host.

El texto admite directamente `.background`, `.padding`, `.radius` y `.border`, como en `text("New").padding(6).radius(8).background(ACCENT)`. También admite un color translúcido: `.background(Color::WHITE.opacity(0.6))`.

Usa `.vertical_align(Align::Start)`, `Align::Center` o `Align::End` para colocar el bloque de
líneas dentro de una etiqueta alta. Por ejemplo,
`text("Title").dimensions(192, 64).vertical_align(Align::End)` coloca el texto abajo.
`.text_align(TextAlign::Start)` controla por separado el borde inicial de cada línea. Cambiar el
límite de líneas mantiene la altura explícita de la caja. Un `TextStyle` reactivo puede cambiar
los dos ejes sin volver a montar la etiqueta. El host sigue midiendo y dibujando los glifos.

La [portada](../../examples/counter/src/covers.rs) envuelve dos etiquetas con estilo en una sola
acción accesible. Los contenedores admiten un degradado lineal de dos colores, un borde interior
y elevación. Un borde de 2 con un relleno de 16 sitúa el comienzo del área de contenido 18
unidades hacia dentro del borde exterior. Una sombra no agranda la disposición ni la zona de la
acción. Cómo se dibuja y se recorta depende de la plataforma.

%%code 12%%

Un closure de degradado puede devolver `None` para dejar ver el fondo. Mientras un degradado
cubre el relleno, el closure del fondo no se evalúa. El ejemplo alterna entre ambos sobre los
mismos controles. Abre `#profile` o `#covers` en el ejemplo web para probarlos.

## Limitar un grupo dentro de su padre

Usa `.fill_width().max_width(380)` en un formulario que aproveche un padre estrecho y deje de
crecer en un escritorio ancho. Las dimensiones máximas limitan el tamaño propuesto. Si entran en
conflicto con un mínimo explícito, gana el mínimo. `.aspect_ratio(3, 2)` expresa la proporción
entre ancho y alto. Fija un solo eje cuando el otro deba seguirlo; dos ejes fijos tienen
prioridad.

%%code 13%%

`fit_box` usa el rectángulo que le asigna el padre. Escala todo el diseño de manera uniforme
desde su centro, incluidos los desplazamientos y el texto. Dale un área con límites, como una
capa superpuesta o un hueco que crece. Usa `.scale()` para un movimiento visual que deba dejar
intacta la caja original.

`.hit_test(false)` deja pasar la entrada del puntero a través de todo el subárbol decorativo. El
fondo de un modal debe seguir siendo interactivo si tiene que bloquear la pantalla de debajo.
Los cuatro radios van en sentido horario desde la esquina superior izquierda. Los argumentos de
la sombra son el color, el desenfoque, el desplazamiento horizontal y el vertical. Los
desplazamientos positivos van a la derecha y hacia abajo. Las esquinas continuas usan la curva
del host donde existe, y esquinas redondeadas normales en los demás casos. La forma y el recorte
de las sombras dependen del compositor del host. Evita recortar la misma capa que dibuja una
sombra exterior.

Para estas opciones, usa los renderers nativos incluidos o el puente de VM versión 7. El antiguo
stream compacto `encode` no transporta los campos de disposición adicionales, los radios por
esquina ni las sombras personalizadas.
