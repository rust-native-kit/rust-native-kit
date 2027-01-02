<!-- english: 241de859a852 -->
# Actualizar a 0.4

Rust Native Kit 0.4 mantiene al día los proyectos nativos de una app y fija qué partes de
la API [siguen siendo compatibles](./stability). La versión 0.3 añadió los
[clientes de red y las consultas](../guide/networking) opcionales y el protocolo de
inspección 3. La app, la CLI, DevTools y los crates de interfaz compartidos tienen que
usar la misma línea de versiones. Un proyecto en 0.3 puede seguir con sus herramientas
fijadas hasta que quieras recompilarlo. El formato de pantalla sigue siendo el 7.

## Actualizar una app de crates.io

Guarda el manifiesto y el lockfile actuales en el control de versiones. Detén cualquier
sesión de `rnkit dev` de esta app antes de cambiar la CLI. Ejecuta estos comandos en la
carpeta que contiene el manifiesto del workspace de la app.

%%code 1%%

`rnkit upgrade` actualiza la app y también los crates del mismo repositorio Git que usa
por ruta, junto con el workspace al que pertenecen. Un requisito como `"0.3"` pasa a ser
`"0.4"`; un rango como `">=0.3, <0.5"` se queda igual. `rnkit upgrade --check` enumera
los archivos sin escribir nada.

El comando sigue la versión más reciente. Para reproducir exactamente la 0.4.0, instala
su CLI con `cargo install rnkit --version '=0.4.0' --locked`. En la tabla
`[workspace.dependencies]` que ya tienes, cambia la versión de cada uno de los siguientes
paquetes que use tu app. Conserva las features, como `canvas`.

%%code 2%%

Después de editar a mano, ejecuta `cargo update --workspace` y revisa los cambios en los
dos archivos de Cargo. Un [paquete de interfaz](../guide/parts) compartido que pida
`"0.2"` o `"0.3"` también necesita una versión compatible con 0.4. Ejecuta `cargo tree -d`
para detectar si hay dos versiones de un mismo tipo de interfaz de Rust. Comprueba que
`lock.status` valga `matching` en `rnkit context --json` y compila todas las plataformas
que publicas. Después inicia una sesión nueva de `rnkit dev`.

Una CLI compilada con `scripts/install.sh` también actualiza una app así. Si la CLI es
más antigua que la versión publicada, se reemplaza por la de crates.io.

## Proyectos nativos

Los archivos de `hosts` pertenecen a tu app. `rnkit upgrade` fusiona lo que el kit ha
cambiado en ellos desde que se crearon y conserva lo que cambiaste tú. Revisa el resultado
como cualquier otra fusión antes de hacer commit. Si las mismas líneas
tienen cambios tuyos y del kit, el archivo se queda como está y el comando muestra lo que todavía le falta. Un
comentario tuyo junto al mismo código se conserva y no cuenta como conflicto.

`rnkit upgrade --check` y `rnkit doctor` enumeran los archivos atrasados sin escribir
nada. Si actualizas a 0.4 desde una CLI anterior, el proceso termina antes de este paso,
así que ejecuta `rnkit upgrade` una vez más.

## Apps con rutas locales

Las apps que usan rutas locales siguen a la copia del código. Actualiza esas rutas o la
copia, y vuelve a compilar su CLI. Si actualizas una app generada antes de la 0.1.7,
revisa los [cambios en los hosts nativos](../guide/layout#window-and-page-bounds) para la
rotación y el contenido de borde a borde.

## Migrar desde 0.3

| Mensaje del compilador | Qué cambiar |
| --- | --- |
| `non-exhaustive patterns: _ not covered` | Añade un brazo `_`, pensado para los valores de una versión posterior. Puede ocurrir con `Permission`, `PermissionStatus`, `Connection`, `Haptic`, `Curve`, `ImageFit`, `SheetHeight`, `DrawerMode`, `SocketState`, `ListError`, `NavigationError`, `ComputeError`, `PointerKind`, `GestureSignal` y `VisitKind`. |
| `cannot create non-exhaustive struct` | Compara los campos que necesites en lugar de un `GestureEvent`, `ScrollMetrics`, `CrashReport`, `TransferProgress`, `ImageCacheStats`, `NetworkEvent` o `NetworkPage` completo. |
| `match` o un literal de struct de `FieldCommand`, `Edit`, `SheetOptions` o `Font` en un host personalizado | Añade `FieldCommand::Tell` y `Select`, `Edit::Selected`, `SheetOptions::max_width`, y `Font::underline` y `strikethrough`. |
| `expected Kind::SecretField` en un renderer personalizado | Dibújalo como `Kind::TextField` y oculta las letras. Su opcode de creación es 37. `Command::Around` es 38. |

Compila y distribuye el host nativo junto con las pantallas. Un host 0.3 no puede leer los
comandos nuevos.

## Migrar desde 0.2

La red es opcional. Elige las features de Cargo que necesites y deja los clientes nativos
en `src/api.rs`. Pasa las cachés de datos compartidas a `#[model]`. Las apps existentes
pueden mantener su propio transporte. Recompila el host nativo para registrar las
funciones de API nuevas, actualiza la guía local del asistente con `rnkit ai` y reinicia
`rnkit dev`. Las herramientas que hablan directamente el protocolo del inspector deben
manejar `network.since` y la nueva respuesta `network`.

Una app generada antes de la 0.3 puede necesitar el siguiente ajuste de lint si menciona
`rnkit_vm_guest` en el código Rust. Fusiónalo con la tabla `[lints.rust]` si ya la tienes.

%%code 3%%

## Código de las pantallas

Si vienes de la 0.1, revisa también estos cambios introducidos en la 0.2.

| Código o síntoma | Qué cambiar |
| --- | --- |
| `keyed(key, build)` | Usa [`switch_view(key, build)`](../guide/layout#conditional-content). El nombre antiguo todavía funciona, con un aviso de obsolescencia. Añade [`.transition(...)`](../guide/animation#timing-and-view-replacement) para animar los reemplazos. |
| El contenido se corta por los lados durante un deslizamiento | Da a la transición la página completa. Aplica el relleno al contenido de dentro de cada página. |
| Hay un manejador de toques en el fondo solo para quitar el foco de un campo | Elimínalo en las superficies estándar de RNKit. Revisa la [transferencia del foco y la disposición con teclado](../guide/text-input#the-keyboard-on-a-phone) en la página y en las hojas. |
| Un pie debe quedar detrás del teclado | Define `.keyboard_overlay(|| true)` en la pila más externa. No lo definas en una raíz que se redimensiona por encima del teclado en los hosts móviles compatibles. |
| Una hoja con desplazamiento necesita un tirador encima de la lista | Elige una [hoja con tamaño](../guide/dialogs#choose-the-mobile-sheet-size-and-surface) y llama a `.floating_grabber(tint)`. El builder `.grabber(bool)` sigue funcionando. |

En un renderer personalizado, cambia `SheetOptions::grabber` a `Option<SheetGrabber>`. Usa
`Hidden`, `System` o `Floating { tint }`. Contempla `Curve::Bezier` al hacer match sobre
las curvas. Rellena los campos nuevos de disposición y decoración con
`..Default::default()` cuando corresponda. Aplaza a `Renderer::finish_updates` el trabajo
que necesita a todos los hermanos. Ejecuta las
[comprobaciones de interrupción](../transition-testing) en una pantalla compilada y en una
recargada.

## Compilaciones de tienda y OTA

Conserva la revisión del código, la CLI, el lockfile y el registro de la compilación de
tienda de cada app que siga en distribución. Una compilación de tienda con formato 6 no
puede aplicar una actualización de formato 7. Para corregirla, empaqueta la corrección con
sus herramientas originales y compruébala con el registro original.

Para la 0.3.0, recompila la app nativa, registra la nueva compilación de tienda y
publícala. Comprueba el
[paquete OTA con ese registro](../ota#check-a-store-build) antes de distribuirlo a las
instalaciones correspondientes.
