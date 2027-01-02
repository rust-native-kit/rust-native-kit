<!-- english: af0999648eee -->
# Estado

Estado, memos, efectos y modelos compartidos. Un cambio actualiza solo las propiedades que lo leen.

## Elegir el estado y el trabajo

`state(|| initial)` pertenece a la pantalla o el componente actual. Su handle se puede copiar, es
local al hilo y no es propietario. `.get()` clona el valor. Usa `.with(|v| ...)` para un préstamo
corto, `.set(v)` para reemplazar el valor, `.set_if_changed(v)` para evitar escrituras iguales y
`.update(|v| ...)` para modificarlo directamente. Termina todos los préstamos antes de escribir. Una
respuesta tardía puede usar `.try_set(v)`.

Pasa directamente un handle de estado o de memo cuando ya contenga el valor que necesita la propiedad.
Por ejemplo: `text(title)`, `.enabled(can_save)`, `.gap(spacing)`, `.foreground(accent)`,
`.gradient(fill)`, `.text_style(font)`, `.opacity(alpha)` y `progress("Pages").value(count)`. El
renderer registra las mismas lecturas que con un closure. Deja los closures para dar formato o tomar
decisiones locales. Una entrada bidireccional como `text_field().value(draft)` necesita un estado en
el que se pueda escribir.

Usa un modelo para compartir datos entre pantallas de una misma ventana. `#[model]` convierte los
campos en handles de estado. `model::<T>()` comparte una instancia predeterminada, y
`model_by::<T>(key)` mantiene una por clave hasta que se reemplaza la raíz. Un
`scoped_model_by::<T>(key)` temporal se libera con su último consumidor, salvo que lo retenga
`model_by`. Cada consumidor tiene que pedir su propia reserva. Otra ventana tiene su propio almacén.

%%code 1%%

## Métodos del modelo y guardado en orden

Usa un modelo por cada parte independiente del estado. Léelo en un builder, en el manejador de un
botón, en el vínculo de una propiedad o en una tarea de la interfaz. RNKit busca el modelo en la
ventana que creó el callback. Un worker o un servicio nativo reciben datos propios. Deja
`scoped_model_by` en el builder, para que RNKit sepa cuándo desaparece su último consumidor.

%%code 2%%

Un campo normal se convierte en un `State<T>`. Usa `#[model(transient)]` para dejar un campo fuera de
las instantáneas de la recarga en caliente. Para un valor local, el equivalente es
`transient_state(String::new)`. Los dos conservan su valor mientras su propietario esté montado, y
vuelven a usar el inicializador cuando se reemplaza la VM.

El atributo opcional `#[model(handle)]` guarda un handle copiable con su propio estado, inicializado
con `Default`. Una cola en un modelo compartido puede terminar de guardar después de que se cierre una
hoja hija. Si cerrar la hoja debe cancelar el trabajo, usa `task_queue()` en la propia hoja.

`push` ejecuta los futures en el orden en que se envían. `is_pending` sigue todo el trabajo pendiente.
`clear` descarta solo los trabajos en cola. Un trabajo que falla registra un error y el siguiente puede
ejecutarse. Si una escritura posterior puede dejar caducado el resultado de una lectura, compara
`revision()` antes y después. Al reemplazar la raíz se descarta la cola, aunque una escritura externa
ya confirmada puede surtir efecto igualmente.

## Valores calculados

Una expresión suelta y barata puede ir en el closure de la propiedad. Para guardar en caché un cálculo
de solo lectura, usa `state.map(|value| ...)` con una entrada y `memo(move || ...)` para combinar
varias. Los dos devuelven un `Memo<T>` y registran los valores que se leen en cada cálculo. Puedes
encadenar `.map()` sobre un memo. El closure recibe una referencia, así que ni siquiera las entradas
grandes necesitan clonarse. El resultado tiene que ser un valor propio e implementar `PartialEq`.

Crea cada memo una sola vez en el builder de una pantalla, un componente o un modelo. Se ejecuta la
primera vez que se usa y comparte el resultado hasta que cambia una entrada. Una lectura antes de que
termine un manejador de entrada ya ve los valores más recientes. Un resultado igual puede cambiar sus
propias suscripciones sin despertar a quienes lo leen.

Declara `effect` una sola vez en un builder cuando un cambio tenga que llegar a otro sistema. Se
ejecuta después del montaje y después de entregar al renderer las propiedades y los comandos del lote.
Si devuelve un closure, este se ejecuta una vez antes de repetirse o al quitarlo. Una pestaña oculta
puede seguir montada. Un efecto registra solo las lecturas síncronas de su cuerpo. `untracked` lee una
instantánea, pero no permite escribir desde el cálculo de una propiedad.

%%code 3%%

Si un ciclo ejecuta un efecto más de 64 veces en una actualización, falla e indica dónde se declaró.
Evita escribir en una dependencia desde un efecto; para valores calculados, usa `memo`. Cada frontera
asíncrona empieza otra actualización.

### Lecturas con clave y acciones explícitas

%%code 4%%

- `resource(key, load)` pide los datos al montarse y cuando cambia la clave. Las claves implementan
  `PartialEq + Clone`. Una petición nueva sustituye a la anterior. `.reload()` vuelve a pedir la misma
  clave, una vez por lote.
- `async_action(load)` empieza inactiva. `.run(input)` devuelve false si hay una petición pendiente o
  el propietario ya no existe. `.restart(input)` la reemplaza. Para peticiones independientes, usa
  `task` y el orden que necesite tu aplicación.
- Las dos aceptan futures que devuelven `Result<T, E>`. `.with(...)` funciona sin clonar ninguno de los
  dos tipos. Un fallo del cargador conserva `E`. Los fallos de la infraestructura de tareas usan
  `Interrupted`. Una petición en curso no tiene valor anterior.
- `.cancel()` devuelve una operación pendiente al estado inactivo. Al quitarla se descarta el trabajo
  pendiente. Cancelar puede descartar una respuesta caducada aunque su aviso ya estuviera en cola. Un
  servidor remoto puede haber procesado ya la petición: protege las escrituras visibles desde fuera con
  la deduplicación o las transacciones del propio servicio.
- El ejecutor de la interfaz construye el cargador y le hace poll. Mantén corto el trabajo síncrono y
  lleva los cálculos pesados a `compute`.

Un handle de memo, igual que uno de estado, se queda en su hilo de interfaz.

%%code 5%%

## Ejemplos

Si el valor que necesita una propiedad ya está en un estado o un memo, vincúlalo con `text(title)` o
`button("Save").enabled(can_save)`. El [ejemplo de la nota](../../scripts/fields/README.md) prueba
además la edición de texto nativa con una prueba de Rust compartida.

La [guía de estado y asincronía](../../crates/rust-native-kit/src/state.md) trata el estado de los
componentes, los modelos limitados a una sala, los selectores en caché y la limpieza. La
[estantería de temporada](../../examples/counter/src/lookup.rs) usa `resource(key, load)` para quedarse
solo con el último resultado de búsqueda y `async_action(save)` para ignorar un segundo guardado
mientras el primero sigue pendiente. Abre `#lookup` en la web o usa `--lookup` en el ejemplo de macOS.
El catálogo y sus retardos deliberados se ejecutan en local.

Usa `cargo run --release -p rust-native-kit --example memo_cost` para comparar suscripciones y cambios
sin relación con 1, 256 y 4096 elementos. Mide Rust con un renderer de prueba; el tiempo no incluye la
disposición ni el dibujo del sistema.

## Reglas del runtime

- Cada `Runtime` es dueño de una ventana. `mount` reemplaza la raíz. Los builders se ejecutan cuando se conecta su instancia. Las funciones auxiliares normales comparten la vida de quien las llama.
- `state` pertenece a la pantalla o el componente que se está construyendo. `State<T>` es un handle copiable y exclusivo del hilo de la interfaz. Usa `get` para clonar, `with` para leer por referencia, `set` para reemplazar y `update` para modificarlo directamente. Termina los préstamos antes de escribir. Una vez eliminado, `try_with` devuelve `None` y `try_set` devuelve el valor sin usar.
- El closure de una propiedad se suscribe a los estados que lee. Las escrituras programan las propiedades afectadas una vez por lote. Al recalcular, primero se ajustan las dependencias y después se compara el resultado con el último valor del host. Si no cambió, no se escribe en el host.
- `press` hace flush automáticamente. Usa `batch` para varias entradas y `flush` después de escrituras o peticiones hechas fuera de un evento. Un lote aplaza el renderizado, pero no revierte los cambios de estado. El código de la app que está fuera de un evento usa `updater()`.
- El [ejemplo de modelo compartido](../../crates/rust-native-kit/tests/models.rs) usa `#[model]` en un struct con campos con nombre. Cada campo normal se convierte en un `State` independiente, inicializado desde `Default`. Usa `#[model(transient)]` en un campo para que empiece de cero cada vez que se reemplaza la VM de las pantallas. Usa `#[model(handle)]` para un handle compuesto copiable, como `TaskQueue`. `model::<T>()` comparte una instancia dentro de la raíz montada. `model_by::<T>(key)` distingue las claves por tipo y valor. Al reemplazar la raíz se descartan sus modelos. Para salas que deban caducar antes, cada consumidor llama a `scoped_model_by::<T>(key)` en su builder; al cerrarse el último, se libera el modelo. Una llamada a `model_by` retiene esa clave hasta que se reemplaza la raíz. Copiar un handle de estado no alarga su vida. El ejemplo usa handles individuales para los mensajes existentes. El [handle de la lista](lists.md) puede insertar, quitar y reordenar registros por clave.
- Una [pantalla con resultado](../../crates/rust-native-kit/tests/screen.rs) usa `#[screen(result = T)]` y un handle local `navigation()`. Devuelve `nav.finish(value)` desde un botón o llama a `.send()`. La primera petición aceptada completa la pantalla al final del lote. `.on_result(...)` recibe `Some(value)` al completarse o `None` al cancelarse. En [navegación](navigation.md) se explican las pilas y las presentaciones nativas.
