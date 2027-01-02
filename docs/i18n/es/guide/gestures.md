<!-- english: 30af491a8b3e -->
# Gestos

Toque, pulsación larga, arrastre, pellizco y cómo se combinan.

`view()`, las filas, las columnas, las capas superpuestas y el lienzo opcional admiten `GestureExt`. Para una acción principal usa un botón, que ya trae foco, teclado y accesibilidad nativos. Un toque o un observador sin procesar no impiden el desplazamiento; un arrastre, un pellizco, un deslizamiento o una rotación reservan su superficie para manipularla. Coloca los controles de entrada nativos fuera de una superficie que capture su movimiento.

%%code 1%%

- El [ejemplo de la estrella](../../examples/counter/src/orbit.rs) usa el mismo árbol de gestos en todos los hosts. Ábrelo con `--orbit` en macOS, `-orbit` en iOS, `screen=orbit` en Android, `--rust --orbit` en Windows y `#orbit` en el navegador.
- Para acciones sencillas usa `.on_tap`, `.on_double_tap`, `.on_long_press` y `.on_drag`. Los tres primeros reciben callbacks sin argumentos. Un segundo toque tiene prioridad sobre el toque simple pendiente. Un arrastre corto no dispara además un toque.
- `together!` permite el reconocimiento simultáneo. `race!` se queda con el primero que gana. `prefer!` espera a las alternativas de mayor prioridad. `sequence! { long_press(), drag() }` empieza a medir el arrastre donde se reconoció la pulsación larga. También pueden participar tus propias implementaciones de `Gesture`. Deja los efectos en `deliver`, para que los candidatos rechazados no hagan nada.
- Los eventos exponen el centroide, la traslación acumulada, la escala, los radianes en sentido horario y la velocidad en unidades lógicas por segundo. Cuando cambia el número de contactos, el cálculo toma una nueva base. Si se mezclan lápiz y dedos, usa `.input(Touch)` para navegar y `.on_pointer` con `PointerKind::Pen` para la tinta. Un observador por punto ve la transformación en esa muestra; un observador por lote ve el resultado tras procesar la entrega nativa.
- Ejecuta `cargo run --release -p rnkit-gesture --example input_cost` para medir solo el reconocimiento en Rust. No incluye el reparto de eventos de la plataforma, la disposición, el pintado ni la latencia de la pantalla.
