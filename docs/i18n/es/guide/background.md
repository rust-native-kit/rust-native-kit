<!-- english: 4dd2d2ebbcfc -->
# Trabajo en segundo plano

Tareas asíncronas que pertenecen a una pantalla y cálculos fuera del hilo de la interfaz.

La [vista previa de paletas](../../examples/counter/src/work.rs) usa una sola declaración para los cinco hosts. Prueba `--work` en macOS, `--rust --work` en Windows o `/#work` en la web. Elige varias vistas previas muy seguidas: gana la última selección.

%%code 1%%

- Llama a `task(async move { ... })` dentro de un builder, un hook de aparición, un evento o un actualizador. El primer poll llega después del evento actual. El future se reanuda en su hilo de interfaz original y puede retener estado de la interfaz. Cada tramo síncrono tiene que ser corto. Devuelve `()` o `Result<(), E>` con un error que se pueda mostrar. Una tarea lanzada por otra hereda el mismo ámbito.
- Descartar un handle deja que la operación continúe. Usa `cancel()`, `status()`, `is_finished()` y `error()` para gestionar una operación. `latest()` reemplaza la petición anterior de ese grupo. Al quitar un componente se cancelan sus futures pendientes antes de los hooks de eliminación. Una pestaña oculta que sigue montada conserva su propietario. Cancelar no deshace lo que ya se escribió en otro servicio.
- Las compilaciones nativas comparten un runtime multihilo de Tokio que se crea cuando hace falta. Un host puede llamar a `rust_native::install_runtime(handle)` antes de la primera tarea para aportar un runtime multihilo en marcha, con tiempo y E/S activados. El trabajo de CPU independiente pasa por `spawn_blocking`. Un límite para todo el proceso, de uno a cuatro trabajos y 64 peticiones en cola, evita que estorbe a las operaciones asíncronas normales con archivos. Un trabajo en marcha conserva su permiso hasta que termina. Los bucles largos pueden consultar `worker_cancelled()`. Estos límites son provisionales.
- Para trabajo portable, usa `#[worker]` en una función segura y síncrona, con un solo argumento de valores propios. Usa una tupla o un struct si tienes varias entradas. Las entradas y salidas tienen que ser `Send` en los hosts nativos y admitir Serde en la web. La constante generada también ofrece `.call(input)` para pruebas unitarias. El código solo nativo puede pasar a `compute` una función normal o un closure `Send`.
- La compilación web produce `rnkit-worker.js`. Sírvelo junto al HTML generado y al directorio `pkg/`. Un worker recibe un módulo Wasm compilado, el nombre de una exportación y un búfer transferible. Los vectores de bytes se envían sin serializar; los demás tipos usan Postcard. Cada página tiene hasta dos workers. Cancelar un trabajo en marcha termina su worker. Un worker bloqueado o una cola llena producen un error. El hilo de la interfaz nunca asume el cálculo de un worker.
- Los despachadores de cada plataforma agrupan los avisos, hacen como máximo 32 polls de señales listas al inicio de cada turno, comprueban entre polls un presupuesto de 2 ms y agrupan los renderizados por ventana. El presupuesto no puede interrumpir un único poll lento. Los renderers de prueba personalizados pueden avanzar un turno con `rust_native::dispatch::drain()` y llamar después a `Runtime::flush()`. Un bucle de eventos personalizado instala con `dispatch::install` una notificación segura entre hilos que pone en cola `drain` en el hilo de interfaz original.

## Hijos en el borde

Un radio redondea la caja, no lo que hay dentro. Añade `.clip()` para recortar a los hijos en el borde redondeado.

%%code 2%%

Las plataformas de Apple también recortan la sombra de la misma caja. Pon `.elevation(...)` en una caja que la rodee.
