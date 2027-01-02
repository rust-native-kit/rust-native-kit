<!-- english: cd5f2a846b7a -->
# Luz y paisaje

![Bolas de metal y plástico, una escalera y guijarros delante de una pared, bajo un cielo azul](/game/materials.webp)

## Cielo y sol

Un proyecto 3D nuevo tiene un objeto **World** con **Environment** y **Picture**, y un **Sun**. Al girar el sol, el cielo, la luz y los reflejos pasan del mediodía al atardecer.

| Environment | Qué hace |
| --- | --- |
| **Sky from the sun** | Un cielo real en lugar de un solo color |
| **Ambient light** | Luz desde todos los lados |
| **Fog** | El color de la niebla, dónde empieza y dónde es total |
| **Light beams** | Polvo en el aire que hace visible la luz. En un interior, el coste sube cerca de un tercio. |

Hay luces puntuales, focos y soles. **Shadows** vuelve a dibujar la escena para esa luz (seis veces si es puntual), así que actívalo solo donde se note. En una escena caben hasta 256 luces.

%%code 1%%

## La imagen

**Picture** es el último paso antes de la pantalla: cómo la luz intensa se convierte en color, el resplandor, la sombra en los rincones, el color, el enfoque y el desenfoque de movimiento. `player.set_picture(picture)` lo cambia mientras el juego se ejecuta, por ejemplo para desenfocar el mundo detrás de un menú. Los menús y el texto siguen nítidos.

## Colinas, hierba y agua

- **Create → Add 3D terrain** crea un terreno y activa el pincel. U eleva, J excava, K suaviza, L nivela y B pinta uno de los cuatro suelos. **Hills** genera un paisaje con un clic. Todo colisiona tal como se ve.
- **Create → Add grass or scattered models** cubre el suelo. La hierba crece solo en el primer suelo, así que pintar un sendero la quita. Elige un modelo para esparcir árboles y rocas.
- **Create → Add water** llena un valle. Los cuerpos flotan, las barcas se mantienen planas y los personajes nadan.

%%code 2%%

## Materiales

Selecciona una forma, elige una imagen en **Project** y pulsa **Assign**. `brick_color` también encuentra `brick_normal` y `brick_arm`. El tamaño del patrón está en metros, así que una pared más larga tiene más ladrillos, no ladrillos más grandes.

**Reflections** en una forma refleja lo que hay en la pantalla: calles mojadas, mármol. Para objetos metálicos en un interior, elige **Create → Add reflection probe for a room** y ajusta la caja a las paredes.

![Bolas de metal en una habitación roja que reflejan sus paredes](/game/room.webp)

**Create → Add decal on a surface** aplica decals: letreros, musgo y quemaduras sobre cualquier superficie.

## Partículas

El humo, las chispas y la lluvia son un **Effect** en un objeto: cuántas, hacia dónde, cuánto duran, de qué color a cuál. Un efecto tiene su propio azar, así que nunca cambia las reglas del juego.

## 2D

- Hojas de sprites con una cuadrícula y mapas de tiles con colisión. Los mapas más grandes que la memoria se leen por partes a medida que se mueve la cámara.
- **Point light** y **Spot light** existen también en 2D. Las paredes y los tiles proyectan sombras.

## Mantener la fluidez

Pon `SceneQuality` en un menú de tu juego. Cambia a la vez las sombras, la hierba, los reflejos y los efectos. Los equipos de escritorio empiezan con High; los teléfonos, con Balanced.

%%code 3%%

Los menús y el texto conservan la resolución completa. **Draw distance** oculta las cosas pequeñas que están lejos, o cambia un modelo por uno sencillo.
