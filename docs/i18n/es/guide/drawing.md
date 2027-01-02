<!-- english: bce672f27763 -->
# Dibujo

Trazados vectoriales en un lienzo, con entrada de puntero y lápiz.

Activa la feature `canvas` de `rust-native-kit` en el crate de las pantallas y en el host nativo correspondiente. La [postal](../../examples/counter/src/ink.rs) se abre con `--ink` en macOS, `-ink` en iOS, `screen=ink` en el host de Android en Rust, `--rust --ink` en Windows y `#ink` en la web.

%%code 1%%

- Las coordenadas empiezan arriba a la izquierda, en unidades lógicas. Cuando la plataforma cambia el tamaño, se escalan tanto los trazados como la entrada. Usa `fill` o `stroke` con un constructor de trazados para líneas, segmentos cuadráticos y cúbicos, círculos y rectángulos redondeados. Los colores aceptan `.with_alpha(0..=255)` u `.opacity(0.0..=1.0)`.
- `.on_pointers(move |samples| ...)` recibe la entrega nativa, incluidos los puntos históricos si el dispositivo los aporta. El runtime renderiza una sola vez después de procesar un lote. Identifica cada contacto por `(kind, id)`. La presión y la inclinación son opcionales. A un trazo cancelado no le sigue ninguna señal de soltar. Abrir un modal, quitar la superficie o reemplazar un host cancela los contactos pendientes.
- Cada closure de dibujo registra el estado que lee. Los adaptadores conservan la parte inicial de trazados completos que no ha cambiado. Las formas las renderizan Core Graphics, Android Canvas, la geometría de trazados de WinUI y el Path2D del navegador. Aun así, ante cada cambio observado, el closure construye el dibujo lógico completo. Para documentos muy grandes, usa un motor de dibujo especializado.
- Añade una descripción accesible y controles para las acciones que se puedan hacer sin arrastrar. En el ejemplo, quien usa el teclado puede añadir una estrella, deshacer un trazo o borrar el dibujo.
