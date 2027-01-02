<!-- english: f70e2170606b -->
# Sonido

Registra un archivo WAV u Ogg Vorbis en `assets.json` con el tipo `audio`. Selecciona un objeto, elige el sonido en **Project** y pulsa **Assign**. Con eso basta para una cascada o para la música.

## Desde el código

%%code 1%%

Hay cinco grupos: `Music`, `Effects`, `Voice`, `Ambience` y `Ui`. Cada uno tiene su propio volumen, y tu menú de opciones puede ofrecerlos. Pueden sonar 32 sonidos a la vez; si se piden más, tienen prioridad los más importantes y los más fuertes.

## Sonido espacial

Un sonido con posición pierde volumen con la distancia y llega desde su lado. Pon un **Audio listener** en la cámara o en el héroe.

| Añade | Para |
| --- | --- |
| **Reverb zone** | Un salón, una cueva. **Decay** es el tiempo que tarda en apagarse el eco. |
| **Sound zone**, **High cut** 500 | Bajo el agua |
| **Sound zone**, **Low cut** 400 y **High cut** 3000 | Una radio, un teléfono |
| **Sound zone**, **Quieter by** 0.6 mientras suena `voice` | Música que pasa a segundo plano cuando alguien habla |

Las paredes pueden amortiguar un sonido. Tu juego dice qué hay en medio:

%%code 2%%

## Juegos de ritmo

`SongClock` sigue el sonido que se oye, no el reloj del equipo. `Lane` valora la precisión de cada pulsación.

%%code 3%%

Deja que el jugador ajuste el retardo de sus auriculares.
