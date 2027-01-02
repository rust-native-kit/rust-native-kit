<!-- english: d5d0882bd968 -->
# Multijugador

%%code 1%%

Esto inicia un servidor y dos ventanas en tu equipo. Muévete en una y mira la otra.

## Quién decide

La partida real se juega en el servidor. Un cliente muestra tu propio movimiento al instante, y se corrige si el servidor dice otra cosa. A los demás se los muestra un poco en el pasado, para que se muevan con fluidez.

| Archivo | Qué contiene |
| --- | --- |
| `rules/src/lib.rs` | Las reglas. El servidor y los clientes ejecutan el mismo código. |
| `server/src/main.rs` | Quién puede entrar, qué puede ver cada jugador, qué se guarda |
| `src/multiplayer.rs` | La conexión y cómo se muestra a los demás |

Cambia `Position::apply` en las reglas para cambiar cómo se mueve la gente. Deja fuera de `view`, en el servidor, lo que un jugador no debe ver, como un rival detrás de una pared. Un cliente no puede mostrar lo que nunca se le envió.

## Probar una mala conexión

%%code 2%%

El primero pierde y retrasa paquetes; el segundo corta la línea un momento. Los dos ejecutan dos clientes sin ventana y comparan lo que ve cada uno.

## Por Internet

%%code 3%%

Muestra una huella digital y el comando para el otro equipo. Las conexiones usan QUIC con TLS 1.3, así que todo va cifrado. Para que se pueda acceder desde fuera, el servidor necesita una dirección pública o el puerto UDP 7777 abierto. Los jugadores no pueden conectarse directamente entre sí.

`server/data` contiene la clave secreta y todas las partidas guardadas. Haz una copia y no la pongas en un repositorio público. Si se pierde la clave, los juegos publicados ya no encuentran su servidor.

| ¿Quién es? | Para | Usa |
| --- | --- | --- |
| El dispositivo | Juegos pequeños sin cuenta | `Gate::devices()`, como en un proyecto nuevo |
| Un ticket | Juegos con su propio inicio de sesión | Tu servidor de inicio de sesión lo emite con `TicketKey::issue` |
| Un token existente | Servicios que ya tienen uno | `Gate::default().check_with(..)` |

Nunca pongas el secreto de una `TicketKey` dentro del juego.

Un jugador que pierde la conexión conserva su sitio durante 20 segundos y vuelve a él sin hacer nada. Si una conexión envía demasiado, se corta, y una sola dirección no puede ocupar todos los puestos de la cola para iniciar sesión. Define `OnlineConfig::places` para un servidor abierto con claves de dispositivo.

## Cuántos jugadores

En una prueba por una red doméstica, 256 personas se movieron a 60 pasos por segundo en un Mac mini con M4 durante 20 segundos. No se desconectó a nadie. Un paso tardó 1.35 ms en el percentil 99. Las reglas eran solo movimiento, así que un juego real necesita su propia medición:

%%code 4%%

Todavía no se ha probado en Internet con mucha gente, y nadie ajeno al proyecto ha revisado su seguridad. Cuenta con ambas cosas antes de un gran lanzamiento.
