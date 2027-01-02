<!-- english: d3473b6d72a6 -->
# APIs de plataforma

Coloca en una pantalla cualquier clase de vista de una plataforma, o toma prestado el objeto que hay detrás de un control del kit.

La [pantalla del interruptor](../../examples/counter/src/lib.rs) del ejemplo pone un interruptor de la propia plataforma junto a una etiqueta del kit: `NSSwitch`, `UISwitch`, `android.widget.Switch`, un `ToggleSwitch` de WinUI o un elemento `<input>`. [La parte de plataforma](../../examples/counter/src/platform.rs) tiene un módulo por cada una. Esta es la implementación de Android.

%%code 1%%

- `native(create)` coloca cualquier clase de vista de la plataforma como si fuera un control incluido. El tamaño lo decide la plataforma, y encima se aplican `min_width` y `min_height`. Está en `rust_native::macos`, `ios`, `web`, `android` y `windows`.
- `.with_native(|object: &T| ...)` presta el objeto que creó el kit para una vista, después de definir las propiedades declaradas y antes de que existan sus hijos. Si el objeto no es un `T`, el montaje provoca un panic.
- `.bind_native(value, apply)` vuelve a hacer lo mismo cada vez que cambia `value`. Así es como una vista de la plataforma sigue el estado.
- `updater()` devuelve el camino de vuelta para un cambio que no empezó en el kit, como el de un listener en una vista de la plataforma. `update.run(change)` ejecuta el cambio y lo muestra. Pertenece a la pantalla o el componente que lo pidió; cuando este desaparece, `run` devuelve `None` sin ejecutar nada.
- `macos::on_action` e `ios::on_event` conectan un closure de Rust al target y la acción de un control. `web::listen` hace lo mismo con un evento del DOM, y `windows::on_event`, con un evento de un objeto de WinUI. El closure pertenece al objeto de la plataforma. Usa el argumento del closure en lugar de capturar el objeto, o los dos se mantendrán vivos mutuamente.
- En Android, un giro reemplaza la Activity. `create` y `with_native` vuelven a ejecutarse para la vista nueva, y `bind_native` aplica una vez el valor actual.
- En Windows, una llamada a WinUI devuelve un `Result`, así que los closures de `native`, `with_native` y `bind_native` también devuelven uno. Un error termina `windows::open` con la respuesta de Windows.

El módulo de Windows de la misma pantalla, con el evento del interruptor indicado por su método:

%%code 2%%

Pon `#[cfg]` alrededor de las importaciones y llamadas de una sola plataforma. Los tipos vienen de `objc2-app-kit`, `objc2-ui-kit`, `web-sys`, `rnkit-android-sdk` y `rnkit-windows-sdk`. En el navegador, `rnkit-web-sdk`, que una app [toma de git](./web.md), tiene lo que le falta a `web-sys`: de ahí sale el `role` de la casilla del ejemplo. En macOS e iOS, `rust_native::macos::sdk` y `rust_native::ios::sdk` tienen lo que les falta a los crates de objc2. Nada de este ejemplo necesita `unsafe` ni un archivo en otro lenguaje. Para implementar un protocolo de delegado de Apple sigue haciendo falta la macro `define_class!` de objc2.


## Recarga en caliente de una vista de la plataforma

Las pantallas construidas con los controles del kit ya participan en la recarga en caliente. Usa una
fábrica cuando añadas un tipo nuevo de vista de la plataforma, como el mapa de un SDK nativo. Quien
escribe el componente declara la fábrica una vez, fuera de los módulos de cada plataforma, y aporta la
implementación para cada una. Después, cualquier pantalla puede usar el componente. Da a cada instancia
una clave estable.

El host conserva los objetos de la plataforma y sus callbacks. Un cambio de propiedad admitido actualiza
la vista existente; un cambio de estructura reemplaza la pantalla. En macOS, iOS y Android, el host puede
mover al árbol nuevo una vista nativa sin cambios, aunque al insertar un hermano cambie su posición.
Editar la propia implementación de la plataforma exige una compilación nativa.

%%code 3%%

- Pon las importaciones de la plataforma dentro de su módulo. Para las API del navegador, usa
  `#[cfg(all(target_arch = "wasm32", not(rnkit_vm_guest)))]`: tanto el host web como las pantallas del
  intérprete se compilan a WebAssembly.
- El primer argumento es un `NativeProp<T>`. La clave tiene que ser única para esta fábrica en la ventana
  y ocupar de 1 a 160 bytes. Para varios campos reactivos, usa un struct. El valor tiene que poder
  clonarse y admitir serde. Los demás argumentos se envían una sola vez, al crear el control. Si una
  pantalla de reemplazo contiene una clave duplicada, la actual sigue funcionando: corrige la clave y
  vuelve a guardar.
- Llama a `changed.send(value)` en el hilo de la interfaz. Devuelve false si la pantalla ya no existe. Una
  compilación nativa normal se actualiza de forma síncrona. Algunos interruptores también avisan a sus
  listeners cuando un vínculo define el valor. Los ejemplos de Android y Windows recuerdan el valor
  mostrado para que una actualización de estado no dispare un segundo evento.
- Usa `native`, `.with_native` y `.bind_native` dentro de la fábrica. Aplica la disposición, los gestos y
  los estilos al resultado, en la pantalla. Crea los objetos de la plataforma dentro del closure que pasas
  a `native`, porque el kit puede evaluar tu fábrica al validar una pantalla que nunca llega a aparecer.
- Actualizar un valor reconfigura el control existente. El interruptor de arriba recibe un `NativeEvent`,
  así que reemplazar esta pantalla crea un interruptor y un manejador nuevos. Cambiar la fábrica vuelve a
  compilar la app. Sube la versión cuando cambie el significado de las entradas. Una actualización OTA
  necesita que la app instalada tenga la fábrica correspondiente, aunque la pantalla se abra más tarde.
  Guarda el [registro de la compilación de tienda](/ota#check-a-store-build) para comprobar antes de
  firmar las versiones de las fábricas y las claves de implementación.

Un closure conectado directamente a un control cualquiera del kit no se puede enviar al intérprete. El
ejemplo aplica su marca opcional en la etiqueta de la plataforma solo en las compilaciones nativas.

## Cuándo puede seguir viva la misma vista

Por ejemplo, al añadir un botón de barra de herramientas encima de un mapa se pueden conservar el mapa
original y su cámara. El host compara la ventana, la fábrica con su versión, la clave, los argumentos
serializados, el valor actual de la propiedad y la disposición. Da a cada documento una clave distinta o
pasa su identificador como argumento: el host no puede detectar un cambio de documento escondido en una
variable global.

Los closures de creación y de configuración inicial siguen unidos a la vista reutilizada. Los nuevos
cambios de propiedades siguen llegando a sus vínculos. La vista puede salir un momento de su padre, así
que una superficie de la plataforma quizá tenga que atender un cambio de tamaño o un drawable nuevo.

El host crea una vista nueva si un callback como `NativeEvent` pertenece a la pantalla anterior, si la
pantalla añade directamente a la vista efectos como pintura o gestos, o si el renderer no puede moverla.
Una Activity nueva de Android siempre crea su propia vista. Usa `NativeProp::session` para el estado de
edición que deba sobrevivir también a un montaje nuevo.

## Conservar el estado de edición al reemplazar la pantalla

Clona el `NativeProp` antes de moverlo al closure `native` de la plataforma. Dentro de ese closure, llama a
`input.session(&document_id, || std::cell::Cell::new(1.0_f32))` para obtener un valor de zoom compartido.
Usa un ID de propietario que no esté vacío y que distinga cada documento o instancia de pantalla. Agrupa
en un solo struct los valores relacionados.

El host reutiliza un mismo `Rc<T>` cuando coinciden la ventana, la fábrica, la versión, la clave de la
instancia, el propietario y el tipo de Rust. Una pantalla rechazada no altera la sesión actual. Deja los
objetos de la plataforma y los manejadores de eventos fuera de la sesión, para que el control nuevo pueda
conectar los suyos. La sesión termina al quitar el control o reiniciar la app. Este mecanismo no conserva
datos tras un reinicio por OTA.

## Desconectar una superficie en macOS, iOS y Android

Usa `native_with_cleanup` de `macos`, `ios` o `android` cuando la vista sea dueña de una superficie de
dibujo o de una observación. Devuelve un par con la vista y un closure que libera la conexión. El renderer
lo llama una vez en el hilo de la interfaz, mientras todavía tiene la vista. Si solo se mueve la vista, la
conexión sigue viva. Cuando el host necesita una vista nueva, ejecuta la limpieza antes de montar la de
reemplazo, aunque el sistema mantenga vivo el objeto antiguo.

Por ejemplo, un editor puede ser dueño del documento, el zoom, el historial y el dispositivo de GPU. Cada
llamada a `attach` devuelve una superficie que pertenece a una sola vista.

%%code 4%%

Dibuja el documento actual en cuanto la superficie esté lista, y vuelve a dibujarlo cuando cambie el tamaño
del drawable. Detén los callbacks de fotograma en la limpieza. Deja fuera de la sesión la vista de la
plataforma, su superficie y sus callbacks.

En Android, el closure de creación recibe `env` y `context`. Una referencia local de JNI caduca cuando
termina esa llamada. Captura una referencia global en el closure de limpieza y usa `android::sdk::attach`
para acceder a ella. Una `TextureView` puede perder su superficie mientras la vista sigue montada. Libera la
superficie tanto en el callback de destrucción como en la limpieza, sacándola de un `Option` para que la
segunda llamada no haga nada. Desconecta los listeners antes de que desaparezca la Activity. Mira el
[ejemplo de Android](../../vm/fixtures/native/android.rs).

En el caso de un mapa, lee en la limpieza la cámara y las coordenadas de las anotaciones de la vista que
sale. Guarda esos valores en la sesión del documento y aplícalos al montar la siguiente. El
[ejemplo de MapKit](../../vm/fixtures/native/map.rs) usa un marco inicial fijo, para que la región tenga una
relación de aspecto conocida.

## Terminar un trazo antes de la recarga en caliente

En una vista registrada, llama a `input.hold_reload()` en el manejador nativo de inicio del contacto. Guarda
con ese contacto el `rust_native::ReloadGuard` que devuelve, y descártalo cuando termine, se cancele o se
desconecte. Cada contacto puede tener su propia guarda. Con un solo lápiz, el contacto puede ser dueño de sus
puntos y de la guarda.

%%code 5%%

El host nativo de desarrollo mantiene conectados la vista actual y su reconocedor de entrada hasta que
desaparecen todas las guardas de las vistas montadas en la ventana. `rnkit dev` reintenta con la pantalla
pendiente más reciente y toma la instantánea del estado cuando termina el gesto. Un guardado posterior
sustituye al cambio pendiente. Mantén la guarda solo mientras la entrada esté activa: una guarda olvidada
retrasa el reemplazo hasta que desaparece la vista. Los cambios de propiedades sin reinicio se pueden
aplicar igualmente. Esto cubre una vista previa nativa de la VM en marcha; quedan fuera las compilaciones
nativas, los reinicios de la app, las vistas previas en el navegador y los inicios por OTA.

En macOS e iOS, `watch_pointer(&view, true, receive)` envía al host lotes de muestras locales, incluidas las
posiciones agrupadas que aporta UIKit. `watch_size(&view, changed)` comunica los límites de la vista en
puntos y la escala de la pantalla. Las dos funciones están en `macos` y en `ios`. Guarda los dos valores de
retorno en el closure de limpieza y descártalos antes de desconectar la superficie. Ignora los límites nulos
durante la disposición. Cuando cambien el tamaño o la escala, actualiza la capa, configura el drawable en
píxeles y vuelve a pintar el documento actual. La
[prueba de integración de Metal](../../vm/fixtures/gpu/metal.rs) es un ejemplo completo, con un texel por
punto para que el recuento de píxeles sea reproducible.

En Android, `android::watch_pointer(view, true, receive)` entrega los eventos de movimiento de Android en
unidades independientes de la densidad, incluidas las posiciones históricas. Con `true` se pide al padre que
deje el gesto a esta vista. El vínculo ocupa los listeners de toque y de puntero. Consérvalo hasta la
limpieza y descártalo antes de liberar la superficie. Para los cambios de tamaño del drawable, usa los
callbacks de superficie de la plataforma.
