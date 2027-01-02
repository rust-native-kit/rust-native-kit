<!-- english: b4798b1bc65a -->
# Compatibilidad entre versiones

Con qué puede contar una app cuando pasa a una versión más nueva.

Rust Native Kit todavía no ha llegado a la 1.0. Las versiones de una misma línea, como 0.4.0 y 0.4.7, encajan entre sí: una app de esa línea compila con todas sus versiones posteriores. Una línea nueva, como 0.5, puede cambiar la API, y su [guía de actualización](./upgrade) detalla cada cambio. A partir de la 1.0, la línea es el primer número.

## Cubierto

- Todo elemento documentado de `rust-native-kit`, sus features y los nombres de su prelude. Solo se añaden nombres al prelude en una línea nueva, porque podrían ocultar un módulo de tu app.
- Los elementos documentados de `rnkit-test` y de los paquetes que añades tú, como `rnkit-media`.
- Los ajustes de `Cargo.toml` en `[package.metadata.rnkit]`.
- Los comandos y las opciones de `rnkit`, y los campos de su salida JSON. Se puede añadir un campo.
- Las funciones a las que llaman los archivos de `hosts`. [`rnkit upgrade`](./upgrade#native-projects) fusiona los cambios en esos archivos.
- El puente entre una app publicada y sus [actualizaciones](../ota).

## No cubierto

- Lo que la documentación no muestra, `__private` y los paquetes que solo usa el propio kit.
- Los bindings generados de las plataformas. Siguen a los SDK de Apple, Google, Microsoft y la web.
- El aspecto de un control nativo. Lo decide el sistema, y puede cambiarlo.
- El texto de los mensajes y los registros.

## Tipos que pueden crecer

Los tipos como `Permission` son `non_exhaustive`: una versión posterior puede añadir un valor. Pon un brazo `_` en cada `match` sobre uno de ellos.

%%code 1%%

## Eliminación

Antes de desaparecer, un elemento pasa al menos una línea marcado como obsoleto, y el compilador indica qué lo reemplaza.

## Cómo se comprueba

Con cada push se compara la API pública con la de la última versión, y se compilan y prueban las apps de ejemplo de esa versión con el código nuevo. También se compila el código Rust de esta documentación. Consulta las [comprobaciones](../../.github/workflows/checks.yml).
