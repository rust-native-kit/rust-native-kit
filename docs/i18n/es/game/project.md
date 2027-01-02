<!-- english: b442d6527ded -->
# El proyecto

%%code 1%%

Studio y el código comparten los mismos archivos. Todo es texto, así que los cambios se pueden comparar y fusionar.

## game.json

%%code 2%%

`simulation_hz` es el número de pasos del reloj del juego en un segundo: 60 o 120. La pantalla puede mostrar más o menos fotogramas.

## assets.json

Cada archivo tiene un id, y todo lo demás usa ese id. Puedes mover o reemplazar un archivo sin tocar ninguna escena.

%%code 3%%

- Los modelos son archivos GLB.
- Los sonidos son WAV u Ogg Vorbis.
- Una fuente con el id `font` reemplaza a la integrada, que solo tiene letras latinas y dígitos. Las letras que faltan salen del dispositivo.

Al compilar, las imágenes se convierten al formato que la GPU lee directamente: BC7 y BC5 en equipos de escritorio, ASTC en teléfonos. Ocupan una cuarta parte de la memoria.

## Más de una escena

%%code 4%%

Para pasar de una a otra, pon en un objeto un **Rigid body** de tipo **Fixed** y con **Sensor**, y añade **Level exit**. Escribe `cave` en **Open level**. Déjalo vacío para volver a empezar la misma escena. Con **Change** eliges la transición: un fundido, un círculo que se cierra o una cortinilla.

Desde el código, llama a `open_level` de tu `ProjectScene`:

%%code 5%%

Tus propios campos en `ProjectScene` conservan sus valores. Es el lugar para una puntuación o un inventario. Las posiciones, la física y los menús empiezan de cero.

Si una puerta lleva a una escena que no existe, la compilación falla y el mensaje dice cuál es.

## Piezas reutilizables

Selecciona un objeto y elige **Export** en **Prefabs**. El objeto y todo lo que hay debajo de él se convierten en un archivo. Cuando lo colocas en una escena, sigue vinculado: un cambio en el archivo llega a todas las copias, y los valores que cambiaste en una copia se mantienen.
