<!-- english: cd09a82ba1c2 -->
# Letras e imágenes como píxeles

El paquete `rnkit-raster` mide y dibuja letras con las fuentes del sistema y lee archivos de imagen. Es para una app que lleva ella misma los píxeles a la pantalla, como con [`rnkit-gl`](./gl.md). El texto de una pantalla normal no lo necesita.

%%code 1%%

## Medir una línea

%%code 2%%

Todas las medidas son para letras de tamaño 1. Multiplícalas por el tamaño. Las letras ocupan las mismas posiciones en todos los tamaños, así que una línea que ya dividiste queda igual con cualquier nivel de zoom.

`positions` tiene una posición por cada unidad UTF-16 y otra para el final. Las unidades de una misma letra, como las de un emoji, comparten posición.

Si una familia no existe en el sistema, se usa la fuente del sistema. Las fuentes de `assets/fonts` de la app funcionan [por su familia](./fonts.md).

## Dibujar una línea

%%code 3%%

`left` y `top` llevan desde el comienzo de la línea base hasta el primer píxel. Cada píxel es un byte que indica qué parte está cubierta, así que una sola textura sirve para todos los colores. Con emojis, `color` es true y cada píxel tiene cuatro bytes.

Guarda lo que hayas dibujado. Una textura con las letras de una página es mucho más rápida que dibujarlas en cada fotograma.

## Leer una imagen

`decode(file, width, height)` crea una imagen exactamente del tamaño que pides. `decode_photo(file, most)` gira una foto según cómo se tomó y conserva sus proporciones, con unos `most` píxeles. Las dos reciben los bytes del archivo y leen lo que lee el sistema: PNG, JPEG, GIF, WebP y HEIC en los dispositivos actuales. Con cualquier otra cosa responden `None`.

Las dos son lentas con una foto grande. Llámalas en un hilo propio.

## Otros sistemas

macOS, Windows y la web miden las letras con un valor medio, no dibujan nada y no leen imágenes. Una prueba en tu equipo puede ejecutar una disposición, pero no compararla con la de un dispositivo.
