<!-- english: d2f213615e54 -->
# Video, sonido y grabación

El paquete `rnkit-media` reproduce videos y sonidos y graba con el micrófono, usando el reproductor de cada plataforma.

| Plataforma | Reproductor | Imagen | Grabadora |
| --- | --- | --- | --- |
| iOS | `AVPlayer` | `AVPlayerViewController` | `AVAudioRecorder` |
| macOS | `AVPlayer` | `AVPlayerView` | `AVAudioRecorder` |
| Android | Media3 `ExoPlayer` | `PlayerView` | `MediaRecorder` |
| Windows | `MediaPlayer` | `MediaPlayerElement` | `MediaCapture` |
| Web | `<video>` | `<video>` | `MediaRecorder` |

%%code 1%%

## Reproducir un video

%%code 2%%

`player()` pertenece a la pantalla que lo creó y se detiene cuando esta se cierra. `load` abre el archivo y espera. Para un archivo del dispositivo, usa `Media::file(path)`.

| Llamada | |
| --- | --- |
| `play`, `pause`, `toggle` | Si ya terminó, `play` empieza de nuevo |
| `seek(seconds)` | |
| `volume(0.0..=1.0)` | Los navegadores del iPhone lo ignoran |
| `rate(0.25..=4.0)` | El tono de la voz se mantiene |
| `repeat(true)` | Al terminar, empieza de nuevo |

La imagen viene con los controles del sistema. `.controls(false)` los oculta para que pongas los tuyos, y `bind_controls` y `bind_fit` siguen un estado. Muestra cada reproductor en un solo lugar a la vez.

## Reproducir un sonido

Un sonido es un reproductor sin `video`:

%%code 3%%

## Seguir la reproducción

`status()` mantiene una vista al día, unas cuatro veces por segundo durante la reproducción:

- `state`: `Idle`, `Loading`, `Playing`, `Paused`, `Ended` o `Failed`
- `position`, `duration` y `buffered`, en segundos. `duration` es `None` hasta que se abre el archivo y en las emisiones en directo
- `error`: lo que dijo el sistema. Es para quien tiene que arreglarlo, no para quien está viendo el video

Los navegadores no reproducen sonido hasta que el usuario pulsa algo. En ese caso `error` contiene el motivo y el reproductor sigue en pausa.

## Grabar

%%code 4%%

%%code 5%%

`start` pide acceso al micrófono cuando hace falta y devuelve `MediaError::Denied` si el usuario lo rechaza. `status().level` va de 0 a 1 para un medidor, unas diez veces por segundo. `cancel` descarta la grabación, y cerrar la pantalla también.

El archivo es AAC en un M4A, entre los archivos temporales de la app, así que muévelo o súbelo si quieres conservarlo. En un navegador, `path` es una dirección `blob:` y `mime` indica el formato, que puede ser WebM.

En Windows, el acceso al micrófono depende de los ajustes de privacidad del sistema. Si lo impiden, `start` devuelve `MediaError::Denied`. `level` muestra el micrófono predeterminado.

## Detrás de otras apps

- **iOS**: la reproducción se pausa. Una grabación deja de crecer cuando el sistema suspende la app.
- **Android**: la reproducción se pausa. También se pausa por una llamada, por otro reproductor y al desconectar los auriculares. Android silencia el micrófono de una app que se queda detrás de otras.
- **macOS, Windows, Web**: el sonido continúa.

Para las muestras del micrófono, el sonido que genera la app y los videos a partir de píxeles, consulta [`rnkit-av`](./av.md).

Este paquete no incluye seguir reproduciendo detrás de otras apps, los controles en la pantalla de bloqueo, los subtítulos, un picture-in-picture propio ni los videos protegidos. Qué archivos se reproducen depende del sistema. MP4 con H.264 y AAC es la opción segura. HLS funciona en iOS, macOS y Android; en Windows y en el navegador, prueba antes tu emisión.
