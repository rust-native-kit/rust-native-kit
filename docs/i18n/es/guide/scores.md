<!-- english: 5382d01878a7 -->
# Clasificaciones y logros

El paquete `rnkit-scores` envía puntuaciones y logros a Game Center en iOS y macOS, y a Google Play Games en Android. Windows, Linux y la web no tienen un servicio así, y ahí todas las llamadas responden `ScoresError::Unsupported`. Lo mismo ocurre antes de macOS 12.

## Configuración

%%code 1%%

- **iOS, macOS**: activa Game Center para el identificador y crea las clasificaciones y los logros en App Store Connect.
- **Android**: crea el juego en la sección Play Games Services de Play Console e indica ahí la firma de la compilación. Si vas a comunicar un logro por partes, hazlo incremental con 100 pasos.

## Uso

%%code 2%%

Llama a `sign_in` una vez, cuando empieza el juego. Si nadie ha iniciado sesión, las demás llamadas responden `ScoresError::SignedOut` y el juego sigue. `show_board` y `show_achievements` abren las páginas que dibuja el sistema.

Una puntuación llega desde el dispositivo de quien juega, así que se puede falsificar. Comprueba en tu propio servidor todo lo que tenga valor.
