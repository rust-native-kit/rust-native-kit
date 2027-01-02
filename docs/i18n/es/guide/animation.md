<!-- english: 0aa1e6ce4e42 -->
# Animación

Movimiento de propiedades, transiciones por etapas e interrupción.

Una vista puede moverse, desvanecerse, girar o cambiar de escala sin que cambie la caja que se midió. Vincula solo los canales que necesites. Los desplazamientos horizontal y vertical van en unidades lógicas, positivos hacia abajo y hacia la derecha. La rotación va en grados. La opacidad se limita al rango de 0 a 1.

%%code 1%%

- Declara las propiedades iniciales antes de montar. A los cambios posteriores se les aplica el último `.animation(rule)` que coincida. `animate(rule, || ...)` tiene prioridad en los canales correspondientes durante un lote síncrono. Un control nuevo o reconectado recibe los valores ya asentados.
- Pasa un `Animatable` directamente a un modificador para poder muestrearlo cuando lo necesites. `get()` lee el destino pedido. `current()` muestrea la última vista nativa conectada, y devuelve el destino si no hay ninguna. `stop()` también mantiene la posición mostrada. Para un arrastre, guarda el origen que devuelve y usa `snap_to(origin + delta)`. Un comando `animate_to` se confirma al final de la expresión, o de forma explícita con `start()`.
- Una línea de tiempo controla los campos a los que hacen referencia sus handles. Los clips consecutivos sobre un mismo valor tienen que enlazar entre sí. Un grupo paralelo termina tras la suma más larga de retardo y duración. Usa `play()`, `pause()`, `resume()` y `reverse()`; `progress(fraction)` para saltar a un punto y pausar, y `cancel()` para congelar sin disparar `on_finish`. `position()` muestrea el progreso cuando lo pides. Una escritura manual se impone al canal correspondiente de la línea de tiempo. Al eliminar la pantalla se retira su temporizador.
- El host se encarga de la interpolación entre los límites. Al repetir una animación, primero se confirman los valores iniciales en un turno aparte de la interfaz. Los temporizadores de las etapas siguen las duraciones nominales. Las curvas exactas, la física de los resortes, la planificación del compositor y la velocidad al soltar varían según el host. Al saltar a un punto se evalúa una curva determinista de Rust. Con el movimiento reducido, los valores llegan al instante a su destino. Un renderer personalizado sin reloj de animación también asienta las líneas de tiempo de inmediato.

Prueba [motion](../../examples/counter/src/motion.rs), [dock](../../examples/counter/src/dock.rs) y [reveal](../../examples/counter/src/reveal.rs) en los hosts escritos en Rust, o en la web con los fragmentos `#motion`, `#dock` y `#reveal`. Los renderers alternativos en Kotlin y C#, que solo procesan comandos, no implementan los hooks de movimiento nativos.

## Tiempos y reemplazo de vistas

`Animation::bezier(0.3, 1.5, 0.5, 1.0).duration_ms(700)` permite que una escala se pase
del valor final y luego se asiente. Los puntos de control horizontales tienen que estar en
0..=1. `sample(fraction)` evalúa la curva normalizada para una prueba o un salto. Un clip
de una línea de tiempo acepta la misma regla con `.using(rule)`. En `Timeline::together`,
da canales distintos a las propiedades simultáneas.

Usa `rust_native::press_motion(button("Open"), 0.96, 120, open)` en un botón que deba
terminar de comprimirse antes de abrir un diálogo. Un toque rápido espera lo que quede de
ese intervalo; mantenerlo pulsado no añade retardo. Las activaciones repetidas durante la
misma compresión se agrupan en una. Si se cancela sin activarse, no se llama a nada. La
activación con el teclado y el movimiento reducido se saltan la espera.

`switch_view(key, build).transition(Transition::fade())` anima los reemplazos mediante la
transición nativa de página. No hay transición en el primer montaje, ni cuando la clave es
la misma, ni con el movimiento reducido. El estado que deba sobrevivir va por encima de
esta región.

En iOS y Android, reemplazar de nuevo una página interrumpe el cambio anterior. En iOS, un
editor con foco también se puede quitar con una condición normal: el host termina la
disposición del reemplazo mientras se cierra el teclado. Deja el selector y cualquier
encabezado permanente fuera de la rama que se reemplaza. Prueba los dos sentidos con las
[comprobaciones de interrupción](../transition-testing.md).

La transición nativa puede recortar en los límites de la región que cambia. Para un
deslizamiento de borde a borde con texto sangrado, da a `switch_view` el ancho completo y
pon el relleno horizontal dentro de cada página que se mueve. Así el texto cruza el margen
al salir. Un margen exterior estrecha el área visible y puede cortar el texto y los bordes
de los botones durante el movimiento.
