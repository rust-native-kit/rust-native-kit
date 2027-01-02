<!-- english: 7a4db8cfcad3 -->
# Personajes y controles

Elige **Create → Add player and floor**, o empieza con `rnkit game init --player`. Para convertir una imagen o un modelo en el jugador, selecciónalo y elige **Make player from selection**.

| Modo | Para |
| --- | --- |
| **Platformer** | Una vista lateral. Corre, salta y hace dash. |
| **Top-down** | Ocho direcciones, sin gravedad |
| **Walker** | 3D: en tercera persona, con cámara lateral fija o en primera persona |

## Ajustar el control

| Ajuste | Qué hace |
| --- | --- |
| **Speed**, **Acceleration** | La velocidad máxima y lo que tarda en alcanzarla |
| **Jump height**, **Time to apex** | La gravedad se calcula a partir de los dos |
| **Coyote time** | Un salto todavía cuenta poco después de dejar el borde |
| **Jump buffer** | Un salto pulsado poco antes de aterrizar también cuenta |
| **Air jumps**, **Dash speed** | Con cero se desactivan |
| **Step height**, **Max slope** | Qué escalones y pendientes puede subir |
| **Camera lag**, **Yaw**, **Pitch**, **Distance** | Cómo sigue la cámara |
| **View**, **Look speed** | `first_person` es la vista en primera persona. Se gira con el ratón, con el stick derecho o arrastrando. |

Las escaleras de mano, las plataformas móviles, el agua y las corrientes funcionan sin código. En aguas profundas, un personaje 3D nada.

## Controlar el personaje desde el código

%%code 1%%

Pon **Control** en **Game code** para un personaje que dirigen tus reglas.

## Teclas, mandos y pantalla táctil

| | Teclado | Mando |
| --- | --- | --- |
| Moverse | W A S D, flechas | Stick izquierdo |
| Mirar | Ratón | Stick derecho |
| `Action::JUMP` | Espacio | El botón inferior |
| `Action::ATTACK` | J, botón izquierdo del ratón | El botón izquierdo |
| `Action::DODGE` | Mayús izquierda | El botón derecho |
| `Action::INTERACT` | E | El botón superior |
| `Action::GUARD` | L | Bumper izquierdo |
| `Action::AIM` | Q, botón derecho del ratón | Bumper derecho |
| `Action::MENU` | Escape | Start |
| `Action::INVENTORY` | I | Select |

`Action::new(slot)` crea más acciones. `ActionMap` cambia qué tecla hace qué.

%%code 2%%

Para un teléfono, elige **Create → Add touch controls**. El stick y los botones son elementos normales de la pantalla: muévelos, cambia su color y compruébalos con la forma de un teléfono. Se pueden usar los dos pulgares a la vez.

## Vibración

`ctx.feel(Feel::Heavy)` hace vibrar el teléfono, y también un mando si se está usando. Existen `Select`, `Light`, `Medium`, `Heavy` y `Success`. Un botón puede tener la suya en **Vibration**.

## Coches

Añade **Vehicle** a un cuerpo rígido del tamaño de un coche. Cuatro hijos con los nombres de `Wheel 1` a `Wheel 4` giran y dirigen. **Drive**, **Top speed**, **Grip** y **Spring travel** deciden cómo se comporta. La tecla de salto es el freno de mano.

%%code 3%%
