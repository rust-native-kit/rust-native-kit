<!-- english: ec291bbbf936 -->
# Publicar un juego

%%code 1%%

Compila para Windows en Windows, y para iPhone y Mac en un Mac. `--target ios-sim` es para el simulador. `rnkit game doctor --target android` te dice qué falta, para no esperar en vano a que compile.

## En game.json

%%code 2%%

- **icon** es un PNG de 1024 × 1024 sin transparencia.
- **build** tiene que aumentar con cada envío a una tienda.
- **orientation** es `landscape`, `portrait` o `any`.
- **android** crea un paquete que puede usar compras, clasificaciones, mandos y vibración. Los proyectos nuevos lo traen. Las claves son las mismas que para [una app](/start/settings).

Una compilación para iPhone contiene un archivo de privacidad que dice que no se recopilan datos. Si tu juego recopila alguno, pon tu propio `PrivacyInfo.xcprivacy` en el proyecto.

## Compras

Enumera lo que vendes en un archivo de historia. Los nombres son los ids de producto de la tienda.

%%code 3%%

En [Compras en la app](/guide/store) se describe el paquete que se comunica con las tiendas. Para cada compra que llega:

1. Espera si está `pending`.
2. Llama a `progress.deliver(&book.story, &purchase.product, &purchase.id)`. Entrega cada compra una sola vez, también cuando la tienda la comunica dos veces.
3. Guarda. Solo entonces avisa a la tienda con `finish`, o con `consume` si es algo que se puede volver a comprar.

Si lo que vendes tiene valor, comprueba la compra en tu propio servidor.

## Clasificaciones

[Clasificaciones y logros](/guide/scores) trata de Game Center y Google Play Games.

## Qué se ha probado

| | Estado |
| --- | --- |
| Mac (Apple silicon) | Juegos, Studio, paquetes |
| Windows con Direct3D 12 | Juegos, Studio, paquetes |
| iPhone 17 | Juegos solos y dentro de una app, 60 y 120 fotogramas por segundo |
| Android | Solo en el emulador. Todavía no en un teléfono. |
| Linux | Servidores y herramientas. Sin paquete para jugadores. |
| Web | No compatible |

Esto está escrito y compila, pero no se ha probado de verdad: la vibración de un mando, y las compras y clasificaciones de un juego en una tienda. Todavía no hay un paquete para anuncios.

Queda un problema abierto: el iPhone se reinició por sí mismo en una ocasión, durante horas de pruebas en enero de 2027. No se conoce la causa y no ha vuelto a ocurrir.

El motor es joven. Los nombres de la API de Rust todavía pueden cambiar, y el [registro de cambios](https://github.com/rust-native-kit/rust-native-kit/blob/main/CHANGELOG.md) te dice cuándo.
