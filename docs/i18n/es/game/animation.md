<!-- english: 26d7ece91307 -->
# Animación

## Estados

Añade **Animator** a un modelo o a un sprite. Un estado reproduce un clip del modelo, o celdas de la hoja como `4-7`. Las transiciones dicen cuándo cambiar.

| Escribe | Significado |
| --- | --- |
| `speed: 0 Idle, 2 Walk, 6 Run` | Mezclar según la velocidad, con los pasos sincronizados |
| `0.4 hit, 0.9 step` | Eventos del clip que recibe el juego |
| `speed > 0.3`, `grounded <= 0.5` | Comparar un valor |
| `attack` | Esperar una señal del juego |
| `end`, `after 0.5` | Cuando el clip termina, o va por la mitad |

`speed`, `rise` y `grounded` vienen del personaje o del cuerpo. Todos los demás los pones tú.

%%code 1%%

Los estados siguen el reloj del juego. Una prueba y un servidor ven los mismos momentos que la pantalla.

**Body parts** permite que los brazos ataquen mientras las piernas corren. Elige el hueso donde empieza la parte.

## Manos, ojos y pies

Pon un objeto donde debería estar una mano, añade **Hand or look goal** e indica el nombre del hueso. `Reach` dobla el brazo, `Look` gira la cabeza y `Foot on the ground` apoya los pies en escaleras y pendientes.

## Objetos que se mueven solos

**Tween** mueve, gira y escala entre dos posiciones: ascensores, puertas, sierras. Si el cuerpo es **Kinematic**, transporta a quien esté encima. Desactiva **Start playing** y abre una puerta desde el código:

%%code 2%%

`play_back()` la cierra desde donde esté.

## Marionetas de papel

Coloca las partes de un cuerpo 2D unas debajo de otras, añade **Puppet** y escribe los clips.

%%code 3%%

Debajo de un personaje, los clips `idle`, `walk`, `jump`, `fall`, `climb` y `swim` se eligen solos.

## Cinemáticas

Añade **Cutscene** y escribe una línea para cada momento, con el segundo en que ocurre al principio.

%%code 4%%

Los planos son objetos de la escena. El tiempo se detiene durante los diálogos. Una cinemática que se salta termina en el mismo estado que una que se vio entera.
