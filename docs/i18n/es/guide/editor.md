<!-- english: dd96ae4ce283 -->
# Un editor propio

El paquete `rnkit-editor` lleva el teclado al texto que dibuja tu propia app: una página con sus fuentes, una diapositiva o una celda. Si el texto lo puede dibujar el sistema, usa [`text_field` y `text_area`](./text-input.md).

%%code 1%%

## Escribir

%%code 2%%

`Typed` es un texto y lo que hay seleccionado en él, de `from` a `to`. El cursor está en `to`. Las posiciones se cuentan en unidades UTF-16, igual que hacen los teclados de los dos sistemas.

- El closure devuelve el texto sobre el que trabaja el teclado. `None` oculta el teclado.
- `on_type` recibe todos los cambios, letra a letra. Mientras `composing` es true, el teclado todavía está componiendo una letra coreana o una palabra japonesa. Dibújala como cualquier otro texto.
- Lo que devuelve el closure después de un cambio es lo que vale. Si una app convierte las comillas rectas en tipográficas, basta con que devuelva el otro texto.

La vista en sí no muestra nada. Colócala donde está el cursor, con una línea de alto: el sistema pone a su lado las sugerencias y la lista del teclado japonés.

## Un documento largo

Entrega el párrafo del cursor, no el documento entero. Dos llamadas te ayudan con lo que hay alrededor:

- `change(old, new, caret)` indica qué se reemplazó: desde dónde, hasta dónde y por qué. Aplícalo al documento.
- `on_delete_at_start` avisa cuando se pulsa la tecla de borrar y no hay nada antes del cursor. Une el párrafo con el anterior.

## El teclado

`on_keyboard` indica qué parte de la ventana tapa el teclado, para que la página pueda subir el cursor por encima. El usuario puede cerrar el teclado y seguir leyendo. Cuando vuelva a tocar el texto, cambia el número de `recall` y el teclado reaparece.

Los demás sistemas muestran un área de texto en su lugar, suficiente para probar un documento en tu equipo.
