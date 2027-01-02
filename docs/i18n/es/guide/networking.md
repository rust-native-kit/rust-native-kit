<!-- english: 8094855fa242 -->
# Red

Activa los clientes que use tu app. Pon las peticiones en `src/api.rs`, comparte los datos en un
`#[model]` y lee el resultado en una pantalla. En los hosts de depuración, HTTP, WebSocket y gRPC
envían su actividad a [DevTools](../devtools.md).

| Necesitas | Feature de Cargo | Paquete | Primera llamada |
| --- | --- | --- | --- |
| JSON, datos binarios, subidas o descargas | `http` | [rnkit-http](https://crates.io/crates/rnkit-http) | `ApiClient::new` |
| Reutilizar una lectura entre pantallas o cargar páginas | `query` | [rnkit-query](https://crates.io/crates/rnkit-query) | `QueryCache::new` o `pager` |
| Tramas de texto, binarias o JSON en un socket bidireccional | `websocket` | [rnkit-websocket](https://crates.io/crates/rnkit-websocket) | `Socket::new` |
| Un servicio protobuf existente | `grpc` | [rnkit-grpc](https://crates.io/crates/rnkit-grpc) | `GrpcClient::new` |
| Leer desde Rust un diagnóstico acotado | `network` | [rnkit-network](https://crates.io/crates/rnkit-network) | `rust_native::network_events` |

Una pantalla suelta puede usar [resource](./state.md) sin caché. Una biblioteca de base puede
depender directamente de un crate concreto; ahí se importan `rnkit_http::ApiClient` o
`rnkit_grpc::GrpcClient`. En una app de RNKit, los nombres de los clientes vienen de
`rust_native::prelude::*`.

## Activar las features

Conserva la versión y las features que puso `rnkit init`. Para los dos primeros ejemplos, edita la
entrada que ya existe en la raíz del workspace. Deja como está el `rust-native-kit.workspace = true`
de la app.

%%code 1%%

Ejecuta `cargo check` una vez para actualizar el lockfile. Usa `rnkit check --target macos
--locked --json`, u otra plataforma activada. Añadir una dependencia, cambiar las features o cambiar
una función nativa exige compilar el host de nuevo. En una app ya publicada, incluye esos cambios en
un binario nuevo antes de dirigir una [actualización OTA](../ota.md) a sus pantallas. Reemplazar una
pantalla puede descartar consultas transitorias; los datos que deban durar van en el host.

### Host y pantalla

- Pon en el host los clientes, las credenciales, los clientes generados y los handles de servicios
  nativos. Pon `#[api]` en funciones libres. Devuelve datos propios y errores pequeños que se puedan
  serializar. La [guía de API](./api-functions.md) trata serde y los callbacks.
- Protege las importaciones, las variables estáticas y las funciones auxiliares exclusivas del host
  con `#[cfg(not(rnkit_vm_guest))]`. La macro se encarga del cuerpo de la función marcada. Sus tipos
  de argumento y de retorno tienen que existir en los dos lados. Las compilaciones para el navegador
  también compilan a WebAssembly.
- Llama a los métodos asíncronos nativos dentro de `task`, `resource`, `query`, una acción o un
  servicio. Ahí el host de RNKit entra en un runtime de Tokio. Un cliente de Rust independiente
  necesita un runtime de Tokio con E/S y tiempo activados. Los clientes de navegador se ejecutan en el
  bucle de eventos del navegador.
- En producción, usa HTTPS y WSS. En un simulador o en el emulador estándar de Android,
  `rust_native::dev::local_server(8080)` y `rust_native::dev::local_socket(8080)` encuentran el equipo
  de desarrollo. En un dispositivo físico, usa un endpoint al que se pueda llegar. Comprueba el
  [acceso a Internet en Android](./permissions.md), la política de transporte local y las
  [reglas CORS](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS) del navegador.

## HTTP

En `src/api.rs`, define un cliente por origen. El ejemplo espera un texto JSON como `"North"`.
Sustituye el origen y la ruta por los de tu servicio.

%%code 2%%

`ApiClient::from_url` acepta un texto en tiempo de ejecución. Las rutas relativas, también con una
barra inicial, quedan bajo la ruta base. Usa `.query("q", term)` para codificar un parámetro. El
cliente rechaza las rutas absolutas a otros orígenes, las credenciales en la URL, los fragmentos y las
rutas que se salen del prefijo. No mezcles con las rutas los identificadores que da el servidor.

| Llamada | Comportamiento |
| --- | --- |
| `get`, `head`, `post`, `put`, `patch`, `delete` | Inician un constructor de petición que toma prestado el cliente |
| `header`, `bearer`, `auth` | Definen una cabecera explícita, un token bearer o una sesión renovable |
| `body(value)` | Serializa un cuerpo JSON. Un texto se convierte en un texto JSON entre comillas |
| `upload(bytes)` | Envía los bytes exactos. Define el tipo de contenido que pida el endpoint |
| `json::<T>().await` | Exige una respuesta correcta, deserializa el JSON y devuelve `ApiError::Decode` si los datos no son válidos |
| `bytes().await` | Devuelve un `Vec<u8>` |
| `send().await` | Acepta una respuesta correcta, también un 204 vacío, y descarta el cuerpo recibido |
| `response().await` | Lee en el host el estado, las cabeceras y los bytes de una respuesta correcta. Conviértelos en un DTO antes de devolverlos |

Por defecto hay 30 segundos por intento, 10 segundos para una conexión nativa, 16 MiB por respuesta y
ningún reintento. `retry(n)` permite hasta cinco intentos más en GET y HEAD ante un error de
transporte, un tiempo agotado o un HTTP 502–504. Aunque se agote el tiempo, la escritura puede haberse
hecho en el servidor: consúltalo antes de volver a enviarla. Las peticiones nativas no siguen
redirecciones. Las del navegador siguen el [comportamiento de Fetch](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API)
de la plataforma. El navegador controla los tiempos de conexión y el acceso a las cabeceras de la
respuesta.

Decide en tu producto qué significa cada `ApiError::Status(code)`. Trata por separado los tiempos
agotados, la falta de conexión, la decodificación y `ResponseTooLarge`. El enum es no exhaustivo.
Muestra en la pantalla un texto traducido. Aunque el transporte haya ido bien, todavía puede haber un
error de decodificación.

### Renovación de la sesión

Crea un `BearerSession::new(&token, refresh)` por cada cuenta con la sesión iniciada. `refresh` es una
fábrica asíncrona que devuelve `Result<String, ApiError>`. Para renovar, usa un cliente independiente o
una petición sin esa sesión. Llama a `BOOKS.get("me").auth(&session).json::<Profile>().await` en el
host. Un 401 en GET o HEAD permite una renovación y una repetición. Las lecturas simultáneas con el
mismo token comparten una renovación correcta. Las escrituras nunca se repiten automáticamente. Al
cerrar sesión, llama a `session.clear()` y descarta los datos de la cuenta. Una renovación tardía no
puede revivir una sesión borrada. No pongas los tokens en el estado de las pantallas, las URL, las
etiquetas de diagnóstico ni los registros.

### Transferencias

Para una URL de almacenamiento firmada y de confianza, crea aparte un `ApiClient::signed_urls()`. Este
cliente acepta URL HTTP(S) absolutas y rechaza `bearer` y `auth`. Añade solo las cabeceras que exija
quien firmó la URL.

%%code 3%%

Este ejemplo, para archivos pequeños, hace pasar los bytes por la frontera con la pantalla. Para una URL
firmada privada o una transferencia grande, pasa en su lugar un ID de archivo y obtén en el host tanto
la URL como los bytes. Los clientes guardan el cuerpo en memoria. El progreso incluye la dirección, los
bytes, el total si se conoce y el número de intento. Ten en cuenta que el total puede ser desconocido,
y reinicia el indicador en cada intento. En el navegador, el progreso de subida refleja la entrega al
búfer: espera la respuesta para dar la subida por buena.

## Consultas

El siguiente modelo usa las dos funciones HTTP de arriba. Añade `mod api;` e importa el modelo donde
haga falta. Mantén pequeña la clave reactiva de la pantalla.

%%code 4%%

Una pantalla lee `let title = model::<Library>().title(selected_id);` y se vincula a `title.with(...)` o
`title.get()`. Trata `AsyncState::Idle`, `Pending`, `Ready(value)` y `Failed(error)`. Pon `switch_view`
alrededor de la parte que cambia. Si el contenedor de desplazamiento y los controles de entrada siguen
montados, se conservan la posición y el foco cuando cambia el estado de la conexión.

- El handle de modelo predeterminado guarda en caché 64 entradas durante 30 segundos. Para una caché a
  medida, usa `QueryCache::new(ttl)` o `QueryCache::bounded(ttl, capacity)` en un propietario
  compartido. Las instantáneas del tamaño de una página pueden usar `Rc` dentro de la interfaz.
- Incluye en la clave **todas** las dimensiones de una lectura. Un libro privado puede necesitar la
  cuenta, el espacio, el libro, los filtros, la fecha y el idioma. Usa un solo cargador por cada
  espacio de claves. Un único ID numérico basta solo para el ejemplo público.
- Las claves iguales comparten la petición pendiente. Cada pantalla es dueña del estado de su
  resultado. Cuando ya no espera ninguna, se descarta el trabajo pendiente. Los fallos
  nunca se guardan en caché. `fetch(key, loader)` es la forma de un solo uso. `peek(&key)` lee un valor
  vigente sin suscribirse.
- La caducidad afecta a las lecturas posteriores. `refresh_on_focus` busca datos caducados cuando la
  app pasa de inactiva a activa; no programa ningún temporizador periódico. `query.reload()` y
  `cache.invalidate(&key)` vuelven a pedir los datos de los lectores montados. `set(key, value)`
  publica un valor confirmado. Al cerrar sesión, borra la caché y, a la vez, cambia la cuenta activa o
  desmonta sus pantallas.
- `optimistic` muestra el valor nuevo de inmediato. Si falla o se cancela, restaura el último valor
  confirmado, salvo que lo haya sustituido una operación más reciente. Pon en serie las escrituras que
  dependen unas de otras con una `task_queue`. Descartar una petición no deshace un cambio que el
  servidor ya aceptó.

### Paginación por cursor

Devuelve `Result<QueryPage<Item, Cursor>, E>` desde un cargador que reciba `Option<Cursor>`. Crea
`let pages = pager(api::load_page);` y llama a `pages.load_more()` en la primera aparición y al llegar
al final de la lista. Lee `pages.rows()`, `pages.status()` y `pages.has_more()`. Mientras haya una
llamada pendiente, no se hacen duplicadas. Si falla una página, se conservan los elementos anteriores y
el cursor para reintentar. Al final, devuelve `next: None`. Un cursor repetido detiene las cargas
siguientes. Cuando cambie un filtro o la cuenta, llama a `pages.reset()` y vuelve a cargar la primera
página.

## WebSocket

Activa `websocket`. La siguiente suscripción nativa acepta un texto JSON por trama. La pantalla aporta
un callback que pertenece a la pantalla o el componente de la suscripción.

%%code 5%%

Iníciala una sola vez en el propietario, por ejemplo con
`task(api::watch_titles(callback(move |event| latest.set(Some(event)))));`.
`Callback::forward` es una función auxiliar nativa: descarta el stream cuando el propietario desaparece
o se reemplaza el guest. En el navegador, lee el stream en una tarea asíncrona de la pantalla con
`futures_util::StreamExt`, y fíjalo con pin antes de llamar a `next().await`. Para texto simple o datos
binarios, usa `socket.frames()`. Un stream mantiene vivo su socket.

- `connect().await` espera el primer handshake y devuelve el error inicial. `start()` devuelve un
  handle de inmediato. Clonar el handle comparte la conexión; iniciar dos veces abre dos.
- `states()` entrega el estado actual y los cambios posteriores. Los cambios muy rápidos pueden
  agruparse. `state()` lee una instantánea. Usa `set_active(false)` para pausar y `set_active(true)`
  para reanudar. `close()` es definitivo.
- La reconexión es opcional. Un fallo pasajero se comunica a los suscriptores antes de reintentar. Al
  reconectar, restablece las suscripciones de tu aplicación y vuelve a sincronizar. Un cierre normal
  con el código 1000 es definitivo.
- `send(&message)` codifica JSON. `send_text` y `send_bytes` envían tramas. Una escritura correcta
  indica que el transporte la aceptó; los acuses de recibo los define el servidor. Las escrituras sin
  conexión fallan y nunca se repiten después de reconectar.
- Por defecto hay 10 segundos para el handshake o una escritura, un límite de 1 MiB por mensaje y una
  cola de 32. Configura `timeout`, `max_message_bytes` o `capacity` antes de iniciar. Trata
  `QueueFull`, `Lagged(n)`, `Decode` y `TooLarge`. Vuelve a sincronizar a un consumidor que se quedó
  atrás.

## gRPC

Activa `grpc` y deja el código generado de tonic 0.14 en tu crate de protocolo. RNKit aporta el
transporte. Las definiciones de servicios, la autenticación, los metadatos, la compresión y la
reanudación de streams quedan a cargo de la aplicación. Por ejemplo, con el servicio de salud generado de
`tonic-health = "0.14"` en las dependencias del host, una petición unaria queda así.

%%code 6%%

En apps reales, usa un origen configurado. Reutiliza un mismo `GrpcClient` para las llamadas repetidas:
sus clones comparten el canal nativo. Si varias ventanas usan el mismo servidor, inicialízalo en un
servicio. `GrpcEndpoint::new(origin)` permite añadir `connect_timeout(seconds)`,
`keep_alive(interval_seconds, timeout_seconds)` y `keep_alive_while_idle(bool)` antes de
`connect_lazy()`. La conexión se establece cuando hace falta. El origen tiene que ser HTTP(S), sin ruta,
consulta ni credenciales.

En los hosts nativos, los clientes generados usan HTTP/2. La función auxiliar para llamadas unarias añade
un plazo de gRPC. Para un stream largo, elige aparte una política de cancelación. Convierte los mensajes
generados en valores serializables de la app antes de enviarlos a una pantalla. Detén el lector cuando se
vaya el propietario. Un estado que cruza la frontera de la API se convierte en `GrpcError::Status(code)`.

En la web, dirige el cliente a un
[endpoint o proxy gRPC-Web](https://github.com/grpc/grpc-web). Permite en CORS las cabeceras de petición y
de respuesta necesarias. Usa llamadas unarias, o el streaming del servidor que admita ese endpoint. El
keepalive de HTTP/2 nativo y el acceso directo con `channel()` solo existen en nativo. Prueba el modo de
streaming real del servidor y los búferes del proxy.

## DevTools

En un host de depuración, los clientes registran automáticamente. Inicia `rnkit dev` y abre **Network** en
[DevTools](../devtools.md). La feature adicional `network` solo hace falta para leer o borrar los registros
directamente desde la fachada.

%%code 7%%

El registro guarda como máximo 256 eventos recientes por proceso. De cada uno anota la operación, el
protocolo, el tiempo transcurrido, los bytes observados, el resultado y el estado cuando lo hay. Una `label`
estática puede distinguir las operaciones HTTP. Usa nombres de operación cortos y sin datos de la cuenta.
gRPC indica el nombre del método. Quedan fuera las URL, las cabeceras, los cuerpos de petición y respuesta,
los motivos de cierre y los errores de texto libre. Lo que registre tu aplicación por su cuenta es aparte.

En herramientas propias, llama a `rust_native::network_events(after, limit)` empezando por cero. Avanza por
las páginas con `next` y después consulta desde `cursor`. `dropped` cuenta las entradas sobrescritas.
`clear_network_events()` vacía el búfer del proceso. Los perfiles de release con las aserciones de
depuración desactivadas no guardan registros. La VM de las pantallas nunca registra por sí misma el tráfico
del host. La herramienta MCP `rnkit_network` devuelve los últimos 32 eventos.

## Antes de publicar

Prueba una petición fallida, la caducidad, la cancelación al navegar, las lecturas simultáneas, la
reconexión y un cierre de sesión durante la renovación. Verifica que al reconectar no se reemplacen vistas
que no tienen relación. Prueba los endpoints nativos y web que publicas. Confirma que el perfil de
release tiene desactivadas las aserciones de depuración. Mantén la CLI, la app instalada y el lockfile en
la misma [línea de versiones](../start/upgrade.md).
