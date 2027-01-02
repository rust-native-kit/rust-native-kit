<!-- english: d1d9155c22c2 -->
# Física

Añade **Rigid body** a un objeto.

| Movimiento | Para |
| --- | --- |
| **Dynamic** | Cae y se puede empujar |
| **Fixed** | Suelos y paredes |
| **Kinematic** | Sigue su propio recorrido y transporta a otros: ascensores, puertas |

**Sensor** detecta a otros sin detenerlos: monedas, metas, trampas. Los objetos 2D y los 3D nunca chocan entre sí.

## Aplicar fuerzas y detectar contactos

%%code 1%%

`contacts` no cuesta nada hasta que lo pides.

## Formas de colisión

| Forma | Para | Tiempo con 400 objetos |
| --- | --- | ---: |
| **Box** | La mayoría de las cosas | 0.55 ms |
| **Ball** | Cosas pequeñas y numerosas | 0.66 ms |
| **Cylinder** | Barriles, columnas | 1.60 ms |
| **Hull of the model** | Rocas, muebles | 3.32 ms |
| **Every triangle** | Suelo fijo con cuevas y hondonadas | |

Los tiempos son la mediana de un paso a 60 Hz en un MacBook Pro con M1 Pro, con los objetos sobre un suelo irregular de 8192 triángulos.

**Auto fit** se ajusta a una forma o a una imagen. Para una mesa o un coche, añade hijos con un **Collider**. Pasan a formar parte del cuerpo más cercano por encima de ellos.

## Articulaciones

Añade **Joint** y elige a qué está conectada. Si no eliges nada, cuelga del mundo.

| Articulación | Para |
| --- | --- |
| **Hinge** | Puertas, ruedas, péndulos |
| **Slider** | Ascensores, cajones |
| **Ball** | Cadenas, muñecos |
| **Fixed** | Piezas que se desprenden |
| **Rope** | Una distancia máxima |
| **Spring** | Suspensión, elásticos |

Las de tipo **Hinge** y **Slider** pueden tener límites y un motor. Toda articulación puede tener una **Break force** en newtons.

%%code 2%%

Un motor a velocidad 0 es un freno.

## Si algo se comporta de forma extraña

- **Atraviesa el suelo al caer.** El objeto y el suelo necesitan cuerpos de la misma dimensión, y **Layers** y **Mask** tienen que coincidir en los dos lados. `rnkit game doctor` lo comprueba.
- **Va rápido y atraviesa una pared.** Actívale **CCD**.
- **Pausa** en Studio y selecciónalo. Las líneas naranjas muestran dónde toca y con cuánta fuerza.

Los montones grandes se calculan en hasta cuatro hilos. El resultado es el mismo con cualquier número de ellos.
