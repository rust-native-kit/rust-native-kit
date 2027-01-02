<!-- english: d428f4f96ee7 -->
# Multijugador

Escribe el servidor en el lenguaje que quieras. El motor se ocupa del lado del juego: hablar con el servidor, mostrar a los demás y mostrar tus movimientos sin esperar. Cada parte funciona por separado y ninguna te impone un formato de mensajes.

%%code 1%%

## Conectarse

%%code 2%%

| | Llegada | Cifrado |
| --- | --- | --- |
| `Link::websocket` | Todo y en orden | Sí |
| `Link::udp` | Rápida. Algunos se pierden o llegan en otro orden. | No |
| `Link::open` | Como lo escribas, con gRPC o cualquier biblioteca sobre Tokio | Como lo escribas |

Si la conexión se corta, se vuelve a crear sola. `Open` llega cada vez, así que di ahí quién eres. Lo que envíes antes de `Open` se pierde.

## Mostrar a los demás

`Peers` sabe quién está y da a cada uno un lugar. Pon en la escena un objeto por cada lugar. Aunque las novedades lleguen 20 veces por segundo, lo que falta entre ellas se completa y se muestra con una décima de segundo de retraso.

%%code 3%%

`Vec3` es solo un ejemplo. Guarda lo que envíe tu servidor e indica cómo se mezclan dos valores.

## Mostrar tus movimientos al instante

`Predicted` aplica la entrada en el momento y le da un número. Envía ambos. El servidor responde con su estado y el número de la última entrada que incluye. Las que aún no ha visto se aplican otra vez encima, así que al corregir no se pierde nada.

%%code 4%%

Empieza con `Predicted::new(Vec2::ZERO, walk)`. Si cada jugador decide su propia posición, no lo necesitas: envía la tuya y muestra a los demás.

## Lo que tiene que llegar

Con UDP, o si la conexión se corta, `Sent` guarda cada mensaje hasta que el otro lado lo tiene. `Received` entrega todos los mensajes una sola vez y en orden. El servidor solo necesita los números.

%%code 5%%

`Newest` sirve para el caso contrario: descarta lo que llega después de algo más nuevo.

## Ten en cuenta

- Comprueba en el servidor qué puede hacer cada jugador. Un juego modificado puede enviar cualquier cosa.
- Para una pregunta con una sola respuesta no hace falta una conexión. [`Later`](./code.md) consulta al servidor por HTTP o gRPC mientras el juego sigue.
- Usa `wss://` siempre que haya nombres o contraseñas.
