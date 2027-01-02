<!-- english: d7a9e6a9226f -->
# Rendimiento

## Mide tu juego

%%code 1%%

El segundo comando reproduce siempre la misma entrada, así que se pueden comparar dos versiones. Escribe `frames.html` con el detalle de cada fotograma: las reglas, el dibujo y la GPU. En Studio, el **Profiler** muestra lo mismo mientras juegas.

Mide en el dispositivo que te importa. Los gráficos de un equipo rápido dicen poco sobre un teléfono.

También puedes registrar tus propios valores, que aparecerán en todos los informes:

%%code 2%%

## Nuestras cifras

MacBook Pro con M1 Pro, 1920 × 1080, High, en una copia del código fuente, enero de 2027. La CPU y la GPU trabajan a la vez, así que manda la más lenta.

| Escena | CPU | GPU | Fotogramas por segundo |
| --- | ---: | ---: | ---: |
| 10 000 objetos con sol y sombras | 6.4 ms | 12.2 ms | 84 |
| 3000 cajas que caen unas sobre otras | 11.6 ms | 8.4 ms | 87 |
| 64 lámparas sin sombras sobre 1200 objetos | 3.7 ms | 9.1 ms | 114 |
| Unos 100 objetos con cielo, sombras y metal | 4.0 ms | 9.4 ms | 111 |

Otros programas del equipo también usaban la GPU, así que son cifras más bien lentas.

iPhone 17, colinas con hierba, un lago y un personaje, 2622 × 1206:

| Ajuste | Fotogramas por segundo |
| --- | ---: |
| Tal como viene | 60, sin un solo fotograma tardío en 1409 |
| Con 120 solicitados y la resolución elegida automáticamente | 118 |

A 120, el teléfono se calienta en menos de dos minutos y el sistema lo frena, así que los juegos empiezan con 60.

## Si va lento

1. Averigua si el límite está en la CPU o en la GPU. Reducir píxeles no sirve de nada si lo lento son las reglas.
2. Gráficos: desactiva **Shadows** en las luces en las que nadie se fija, baja **Distance** en la hierba o usa `SceneResolution::Auto`.
3. Reglas: prefiere **Box** y **Ball** cuando haya muchos cuerpos, y separa en **Layers** los que nunca chocan entre sí.
4. Memoria: las imágenes de 4096 píxeles rara vez se ven completas. `"texture": { "max_edge": 1024 }` en `assets.json` limita una, y `mobile_max_edge` la limita solo en teléfonos.
