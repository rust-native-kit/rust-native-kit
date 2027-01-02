<!-- english: 15ccfff3ecf4 -->
# Desplazamiento

La vista de desplazamiento de la plataforma, su posición y sus gestos.

Usa `scroll_view(content)` para un formulario, una tarjeta o una barra de herramientas ya construidos. Contiene un solo hijo, y la plataforma se ocupa de la medición, los gestos y la inercia. El área visible predeterminada mide 300 × 192 unidades lógicas, es vertical y muestra los indicadores. Elige un tamaño positivo y con límites con `.viewport(width, height)`. Para una colección grande, usa [list](lists.md), que ya se desplaza y recicla las filas.

%%code 1%%

- `.on_scroll` comunica los valores `offset` y `max_offset` que cambian, en unidades enteras y dentro de los límites. `progress()` devuelve una fracción de 0 a 1, o 0 si no hay recorrido. `.on_reach_start` y `.on_reach_end` se disparan una vez cada vez que se llega al borde. Empezar en cero o no tener recorrido no activa la paginación. Los avisos nativos de desplazamiento son opcionales; los callbacks de borde también los activan.
- Pide `.handle()` dentro de una pantalla o un componente antes de mover la vista. Las llamadas repetidas devuelven el mismo handle. Usa `scroll_to(offset)`, `scroll_to_start()` o `scroll_to_end()` para saltos inmediatos. En un lote, el último destino se aplica después de escribir el contenido. Un handle deja de actuar cuando se elimina su propietario.
- En iOS y Android, un `scroll_to_end()` vertical mantiene a la vista el último elemento cuando el
  teclado cambia la altura del área visible. Deja de hacerlo si el usuario se desplaza o si pides otra
  posición. Para los mensajes nuevos, vuelve a pedir el final después de actualizar el contenido. Una
  vista de desplazamiento normal empieza arriba. Mira la [comprobación de disposición móvil](../../scripts/layout/README.md#keep-the-end-of-a-conversation-visible-on-a-phone).
- El [ejemplo completo](../../examples/counter/src/scroll.rs) usa una barra de herramientas horizontal dentro de un contenido vertical. Salta al último día y pulsa el botón de guardar superpuesto para cambiar su paleta y su forma. Android guarda además las dos posiciones al reemplazar la Activity. El comportamiento de los gestos anidados en el mismo eje depende de la plataforma.
- Ejecuta `cargo run --locked -p counter --example macos -- --scroll`, abre `#scroll` en el sitio del contador o inicia el contador de iOS con `-scroll`. Con el APK de depuración instalado en Android, usa `python3 examples/counter/hosts/android/check.py emulator-5554 --scroll`. En Windows, ejecuta tanto `--scroll --check` como `--rust --scroll --check`.

Un botón dentro de una vista de desplazamiento se muestra pulsado al instante en iOS y Android, y deja de estarlo cuando el dedo empieza a desplazar. En iOS, `delays_content_touches(true)` recupera la breve espera de UIKit, y `can_cancel_content_touches(false)` impide que la vista de desplazamiento cancele un control que ya sigue un toque. Un gesto rápido puede empezar y terminar dentro de un mismo control: el reconocedor nativo de arrastre se resuelve antes de entregar el final del toque, para que no se active el botón sin querer.

## Pedirlo desde una vista interior

Una fila no siempre conoce el handle de la vista de desplazamiento que la rodea. Estos modificadores se lo piden a la más cercana, que también puede ser la que trae una hoja con altura.

%%code 2%%

| Modificador | Efecto |
| --- | --- |
| `.reveal(when)` | Desplaza lo mínimo para que la vista se vea, cada vez que `when` pasa a true. Espera a que la vista tenga su sitio, así que funciona con una fila recién añadida. |
| `.hold_scroll(when)` | Mantiene quieto el contenido mientras `when` sea true, aunque ya haya un dedo apoyado. Úsalo para una fila que se arrastra con el dedo. |
| `.scroll_to_start_on(value)` | Vuelve al principio cada vez que cambia `value`. Úsalo cuando otra página ocupa el lugar del contenido. |

Sin una vista de desplazamiento alrededor, no hacen nada. En Mac y Windows no hay dedo que retener, así que `.hold_scroll` no tiene efecto.

## Deslizar para actualizar

`.refresh(refreshing, load)` permite tirar del contenido hacia abajo. Entonces se ejecuta `load`, y la plataforma muestra su propio indicador de actividad mientras `refreshing` sea true.

%%code 3%%

| Plataforma | Qué ve el usuario |
| --- | --- |
| iOS | el control de actualización del sistema |
| Android | el swipe-to-refresh de AndroidX alrededor de la vista de desplazamiento |
| macOS, Windows, Web | nada: no tienen este gesto y `load` nunca se ejecuta. Ofrece un botón. |

Lo tienen un `scroll_view` vertical y una [`list`](lists.md#pull-to-load-again).

## Cambios en los adaptadores de desplazamiento

Recompila los hosts nativos con la biblioteca de Rust correspondiente. Los renderers personalizados implementan `Renderer::scroll_to` y tratan `Kind::Scroll`. Los transportes de comandos de Android y Windows usan el opcode de creación 12. Su campo gap, que no se usaba, contiene en los bits 0–4 la orientación horizontal, los indicadores, la observación, el desplazamiento anidado de Android y el encadenamiento de Windows. Los bits 5–6 codifican el overscroll de Android: predeterminado, siempre, si el contenido se desplaza o nunca. El opcode 13 lleva una posición i64 little-endian, donde -1 elige el final. Envía el movimiento observado mediante `Connections::scrolled` y llama a `save_scroll` antes de reconectar un host reemplazable, también para los paneles que no se observan. Restaura las posiciones después de conectar a todos los hijos. Quienes usan `Attributes::foreground` directamente en controles de bajo nivel ahora tienen que pasar `Some(Prop::Fixed(color))` o una propiedad dinámica.
