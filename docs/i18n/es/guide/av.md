<!-- english: bb223f3743fc -->
# Muestras y archivos de video

El paquete `rnkit-av` entrega a la app las muestras del micrófono, reproduce las muestras que genera la app y crea videos a partir de píxeles. Para reproducir un archivo o grabar en uno, usa [`rnkit-media`](./media.md).

%%code 1%%

Funciona en iOS, macOS y Android. En otros sistemas devuelve `AvError::Unsupported`.

## Escuchar

%%code 2%%

%%code 3%%

Las muestras llegan en un solo canal y a la frecuencia que indiques, sea cual sea la que use el dispositivo para grabar. `heard()` las cuenta. Llámalo de vez en cuando, por ejemplo para mostrar el tiempo grabado en pantalla: en iOS, además, reanuda la captura después de que una llamada haya ocupado el micrófono. Si descartas `voice`, se pierde todo.

## Reproducir muestras

%%code 4%%

El closure se ejecuta en un hilo de sonido cada vez que el dispositivo necesita más muestras. Rellena todas las que recibe, con valores de -1 a 1. No esperes dentro de él: nada de archivos, ni red, ni un lock que otro hilo retenga mucho tiempo.

Su segundo argumento es el tiempo que falta para que se oiga la primera de esas muestras. Un reproductor muestra la imagen correspondiente pasado ese tiempo; si no, los labios y la voz se desfasan. Con unos auriculares Bluetooth es un tiempo largo.

## Crear un video

%%code 5%%

El video es un MP4 con H.264 y AAC, escrito por el codificador del dispositivo. Las imágenes llevan rojo, verde, azul y un byte que no se lee. El sonido tiene dos canales a `FILM_RATE`.

- Trabaja en un hilo propio. `picture` y `sound` esperan mientras el codificador está ocupado. `takes_picture` y `takes_sound` te dicen si tendrían que esperar, para que puedas dibujar la siguiente imagen mientras tanto.
- Mantén el sonido un poco por delante de la imagen. Algunos codificadores no aceptan más de uno hasta que reciben el otro.
- `AvError::Unsupported` significa que el dispositivo no tiene codificador para ese tamaño. Prueba con uno menor.
- Si descartas un video antes de `finish`, se borra su archivo.

`decode_sound(path)` lee un archivo de sonido, o el sonido de un video, y lo convierte en muestras para `FilmWriter::sound`.
