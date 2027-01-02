<!-- english: fe30b4b62744 -->
# Studio

Studio es el editor. Funciona en macOS y Windows.

%%code 1%%

![Studio con una escena 2D: la lista de objetos a la izquierda, la escena en el centro y los ajustes a la derecha](/game/studio-2d.webp)

La vista central es la misma que usa tu juego, así que lo que ves ahí es lo que verá el jugador. A la izquierda está la jerarquía con todos los objetos. A la derecha están los ajustes del objeto elegido. Abajo están los archivos, los mensajes y los tiempos.

## Trabajar en una escena

- **Create** ofrece formas, luces, terreno, agua, un jugador, controles táctiles y mucho más.
- Arrastra las flechas, los anillos y los cuadrados para mover, girar y escalar. Deshacer revierte un arrastre completo.
- Escribe números o arrastra el nombre de un eje.
- **Frame selected** encuadra el objeto elegido.
- <kbd>⌘K</kbd> o <kbd>Ctrl K</kbd> encuentra cualquier comando por su nombre.

Hay dos juegos de atajos y se eligen arriba: con **W E R** cada tecla selecciona una herramienta, y con **G R S** el cambio empieza al pulsar la tecla.

| | W E R | G R S |
| --- | --- | --- |
| Mover, girar, escalar | W, E, R | G, R, S |
| Mostrar el objeto elegido | F | El punto del teclado numérico |
| Orbitar | Opción o Alt con el botón izquierdo | El botón central |
| Copiar | ⌘D, Ctrl D | Mayús D |
| Play | ⌘P, Ctrl P | Espacio |

También puedes escribir números: con `G X 2` e Intro mueves el objeto dos unidades en X.

## Play y Run game

**Play** ejecuta la escena con sus piezas integradas, como personajes, física y animación. **Run game** ejecuta tu código Rust y necesita `--with-game`. Los dos trabajan con una copia: al parar, tu escena sigue como estaba.

Mientras se ejecuta, puedes:

- ponerlo en pausa y avanzar el reloj del juego paso a paso
- seleccionar un objeto y leer su velocidad, sus contactos y lo que está haciendo
- grabar la entrada y reproducir la misma entrada después de un cambio
- abrir el **Profiler** y ver cuánto cuesta cada fotograma

![Un modelo animado en Studio, con sus estados y sus transiciones](/game/studio-animator.webp)

## Cómo se ve en un teléfono

**Free aspect**, debajo de la vista, ofrece las proporciones de un teléfono y de una tableta. Las líneas muestran dónde estarían la muesca y la barra de inicio. Sirve para revisar la disposición; el rendimiento hay que medirlo en un dispositivo real.

![La misma escena con la forma de un teléfono](/game/studio-phone-3d.webp)

## Tus propios ajustes

Describe un componente propio en `game.components.json` y Studio mostrará campos para él. En el juego, registra el mismo nombre y el objeto tendrá tu tipo de Rust.

## Si Studio se cierra de golpe

Studio mantiene un archivo de recuperación junto a la escena mientras tienes cambios sin guardar, y te lo ofrece la próxima vez que abres el proyecto.
