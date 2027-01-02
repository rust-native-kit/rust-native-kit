<!-- english: 960e968f74cb -->
# Recarga en caliente

Mantén la app abierta mientras editas una pantalla. Cada vez que guardas, la terminal te dice si se modificó una propiedad, se reemplazó el código de la pantalla o se reinició la app nativa.

%%code 1%%

Deja el comando en marcha y edita cualquier pantalla de `src`. Funciona en simuladores, emuladores y teléfonos reales.

## Pruébalo

Ejecuta la app y abre una pantalla. Después cambia un color, un texto o un tamaño y guarda:

%%code 2%%

Pulsa el botón unas cuantas veces antes de guardar. La cuenta seguirá ahí después.

## Qué ocurre al guardar

| Cambiaste | Qué ocurre | Estado |
| --- | --- | --- |
| Un literal admitido de color, texto, tamaño o relleno en una pantalla o un componente | La propiedad cambia al momento, sin compilar | Se conserva |
| Un manejador o el cuerpo de una pantalla o un componente | El nuevo código Rust reemplaza al anterior en la app abierta | El estado compatible se puede restaurar. Usa una clave con nombre para una selección personalizada |
| Un [módulo solo de pruebas](/guide/api-functions#what-a-save-does) en la estructura estándar de Rust | La vigilancia de archivos ignora el cambio | Se conserva |
| Una función `#[api]` o [código que podría estar compartido](/guide/api-functions#what-a-save-does) | La app nativa se vuelve a compilar y se inicia | Los valores compatibles de `dev::state` se pueden restaurar |
| Una dependencia, una imagen, `Cargo.toml` o el proyecto nativo | La app nativa se vuelve a compilar y se inicia | Los valores compatibles de `dev::state` se pueden restaurar |

Un error de compilación deja la app en marcha tal como está. Si el código nuevo entra en panic al arrancar, la app conserva la última pantalla que funcionaba. Corrige el código y vuelve a guardar.

Busca `Patched` cuando cambia una propiedad y `Hot reloaded` cuando se reemplaza el
código de la pantalla. En ambos casos el proceso sigue vivo. Después de un mensaje
`Hot reloaded`, la construcción de la pantalla y `on_appear` pueden volver a
ejecutarse. Para reproducir una animación de bienvenida una sola vez, guarda una marca
en la pantalla raíz y compruébala antes de iniciar la animación.

Si la terminal muestra `Using native dev`, lee el motivo en el mismo mensaje. Cuando
las versiones no coinciden, los cambios de las pantallas pueden quedarse en la
compilación nativa. Compara `rnkit --version` en una terminal nueva con
`rust-native-kit` en el `Cargo.lock` de la app. Por ejemplo, 0.2 y 0.3 usan protocolos de inspección distintos.
Cuando al arrancar se conecta un guest ya preparado, el host aplaza su propia primera pantalla para que las tareas y suscripciones nativas de inicio se ejecuten una sola vez. Si falla la conexión de desarrollo, el host todavía puede montar la pantalla incluida en la app. En [red](../guide/networking.md) se explican la propiedad y la cancelación.
Con una dependencia por ruta, compila la CLI desde la misma copia del kit. Reinicia
`rnkit dev` después de cambiar la versión de la CLI: una sesión abierta sigue usando el
binario con el que se inició.

Los cuerpos de los métodos inherentes normales de un `#[model]` sin ambigüedad se pueden
recargar cuando solo los usa la interfaz. Tanto la vigilancia de archivos como el
generador de claves de API siguen los identificadores por los archivos fuente de la
aplicación. Un método al que llama código nativo, aunque sea a través de otro método,
sigue formando parte del host. Las firmas, las declaraciones de campos, los métodos con
atributos y las implementaciones de traits pueden seguir necesitando una compilación nativa.

Si el registro dice `Native rebuild required by impl` o nombra una función auxiliar,
revisa el archivo y la línea indicados. Un paquete con `#[api]` o `#[native_view]` puede
compartir código Rust normal con el host nativo. Deja los builders que son solo de
interfaz en funciones `#[component]` que devuelvan `impl View`. Por ejemplo, una lista
puede recibir un modelo como argumento y construir las filas, mientras el modelo conserva
los datos y sus métodos. Mover el builder puede exigir una compilación nativa; los
cambios posteriores dentro de ese componente se recargan en el mismo proceso.

`rnkit dev macos --locked` mantiene disponible la recarga en caliente. La VM usa un
lockfile privado para el wrapper que genera. Antes de compilar, la CLI compara las
versiones, los orígenes y las sumas de verificación de los paquetes con el lockfile de la
aplicación. La CLI resuelve la VM sin conexión. Si eso falla, ejecuta
`cargo fetch --locked --target wasm32-unknown-unknown` en la aplicación y lo intenta de
nuevo sin conexión. El lockfile del proyecto no cambia. Si falta una toolchain o hay una
dependencia no compatible, puede seguir haciendo falta una compilación nativa.

`Compiling` por sí solo no te dice si la app se reinició. Busca `process retained` o un
nuevo `native launch`. Consulta el
[diagnóstico de la vigilancia de archivos](../devtools.md#understand-a-native-rebuild).

## Conservar un valor con seguridad

En una recarga sin reinicio, `state` puede conservar un número, un `bool`, un `char`, un
`String` o un `Option` de uno de esos tipos. Por ejemplo, una respuesta elegida con
`state(|| None::<String>)` sigue elegida cuando editas el botón de enviar. Si la
respuesta se quitó, sigue quitada aunque el inicializador devuelva `Some`. La llamada
debe ser única entre las vistas montadas y conservar la misma ubicación en el código, la
misma ruta del inicializador y el mismo tipo.

Usa `transient_state(|| false)` para una petición en curso y
`transient_state(String::new)` para datos privados que escribe el usuario. Estos valores
quedan fuera de las instantáneas de la VM. Los campos de un modelo admiten la misma regla
con `#[model(transient)]`. Cuando la VM cambia, RNKit reinicia a la vez el trabajo
pendiente, los errores y la revisión de una `TaskQueue`. Modificar una propiedad conserva la VM actual y sus tareas.

Usa un valor con nombre para el estado que cambia de línea.

%%code 3%%

En un reinicio automático, la pantalla en marcha pasa los valores pequeños de
`dev::state` a la siguiente compilación. Usa una clave única y mantén el mismo tipo y la
misma versión. Sube el `1` cuando cambie el significado. Úsalo solo con datos que no sean
sensibles. Los valores con nombre necesitan `Display` y `FromStr`. La recuperación
automática de `Option` solo se aplica a las recargas sin reinicio.
Los [límites del reinicio](run.md) son 8 KiB por valor y 64 KiB en total.
El `state` normal empieza de cero después de un reinicio. Pulsa `R` para restablecer ambos.

## Qué puede usar el código recargado

Después de guardar, el código de tus pantallas se ejecuta dentro de la app abierta. Puede usar las vistas del kit, el estado, la navegación, `device`, y también `task`, `sleep`, `resource` y `async_action`. Durante una sesión de desarrollo, `compute` y un `#[worker]` se ejecutan al instante en el hilo de la interfaz; la app terminada lleva ese trabajo a otro hilo.

`SystemTime::now()` pide la hora actual a la app. `Instant::now()` usa un reloj monótono, así que cambiar la hora del dispositivo no afecta a los temporizadores. En [hora local](/guide/api-functions#show-the-device-s-local-time) tienes un ejemplo con `chrono::Local`.

Ahí no se puede ejecutar una biblioteca que abra sockets o archivos, ni una base de datos. Pon el código que la usa en una función marcada con [`#[api]`](/guide/api-functions). La función se queda en la app tal como se compiló, y tus pantallas la llaman y se siguen recargando. Un cambio en una función así vuelve a compilar la app, y `rnkit dev` te avisa.

Un control de la plataforma, como un interruptor de AppKit, puede participar en la
recarga en caliente mediante
[`#[native_view]`](../native/index.md#hot-reload-for-a-platform-view).
La pantalla y sus manejadores se recargan sin reiniciar; los cambios en la fábrica
registrada vuelven a compilar la app. Los closures de plataforma sin registrar pueden
seguir necesitando una compilación nativa.

## Teclas

| Tecla | Qué hace |
| --- | --- |
| `r` | Vuelve a compilar el código y recarga la app, conservando su estado |
| `R` | Vuelve a compilar la app nativa y la inicia de cero |
| `d` | Abre [DevTools](../devtools.md) |
| `q` | Termina la sesión |

## Cómo funciona

`rnkit dev` compila tus pantallas a WebAssembly y las ejecuta en la app que ya está abierta. Los controles de la pantalla siguen siendo nativos. `rnkit run` y `rnkit build` compilan todo a código máquina y no incluyen el código de recarga.

Por eso una sesión de desarrollo es más lenta que la app terminada. Mide la velocidad con `rnkit run ios --release`.

[Ejecutar y editar una app](run.md) da los detalles sobre dispositivos, registros y límites. El mismo intérprete también puede llevar [actualizaciones a una app publicada](../ota.md).
