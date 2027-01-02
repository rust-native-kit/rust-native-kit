<!-- english: 298fe8d6a130 -->
# Enemigos y pathfinding

## Patrullas

Elige **Create → Add patrol**. Los números en la escena son las paradas. Arrástralas y ajusta **Wait** donde alguien deba quedarse un rato. **Target** hace que el objeto detecte, siga y golpee.

Para rodear paredes, elige **Avoid tile walls** en 2D, o añade **Floor navigation** en 3D y elige el suelo. En 3D, la ruta pasa por escaleras y pendientes y cambia de piso. **Navigation link** añade un salto, una escalera de mano o una puerta que se puede cerrar con llave.

![La ruta que rodea una pared de tiles, dibujada en Studio](/game/studio-tile-route.webp)

## Comportamiento en texto sencillo

Añade **Brain** a un objeto con una patrulla.

%%code 1%%

En cada paso se ejecuta la primera línea, de arriba abajo, cuya condición se cumple. `distance` es la distancia hasta el objetivo y `home` la distancia hasta donde empezó. Los demás valores los defines tú:

%%code 2%%

| Línea | Qué hace |
| --- | --- |
| `first`, `repeat 3`, `within 2` | Probar hasta que una funcione, repetir tres veces, rendirse a los dos segundos |
| `patrol`, `stand`, `return` | Recorrer las paradas, quedarse, volver |
| `chase 1.5`, `flee 8` | Acercarse al objetivo o alejarse de él |
| `wait 0.8`, `play attack` | Esperar, avisar al animador |
| `set anger 1`, `say hit`, `ask gate` | Guardar un valor, avisar al juego, esperar su respuesta |

![Las líneas de un guardia en Studio](/game/studio-brain.webp)

Mientras el juego se ejecuta, Studio marca la línea que está activa.

## Muchas unidades

Para un juego de estrategia, `ai::crowd` selecciona unidades con un recuadro, asigna a cada una un sitio en el destino y las mueve sin que se solapen.

%%code 3%%

## Niveles a partir de una semilla

%%code 4%%

La misma semilla genera la misma mazmorra en todos los dispositivos. Todas las celdas abiertas están conectadas, y `start` y `end` están muy separados. `Plan::caves` genera cuevas. `Dice` también sortea recompensas con `weighted`, y su estado se puede guardar.
