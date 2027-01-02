<!-- english: 047db96bfa63 -->
# Tu primer juego

Necesitas Rust 1.97.1 o posterior. En Mac instala Xcode; en Windows, las herramientas de compilación de C++ de Visual Studio.

%%code 1%%

La primera vez se compila el motor, y eso tarda unos minutos. A partir de ahí solo se compila tu código. Verás una ventana con un suelo y un personaje. Camina con W, A, S y D, y salta con la barra espaciadora.

## Elige un punto de partida

| Comando | Qué obtienes |
| --- | --- |
| `rnkit game init walk --dimension 3d --player` | Un personaje, un suelo y una cámara que lo sigue |
| `rnkit game init walk --dimension 3d --player --landscape` | Lo mismo con colinas, hierba y un lago |
| `rnkit game init hop --player` | Una vista lateral con un personaje que corre, salta y hace dash |
| `rnkit game init hop --player --tiles` | Lo mismo sobre un suelo de tiles que pintas tú |
| `rnkit game init room --multiplayer` | Dos jugadores, reglas compartidas y un servidor |
| `rnkit game init empty` | Una sola forma; el resto lo decides tú |

Añade `--touch` a `--player` para tener un stick y botones en la pantalla. Con `--hz 120`, las reglas se calculan 120 veces por segundo en lugar de 60.

## Cambia algo

Abre la escena en Studio, el editor del motor. Se instala automáticamente la primera vez que lo abres.

%%code 2%%

1. Selecciona **Player** en la lista de la izquierda.
2. Cambia **Jump height** a la derecha y pulsa Intro.
3. Pulsa **Run game**. Tu cambio ya está en el juego, aunque no lo hayas guardado.
4. Pulsa **Stop game** para parar y, si te gusta el resultado, **Save**.

`--with-game` compila y ejecuta el código Rust del proyecto. Omítelo si vas a abrir un proyecto en el que no confías.

## Añade una regla

Las reglas están en `src/lib.rs`. `ProjectScene::update` se ejecuta en cada paso del reloj del juego. Este fragmento abre una puerta mientras el personaje pisa una placa:

%%code 3%%

La placa es un **Rigid body** de tipo **Fixed** y con **Sensor**. La puerta tiene un **Tween** que la mueve hacia arriba, con **Start playing** desactivado.

Busca los objetos por su nombre una sola vez, al empezar la escena, y guarda el resultado:

%%code 4%%

## Compruébalo

%%code 5%%

Este comando recorre la escena sin abrir ninguna ventana. Todo proyecto nuevo trae una prueba de un segundo. Con `--player` viene otra en la que el personaje camina, se da la vuelta y salta dos veces.

## Compártelo

%%code 6%%

El comando te dice dónde ha dejado la app. En [Publicar un juego](./release.md) se explica lo relativo a teléfonos, iconos y tiendas.

## Si algo no funciona

%%code 7%%

Las líneas `FIX` indican un archivo y qué hay que cambiar en él. Las `NOTE` señalan algo opcional.
