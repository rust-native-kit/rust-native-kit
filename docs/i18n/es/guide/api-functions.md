<!-- english: c99d192d0b79 -->
# Funciones de API, archivos y bases de datos

Marca una función con `#[api]` cuando use la red, un archivo, una base de datos, un hilo o una biblioteca de Rust que los use. Tus pantallas la llaman como a cualquier otra función y se siguen recargando en caliente.

Para HTTP, añade `"http"` a las features de `rust-native-kit`. En [Red](./networking.md)
se explican la elección de features, los reintentos, la renovación de la sesión, las
transferencias, la caché, los sockets, gRPC y el diagnóstico.

%%code 1%%

Una pantalla la llama tal cual:

%%code 2%%

## Por qué hace falta la marca

Mientras `rnkit dev` está en marcha, y después de una [actualización OTA](/ota), tus pantallas se ejecutan en un intérprete dentro de la app. Gracias a eso, lo que guardas se ve en un segundo. El intérprete no tiene sockets, ni archivos, ni bibliotecas de C.

Una función marcada con `#[api]` sigue siendo código máquina en la app. Las pantallas le envían los argumentos, se ejecuta en la app y devuelve el resultado.

En una app creada con `rnkit build`, la marca no hace nada: la función se llama directamente, sin ninguna penalización.

## Qué puede recibir y devolver una función `#[api]`

| | |
| --- | --- |
| La función | Una `fn` normal o una `async fn`, fuera de cualquier `impl` |
| Argumentos | Valores, o referencias `&` a ellos. No `&mut` |
| Resultado | Cualquier valor, también un `Result` |
| Tipos | Todo lo que serde pueda escribir y leer: deriva `Serialize` y `Deserialize` |

Añade serde a tu app una sola vez:

%%code 3%%

El estado, las vistas y los closures se quedan del lado de las pantallas. Pasa los valores que contienen.

## Abrir un servicio nativo una sola vez

Una app nativa puede guardar una base de datos, el cliente de un SDK o un pool de
conexiones en `Service<T, E>`. Defínelo junto a las funciones `#[api]` en `src/api.rs`. La
primera llamada lo abre en un worker que admite bloqueos. Si sale bien, todas las ventanas
y las pantallas que se reemplacen comparten el resultado mientras viva el proceso. Si falla
la inicialización, la siguiente llamada puede volver a intentarlo.

%%code 4%%

Este ejemplo es para los cuatro hosts nativos. Para compilar para el navegador, aporta una
implementación de la función propia del navegador. La VM de las pantallas usa el cuerpo
original del host y solo necesita que los argumentos y el resultado se puedan serializar.

Usa `Service::new(open)` cuando tu tipo de error implemente `From<ComputeError>`.
`with_error` acepta una función de conversión para el tipo de error de una biblioteca.
`get().await` devuelve una referencia compartida para llamadas cortas que no bloquean.
`run` lleva la operación al runtime asíncrono; sus entradas, el future, el resultado y el
error tienen que ser `Send`. Si descartas el future que espera el resultado, se pide la cancelación en un
punto de cesión. Al cerrar sesión, restablece los datos propios de la cuenta: abrir un
servicio una sola vez no liga su vida a la del usuario que inició sesión.

Deja las credenciales de la plataforma en el host. El
[almacenamiento nativo](device.md#native-storage) se ocupa de las rutas del sistema y los
almacenes de claves. En un simulador, `rust_native::dev::local_server(8080)` construye la
URL de desarrollo. En un dispositivo físico, usa un endpoint explícito.

## Avisar a una pantalla cuando ocurre algo

Si un cliente nativo ofrece un stream asíncrono, dale al host un `Callback<T>`. RNKit
reenvía los valores en el hilo de la interfaz, en el orden en que llegan, y cancela la
suscripción cuando se cierra su propietario. El siguiente ejemplo usa un servicio `CLIENT`
ya existente, cuyo método `unread_counts()` devuelve un stream `Send + 'static` de valores
`u64`.

%%code 5%%

Crea el callback en la pantalla que debe recibir las novedades.

%%code 6%%

Para un bucle de recepción asíncrono propio, usa
`changed.listen(move |sender| async move { ... })`. Las dos funciones auxiliares se
ejecutan en el runtime nativo. Al cerrarse el propietario, la suscripción se detiene aunque
esté inactiva esperando el siguiente evento. Un bucle de recepción tiene que ceder el
control para que se pueda cancelar.

Cuando un SDK ya entrega los eventos en su propio hilo, pásale un clon del callback y llama
a `changed.call(value)` desde ese hilo. Detén el emisor si la llamada devuelve `false` o si
`changed.is_closed()` es true. Los clones de un callback comparten una sola cola.

Si una pantalla de reemplazo no logra arrancar, la actual sigue recibiendo eventos. Una
recarga correcta cierra los callbacks antiguos y descarta los futures `#[api]` sin terminar
de las pantallas anteriores. Recargar no deshace escrituras ni peticiones que ya salieron
de la app.

## Dejar un paquete fuera de las pantallas

Un paquete que no se puede compilar para el intérprete detiene la recarga en caliente de toda la app. `rnkit dev` te dice cuál es:

%%code 7%%

Haz lo que indica y usa el paquete solo dentro de funciones `#[api]`:

%%code 8%%

%%code 9%%

Escribe el nombre del paquete dentro de la función, como arriba, o pon ahí las líneas `use`. Un `use` al principio del archivo se compila también para las pantallas.

También puedes dejar fuera un módulo entero. Entonces solo pueden llamarlo las funciones `#[api]`:

%%code 10%%

## Mostrar la hora local del dispositivo

Usa `SystemTime::now()` para una marca de tiempo e `Instant::now()` para el tiempo
transcurrido. Para mostrar la hora local del dispositivo, deja que la app busque el
desfase de la fecha que vas a mostrar. Así también se tiene en cuenta el horario de verano.

%%code 11%%

%%code 12%%

Desde la pantalla, pasa a `local_label` los segundos Unix. Para la fecha de hoy, usa
`device::today()`. Deja `chrono::Local` en una función del host: en el intérprete puede
necesitar funciones del navegador como `getTimezoneOffset`, y si desactivas esas features
puedes acabar con UTC sin ningún aviso.

## Qué ocurre al guardar

| Cambias | `rnkit dev` |
| --- | --- |
| Una pantalla o un componente | Actualiza la pantalla en marcha si el cambio se puede recargar |
| El cuerpo de un método normal de un modelo que solo usa la interfaz | Puede recargarse en el mismo proceso nativo |
| Pruebas en un archivo declarado solo con `#[cfg(test)] mod tests;` | No toca la app en marcha, con la estructura de módulos estándar de Rust |
| Una función `#[api]` | Vuelve a compilar la app y la inicia |
| Una función auxiliar compartida con una función `#[api]`, aunque esté en otro archivo | Vuelve a compilar la app y la inicia |
| Un módulo que se deja fuera de las pantallas | Vuelve a compilar la app y la inicia |

Busca `Native rebuild required by` en el registro de desarrollo. Cuando se puede
identificar la declaración, el mensaje incluye su nombre y su ubicación, por ejemplo
`#[api] fn load_profile at src/api.rs:83`.

Usa [`dev::state`](/start/hot-reload#keep-a-value-for-sure) para conservar un valor pequeño
y no sensible en estos reinicios automáticos.

En un `#[model]` con un nombre único, el kit compara los métodos inherentes normales con el
código nativo de todo el paquete, incluidas las llamadas indirectas. Si editas solo un
cuerpo que usa la interfaz, el proceso nativo puede seguir vivo. Los cambios en los campos
del modelo, las firmas, las implementaciones de traits, las importaciones, las funciones
auxiliares normales o un método usado por código nativo pueden provocar una compilación.
Con nombres ambiguos o archivos fuente indirectos se aplica la comprobación más prudente.
Para una sección reutilizable de una pantalla, usa `#[component]` y devuelve `impl View`.
Así puedes editar su disposición y sus manejadores sin reiniciar la app.

En el caso de las pruebas, el kit mira la declaración en el módulo padre, porque un archivo
llamado `tests.rs` también puede contener código de producción. Mantiene la comprobación
prudente cuando un paquete usa `#[path]` o las macros `include!`, `include_str!` o
`include_bytes!` de Rust, ya que otro módulo podría usar el mismo archivo. Los cambios en la
propia declaración todavía pueden exigir una compilación.

La comprobación no sigue las dependencias hacia otros paquetes ni vigila los archivos
generados fuera de `src/`. Después de cambiar alguno de ellos, pulsa `R`.

## Actualizaciones OTA

Una actualización cambia las pantallas. No puede cambiar una función `#[api]`, porque es código máquina de la app que está en la tienda.

`rnkit ota pack` enumera las funciones `#[api]` a las que llama la actualización. Con un
[registro de la compilación de tienda](/ota#check-a-store-build), también compara sus claves
completas antes de firmar. La app vuelve a comprobarlo antes de mostrar la actualización. Si
una función falta o ha cambiado, la app conserva la pantalla anterior y registra
`api functions changed` con el nombre de la función.

La clave de cada función incluye el mismo código compartido que comprueba `rnkit dev`. Si
una compilación de tienda antigua incluía código de pruebas en sus claves, compara la
actualización nueva con el registro de esa compilación antes de publicarla. Cuando ese
código cambie, publica una nueva compilación de tienda. Las apps creadas con las claves
antiguas, que solo cubrían la función, también necesitan una compilación nueva para aceptar
actualizaciones que llamen a estas funciones.

## Reglas que conviene recordar

- Una función `#[api]` se ejecuta en el hilo de la interfaz, como un manejador. El trabajo largo va en una `async fn` que use await, o en [`compute`](/guide/background).
- Una `async fn` se ejecuta con el runtime de Tokio del kit, así que dentro de ella funcionan los tipos de Tokio.
- Un panic dentro de una función `#[api]` termina esa llamada. La pantalla que la llamó se detiene, igual que con un panic propio.
