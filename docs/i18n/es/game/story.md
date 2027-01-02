<!-- english: c6e902a2bd02 -->
# Pantallas, diálogos y objetos

## Menús e indicadores

Todo lo que va encima del juego es un **Widget**: etiquetas, botones, imágenes, medidores, sticks y paneles. Elige **Create → Add HUD button** y colócalo respecto a un borde o al centro, para que encaje en cualquier pantalla.

- Un panel ordena a sus hijos en una fila o una columna, y **Scroll children** crea una lista.
- **Several lines** divide el texto en líneas. El coreano y el japonés se cortan dentro de las palabras donde está permitido.
- El teclado y el mando pasan de un botón a otro sin que tengas que hacer nada.
- Se pueden arrastrar cosas de un lugar a otro con **Carry as** y **Accepts**.

%%code 1%%

Busca el botón una sola vez con `player.button("Resume")`.

## Diálogos

Escribe personajes, objetos y misiones en un solo archivo de texto, y regístralo con el tipo `story`.

%%code 2%%

1. En Studio, elige **Add dialogue panel**. Cambia su aspecto y conserva los nombres de sus partes.
2. Añade **Talker** al personaje y escribe `elder` en **Talk**.

Un proyecto nuevo no necesita código para esto. El héroe se queda quieto durante los diálogos.

Antes de empezar el juego, los errores se muestran con su archivo y su línea. Studio también tiene un editor para estos archivos.

| Línea | Qué hace |
| --- | --- |
| `Name: words` | Alguien habla. `: words` es el narrador. |
| `> words`, `> [gold >= 10] words` | Una respuesta, y otra con un requisito |
| `if herb, not herbs.done` … `else` | Todo tiene que cumplirse |
| `give`, `take`, `set` | Cambiar objetos y números |
| `start`, `finish` | Misiones. `finish` recoge y recompensa. |
| `tell open_gate` | Llamar a tu código, en `ProjectScene::told` |

## Objetos e inventario

`Progress` contiene el inventario, los números, las misiones y los logros. Guárdalo con tu juego.

%%code 3%%

**Add bag panel** crea un inventario con 24 espacios. Se abre con I. Al arrastrar se mueven y se juntan los objetos.

## Otros idiomas

La frase que escribiste es su propia clave. Registra `{ "Herb": "약초" }` con el tipo `texts` y el id `texts.ko`, y llama a `book.speak("ko")`. Una frase sin traducción queda como está escrita. `book.texts().template(&book.story)` crea el archivo para quien traduce.

## Logros

%%code 4%%

`progress.new_achievements(&book.story)` informa de cada uno una sola vez. [Game Center y Google Play](/guide/scores) los toman de ahí.
