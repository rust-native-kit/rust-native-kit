<!-- english: b6753f7ca1e3 -->
# Un motor propio

El paquete `rnkit-gl` es una vista en la que dibuja tu propio motor con OpenGL ES 3, en iOS y Android. Úsalo para un mapa, un juego, tinta o las imágenes de un códec. Para las líneas y formas de una app normal, [`canvas`](./drawing.md) es más sencillo.

%%code 1%%

El paquete se ocupa del contexto, los framebuffers y el reloj de la pantalla. No sabe nada de lo que dibujas.

## Dibujar

%%code 2%%

`draw` se ejecuta cuando cambia la escena o el tamaño, no en cada fotograma. El framebuffer ya está vinculado y el viewport, definido. Donde no se dibuja nada, la vista es transparente.

Todas las vistas de un mismo tipo de motor comparten un motor y un contexto, así que cada textura se carga una sola vez. `surface` es el número de la vista. Guarda con ese número lo que pertenece a una vista, y olvídalo en `close`.

| Respuesta de `draw` | |
| --- | --- |
| `Frame::Done` | La vista muestra la escena completa |
| `Frame::Again` | La muestra completa, pero un segundo dibujo quedaría mejor |
| `Frame::Partial` | Falta una parte. El siguiente fotograma continúa |
| `Frame::Lost` | El motor ya no sirve. El kit abre uno nuevo |

`Partial` evita que una escena grande bloquee la pantalla: carga lo que quepa en unos pocos milisegundos y responde `Partial` hasta que esté todo.

## Moverse con la pantalla

Responde `true` en `Engine::moves` si la escena se mueve. La vista envía entonces el tiempo de cada fotograma, en milisegundos, mediante `tick`. Deja que la pantalla cambie ahí la escena, y responde `false` en cuanto nada se mueva. Una vista que pide fotogramas siempre gasta batería sin parar.

## Píxeles sin una vista

`rnkit_gl::pixels::<Paint>(page, width, height).await` dibuja una escena en memoria, para una miniatura o un archivo. El motor responde con `Engine::pixels`: cuatro bytes por píxel desde la esquina superior izquierda, con los colores multiplicados por el alfa. Llámalo desde una función [`#[api]`](./api-functions.md) `async`.

## Cuando el sistema quita el contexto

Android e iOS pueden quitar el contexto, sobre todo cuando la app está detrás de otras. El kit llama a `lost` y descarta el motor; después abre uno nuevo y vuelve a dibujar. No borres texturas ni programas después de `lost`: sus números ya no son de nadie, o ya son del contexto siguiente.

## Hilos

iOS llama al motor en el hilo principal. Android tiene un hilo para cada tipo de motor. La escena viaja hasta allí, y por eso es `Send`. No guardes el motor en variables estáticas.

Los demás sistemas muestran una vista vacía, y `pixels` responde `None`.
