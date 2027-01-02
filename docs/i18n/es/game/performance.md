<!-- english: c546d87a69ca -->
# Rendimiento

## Mide tu juego

%%code 1%%

El segundo comando reproduce siempre la misma entrada, así que se pueden comparar dos versiones. Escribe `frames.html` con el detalle de cada fotograma: las reglas, el dibujo y la GPU. En Studio, el **Profiler** muestra lo mismo mientras juegas.

Mide en el dispositivo que te importa. Los gráficos de un equipo rápido dicen poco sobre un teléfono.

También puedes registrar tus propios valores, que aparecerán en todos los informes:

%%code 2%%

## Si va lento

1. Averigua si el límite está en la CPU o en la GPU. Reducir píxeles no sirve de nada si lo lento son las reglas.
2. Gráficos: desactiva **Shadows** en las luces en las que nadie se fija, baja **Distance** en la hierba o usa `SceneResolution::Auto`.
3. Reglas: prefiere **Box** y **Ball** cuando haya muchos cuerpos, y separa en **Layers** los que nunca chocan entre sí.
4. Memoria: las imágenes de 4096 píxeles rara vez se ven completas. `"texture": { "max_edge": 1024 }` en `assets.json` limita una, y `mobile_max_edge` la limita solo en teléfonos.
