<!-- english: 4e8a1adcf347 -->
# Multijugador

Escribe el servidor en el lenguaje que quieras. El motor se ocupa del lado del juego: hablar con el servidor, mostrar a los demás y mostrar tus movimientos sin esperar. Cada parte funciona por separado y ninguna te impone un formato de mensajes.

%%code 1%%

## Conectarse

%%code 2%%

| | Llegada | Cifrado |
| --- | --- | --- |
| `Link::websocket` | Todo y en orden | Sí |
| `Link::udp` | Rápida. Algunos se pierden o llegan en otro orden. | No |
| `Link::quic` | Rápida y cifrada. Algunos se pierden o llegan en otro orden. | Sí |
| `Link::open` | Como lo escribas, con gRPC o cualquier biblioteca sobre Tokio | Como lo escribas |

`Link::quic(Quic::new("play.example.com:7000"))` necesita `rnkit game add --quic` y un servidor con certificado, como un sitio web. Cada mensaje es un datagrama QUIC, y casi todos los lenguajes tienen una biblioteca para ello. El servidor debe usar el mismo nombre de protocolo, que es `rnkit-game` si no eliges otro con `.protocol(...)`. Para un servidor en tu propio ordenador, pasa su certificado a `.trust(...)`.

Si la conexión se corta, se vuelve a crear sola. `Open` llega cada vez, así que di ahí quién eres. Lo que envíes antes de `Open` se pierde.

## Mostrar a los demás

`Peers` sabe quién está y da a cada uno un lugar. Pon en la escena un objeto por cada lugar. Aunque las novedades lleguen 20 veces por segundo, lo que falta entre ellas se completa y se muestra con una décima de segundo de retraso.

%%code 3%%

`Vec3` es solo un ejemplo. Guarda lo que envíe tu servidor e indica cómo se mezclan dos valores.

## Mostrar tus movimientos al instante

`Predicted` aplica la entrada en el momento y le da un número. Envía ambos. El servidor responde con su estado y el número de la última entrada que incluye. Las que aún no ha visto se aplican otra vez encima, así que al corregir no se pierde nada.

%%code 4%%

Empieza con `Predicted::new(Vec2::ZERO, walk)`. Si cada jugador decide su propia posición, no lo necesitas: envía la tuya y muestra a los demás.

## Que todos calculen la misma partida

En una pelea, una carrera o un juego de pelota con pocos jugadores, envía solo las entradas. `Together` calcula toda la partida en cada dispositivo. Hasta que llega la entrada de otro, supone que sigue con la última. Si pulsó otra cosa, vuelve a ese tick y calcula de nuevo desde ahí, antes de la siguiente imagen. Nadie espera a un servidor y todos terminan con el mismo estado.

%%code 5%%

Empieza con `Together::new(me, 2, [0, 0], fight).delay(2)`. El servidor solo reenvía los mensajes y no necesita conocer las reglas.

- `settled` es el último estado que ya no puede cambiar. Decide ahí quién ganó y reproduce los sonidos que deben ser exactos.
- El mismo estado y las mismas entradas deben dar el mismo resultado en cada dispositivo. No uses el reloj ni números aleatorios ajenos al estado. Los decimales pueden variar entre tipos de ordenador, así que calcula con enteros si un teléfono juega contra un PC.
- El estado se copia en cada tick, así que mantenlo pequeño. Con muchos jugadores o un mundo grande, envía posiciones.

## Lo que tiene que llegar

Con UDP, o si la conexión se corta, `Sent` guarda cada mensaje hasta que el otro lado lo tiene. `Received` entrega todos los mensajes una sola vez y en orden. El servidor solo necesita los números.

%%code 6%%

`Newest` sirve para el caso contrario: descarta lo que llega después de algo más nuevo.

## Ten en cuenta

- Comprueba en el servidor qué puede hacer cada jugador. Un juego modificado puede enviar cualquier cosa.
- Para una pregunta con una sola respuesta no hace falta una conexión. [`Later`](./code.md) consulta al servidor por HTTP o gRPC mientras el juego sigue.
- Usa `wss://` siempre que haya nombres o contraseñas.
