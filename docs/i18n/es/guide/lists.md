<!-- english: 8f861a645ebc -->
# Listas

Listas largas que conservan la posición de lectura mientras se añaden, se quitan y cambian de tamaño las filas.

[El ejemplo del historial](../../examples/counter/src/lib.rs) coloca una lista de 100 000 mensajes junto a un campo de texto vinculado. La lista es dueña de los registros y de un índice de claves `u64` únicas. Cada plataforma pide las filas a medida que las necesita. Devuelve un String o un slice de texto estático para escribir directamente en una etiqueta nativa reciclada, o una View para un árbol de controles interactivos. El renderer puede ejecutarse más de una vez y no debe cambiar los datos de la lista mientras construye.

%%code 1%%

Usa `.follow_end(Follow::WhenAtEnd)` para los mensajes entrantes. Cuando el usuario envíe un borrador, llama a `handle.append_with_follow([message], Follow::Always)?` para mostrarlo aunque esté en mitad de la conversación. El adaptador nativo recibe una sola inserción con su posición de destino. El siguiente `append` normal vuelve a seguir la política original de la lista. `Follow::Never` mantiene la posición actual y es el valor predeterminado.

El área visible mide 300 × 192 unidades lógicas por defecto. Define sus dimensiones iniciales con `.min_width()` y `.min_height()`. Las filas empiezan con 48. Pon `.row_height(76)` entre `.key(...)` y `.render(...)` para cambiar la altura inicial de los registros existentes y los insertados. `set_height(key, height)` aplica una medida que llega tarde. El handle guarda una referencia débil. Usa `try_render` para tratar las claves iniciales duplicadas como errores.

| Tarea | Handle de la lista |
| --- | --- |
| Cargar páginas | `prepend(items)`, `append(items)` |
| Mostrar un envío local en una sola actualización | `append_with_follow(items, Follow::Always)` |
| Insertar junto a una clave | `insert_before(key, items)`, `insert_after(key, items)` |
| Editar un registro existente | `replace(key, item)` con la misma clave |
| Reordenar una fila con su altura medida | `move_before(key, target)`, `move_after(key, target)` |
| Quitar un registro o vaciar la lista | `remove(key)` devuelve el elemento, `clear()` los descarta todos |
| Navegar | `scroll_to_start()`, `scroll_to_key(key)`, `scroll_to_end()` |

## Deslizar para actualizar

`.refresh(refreshing, load)` permite tirar de la lista hacia abajo, igual que en una [vista de desplazamiento](scrolling.md#pull-to-load-again). Entonces se ejecuta `load`, y la plataforma muestra su propio indicador de actividad mientras `refreshing` sea true.

%%code 2%%

iOS y Android tienen este gesto. En escritorio y en el navegador no existe, y nunca se llama a `load`.

## Secciones

Una lista acepta filas de varios tipos, cada uno con su altura. Pon los encabezados de las secciones en los mismos datos que las filas y renderiza cada tipo a su manera.

%%code 3%%

Las claves son únicas en toda la lista, encabezados incluidos. `.into_node()` da un mismo tipo a las dos clases de filas. El encabezado se desplaza con sus filas: no se queda fijo arriba.

Para quienes escriben adaptadores de listas: `Change::Append.follow` lleva ahora un `Follow`. Trata
`Never`, `WhenAtEnd` y `Always` en la misma actualización que aplica las filas. En el caso de
`WhenAtEnd`, usa la posición del área visible antes de la inserción.

Las inserciones mantienen el orden del iterador. Si falta la clave de referencia o llega una clave duplicada, falla toda la operación. Mover un registro al lugar donde ya está no envía ninguna actualización nativa. Insertar en cualquiera de los extremos usa la operación de página correspondiente.

Por defecto, el primer registro visible y la posición dentro de él siguen a la vista. Si mueves ese registro, la vista lo sigue. Si lo quitas, aparece arriba el siguiente, dentro de los límites de la lista. Define `.preserve_scroll_position(false)` si prefieres mantener una posición de desplazamiento fija. Añadir al final solo sigue el final si se activó de forma explícita y el área visible ya estaba ahí. Guarda en el modelo los cambios que deban durar, porque el reciclaje nativo puede descartar el estado local de una celda. Consulta los [casos de edición](../../scripts/layout/README.md#edit-rows-in-place).

| Plataforma | Adaptador | Ejecutar el ejemplo o la comprobación |
| --- | --- | --- |
| macOS | NSCollectionView dentro de NSScrollView | `cargo run --locked -p counter-native --example appkit_history` |
| iOS y iPadOS | UICollectionView | Inicia la app de Xcode incluida con `-history`. La sonda de simulador `uikit_input` también prueba el historial. |
| Android | RecyclerView de AndroidX con LinearLayoutManager | Inicia CounterActivity con `--es screen history`, o ejecuta `python3 examples/counter/hosts/android/check.py emulator-5554 --history` con un APK de depuración. |
| Windows | ItemsRepeater de WinUI en un ScrollViewer | Ejecuta el ejemplo de WinUI con `--history --check` en un escritorio interactivo. |
| Web | Contenedor de desplazamiento del navegador con una ventana de DOM reciclada | Abre [la pantalla del historial](http://127.0.0.1:4173/#history). Las pruebas de navegador cubren la composición y la eliminación repetida. |

Las compilaciones de Apple compilan el adaptador de colecciones en Swift mediante Cargo. El ejemplo de Android incluye el adaptador de Kotlin del kit y RecyclerView en las dos variantes. Windows instala en el dispatcher la fábrica de repeaters en C# antes de montar la pantalla creada en Rust. Estas listas usan la vía de vistas nativas. Los hosts alternativos de comandos empaquetados no transportan los closures de fila de Rust.

Ejecuta `cargo test --locked -p rnkit-list` para los contratos comunes y `cargo run --locked --release -p rnkit-list --example measure` para las operaciones de datos en Rust. En macOS, `RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` compara las escrituras síncronas de etiquetas mediante el handle con llamadas directas a AppKit. Ninguna de las dos mediciones incluye el dibujo aplazado. La acción Grow simula un cambio de altura que llega tarde. En [Imágenes de la red](images.md#network-images) están las comprobaciones de descarga y decodificación. Medir los tiempos de fotograma en un dispositivo es un trabajo aparte.

## Filas interactivas

El [ejemplo de las tarjetas](../../examples/counter/src/lib.rs) construye un componente reutilizable con dos etiquetas y un botón. Una fila también puede devolver directamente una pila.

%%code 4%%

- La plataforma controla la colocación, el desplazamiento y el reciclaje. El host monta un árbol de componentes independiente por cada celda pedida. Una plataforma puede guardar en su caché celdas que están fuera del área visible.
- El `state` y el `updater()` locales caducan cuando la fila se desvincula. Guarda en la pantalla la selección que deba durar, con la clave estable del elemento. Una entrada de `model_by` se queda en la raíz mientras esta viva, así que piénsalo bien en listas grandes. Usa `scoped_model_by` para valores compartidos que puedan desaparecer con su último consumidor.
- Para los campos que cambian a menudo, usa propiedades reactivas: actualizan los controles existentes. `handle.replace(key, value)` reconstruye el contenido de ese elemento si ya se había creado. Insertar registros también puede hacer que el sistema vuelva a pedir las filas visibles. La altura de la fila es explícita: llama a `set_height` cuando cambie el tamaño medido del contenido.
- Para abrir el ejemplo, usa `RNKIT_CARDS=1 cargo run --locked -p counter-native --example appkit_history`, el argumento de inicio `-cards` en iOS, `--es screen cards` en Android, `--cards --check` en WinUI o [el ejemplo web](http://127.0.0.1:4173/#cards). La sonda de depuración de Android acepta `--cards`.
- Ejecuta `cargo test --locked -p rust-native-kit --test rows` para comprobar la vida útil, el estado y la eliminación. En macOS, `RNKIT_CARDS=1 RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` mide una escritura directa de etiqueta, una actualización de estado y el reemplazo de una fila entera. Son tiempos síncronos en el hilo de la interfaz; la disposición y el dibujo se hacen entre un lote y otro.

## Una conversación con imágenes, paginación y navegación

[Inbox](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs) usa una sola pantalla de Rust para la conversación principal, una pestaña de archivo y los detalles de mensaje con tipo. Empieza con 100 000 filas y un borrador. Una petición con retardo añade 100 mensajes al principio y cambia el origen de la primera miniatura. El editor debe conservar su objeto nativo, el cursor y el texto en composición. Al volver de los detalles o cambiar de pestaña deben mantenerse el mismo borrador y la misma posición visible. Al publicar se añade un mensaje y la vista sigue el final.

Ejecuta `python3 examples/counter/photos.py` en el equipo que aloja la app para tener las imágenes de prueba locales. El ejemplo guarda los mensajes en memoria; no usa ningún servicio de chat externo.

| Plataforma | Cómo ejecutar el ejemplo o su comprobación |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_inbox` o `sh examples/counter/hosts/macos/bundle.sh run --inbox` |
| iOS y iPadOS | Usa el argumento de inicio `-inbox`. Ejecuta `testInbox` para acciones reales de interfaz. La sonda de simulador `uikit_input`, aparte, prueba directamente el rango en composición. |
| Android | Usa el APK de depuración, `adb -s emulator-5554 reverse tcp:18637 tcp:18637` y después `python3 examples/counter/hosts/android/check.py emulator-5554 --inbox`. |
| Windows | Ejecuta `Counter.exe --inbox --rust --check` en una sesión de escritorio iniciada. |
| Web | Abre `/#inbox` en el servidor de ejemplo. La prueba de Chromium usa sus propias respuestas de imagen y libera la foto antigua cuando ya ha aparecido la nueva. |

El [proyecto de conversación independiente](../../scripts/inbox/README.md) sirve para probar un host generado, el escenario multiplataforma y el APK de Android optimizado.

La comprobación de Android ejecuta dos actividades. La normal acepta la entrada del sistema. La sonda de depuración maneja una conexión real con el editor desde una única fuente de entrada de prueba, para que el teclado del sistema no confirme a la vez el mismo rango. La comprobación de Windows cubre el foco y la selección, pero no simula un IME de Windows.
