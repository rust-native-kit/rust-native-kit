<!-- english: 49a28eed3454 -->
# Crear un componente propio

Un botón con tu estilo, una fila de estrellas, una tarjeta: escríbelo una vez como función y, si lo necesita más de una app, ponlo en un paquete.

El kit trae las vistas que necesita cualquier app. Todo lo demás lo construyes a partir de ellas, y se usa igual que una vista del kit. [El ejemplo de la valoración](../../examples/rating/src/lib.rs) es un paquete completo con un solo componente: una fila de estrellas.

%%code 1%%

## Un componente es una función

Dentro de una app, un componente es una función que devuelve una vista. Márcala con `#[component]` cuando tenga estado propio.

%%code 2%%

| Qué necesita el componente | Cómo lo recibe |
| --- | --- |
| Un valor que también cambia el componente, como el número de estrellas | `State<T>`: la app y el componente leen y escriben el mismo valor |
| Un valor que solo cambia la app | un valor normal, o `impl Fn() -> T` si sigue un estado |
| Un evento, como una pulsación | `impl Fn(...) + 'static`, al que llama el componente |
| Opciones que la mayoría de las apps no toca | métodos de un struct que devuelve la función, cada uno con su valor predeterminado |

Para las opciones, devuelve un struct e implementa `View` en él. El struct guarda lo que eligió la app, e `into_node` construye las vistas.

%%code 3%%

`row! {}.children(...)` acepta cualquier número de vistas de un iterador. Pon un `.label(...)` a los botones sin texto, para los lectores de pantalla.

## Ponlo en un paquete

Un paquete de componentes es una biblioteca de Rust normal.

%%code 4%%

%%code 5%%

- Indica `rust-native-kit` por su línea, `"0.2"`. La versión de parche la elige la app. Si también mantienes una app en 0.1, conserva para ella una versión compatible del paquete compartido.
- Indica una imagen del paquete con `asset!("assets/star.png")`. Apunta a la carpeta del paquete, así que la misma ruta en una app nunca entra en conflicto. Consulta [Imágenes dentro de un paquete](images.md#images-inside-a-package).
- Una fuente del paquete se indica por su familia, igual que una de la app. Consulta [Fuentes dentro de un paquete](fonts.md#fonts-inside-a-package).

## Úsalo en una app

%%code 6%%

No hace falta nada más: ni registrarlo ni tocar un proyecto nativo. Mientras escribes el paquete junto a una app, dile a `rnkit dev` que vigile también su carpeta:

%%code 7%%

Un cambio en las pantallas de la app se recarga sin reiniciar. Un cambio en el paquete vuelve a compilar la app y la inicia de cero.

## Pruébalo

Un componente se prueba sin dispositivo. `rnkit-test` ofrece un renderer que mantiene las vistas en memoria.

%%code 8%%

Ejecuta `cargo test`. [La prueba del ejemplo](../../examples/rating/tests/rating.rs) es el archivo completo.

## Un componente a partir de una clase de la plataforma

Cuando no te sirve ninguna vista del kit, como con un mapa o un reproductor de video, el componente puede colocar una clase de vista de la propia plataforma. Se hace con una función que tiene un módulo por plataforma; consulta [APIs de plataforma](../native/index.md). Da a las demás plataformas algo que mostrar:

%%code 9%%

Dos cosas que conviene saber antes de elegir esta vía:

- Usa [`#[native_view]`](../native/index.md#hot-reload-for-a-platform-view) para un objeto de la plataforma que deba funcionar durante la recarga en caliente. La app aporta su fábrica y la pantalla envía los valores que muestra.
- Un componente que necesita código propio en Swift, Kotlin, C# o JavaScript lo lleva en el mismo paquete; consulta [Paquetes nativos](../tools/packages.md).

## Publícalo

%%code 10%%

Un paquete de componentes se publica como cualquier biblioteca de Rust. Mantén `assets/` entre los archivos publicados: Cargo lo incluye, salvo que `include` o `exclude` lo dejen fuera en Cargo.toml. Cuando un cambio rompa las apps que usan el paquete, sube el primer número de la versión que no sea cero.
