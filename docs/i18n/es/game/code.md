<!-- english: d00d3449595a -->
# Estructura de un juego

Un juego es un struct que implementa `GameScene`. `update` se ejecuta en cada paso del reloj del juego.

%%code 1%%

Un proyecto nuevo trae un struct así con el nombre `ProjectScene`. También se encarga de varias escenas, los diálogos, un inventario y el sonido. Añádele tus campos.

## Dos relojes

Las reglas se ejecutan 60 o 120 veces por segundo de tiempo de juego. La pantalla dibuja cuando puede. Entre dos pasos, el motor dibuja posiciones intermedias, así que el movimiento es fluido con cualquier frecuencia de pantalla.

Por eso `update` no recibe el tiempo transcurrido desde el último fotograma. `ctx.delta()` es la duración de un paso y nunca cambia. Un salto tiene la misma altura en un teléfono lento y en un equipo rápido.

## ScenePlayer

El reproductor de escenas contiene la escena en ejecución. Lo que cambies ahí no altera el archivo guardado.

| Para | Llama a |
| --- | --- |
| Encontrar un objeto | `doc.find("Door")` una vez, al principio |
| Leer su posición | `player.node(id)` |
| Moverlo | `player.move_by(id, offset)`, `player.set_local(id, transform)` |
| Ocultarlo | `player.set_visible(id, false)` |
| Empujar un cuerpo | `player.apply_impulse(id, impulse)` |
| Saber qué se tocó | `player.collisions()`, `player.touching(id)`, `player.contacts(id)` |
| Cambiar la luz, el agua o una superficie | `player.set_light(..)`, `player.set_water(..)`, `player.set_surface(..)` |
| Saber si se pulsó un botón | `player.ui().clicked(button)` |

En Studio, **Copy Rust** copia la línea que encuentra el objeto elegido.

## Hablar con la app que lo rodea

`Command` es lo que se envía desde fuera; `Event` es lo que envía el juego. [Un juego dentro de una app](./apps.md) usa ambos.

%%code 2%%

## Esperar algo lento

`Later` ejecuta una petición mientras el juego sigue. Úsalo para compras, clasificaciones y tu propio servidor.

%%code 3%%

Si lo descartas, la petición se detiene.

## Pruebas automáticas

`SceneTest` recorre una escena sin ventana, tan rápido como pueda el equipo.

%%code 4%%

Pulsa botones con `click_button`, toca con `tap` y lee eventos con `take_events`. `rnkit game test` ejecuta todas las pruebas del proyecto.

Para reproducir un error que te hayan enseñado, graba la entrada en Studio con **Input → Record**. Después reprodúcela:

%%code 5%%

## Bevy por debajo

El motor está construido sobre [Bevy](https://bevy.org), y `rnkit_game::bevy` es esa misma versión. Añade tus propios sistemas con `ScenePlayer::configure`, y plugins para la imagen en `GameScene::install`. La mayoría de los juegos no necesita ninguna de las dos cosas.
