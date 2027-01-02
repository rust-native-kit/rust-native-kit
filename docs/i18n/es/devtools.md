<!-- english: 854105088990 -->
# DevTools

Mira la app en marcha, encuentra el código de cada vista y pasa los cambios a un asistente de IA.

Pulsa `d` en la terminal de `rnkit dev`. Desde otra terminal, ejecuta `rnkit devtools` en la misma app. DevTools se abre en un navegador y sigue a la app en todas las plataformas, también en un teléfono real.

## Elegir una vista

Mueve el puntero sobre la imagen de la app y haz clic. Un marco muestra el tamaño de la vista y la distancia a lo que la rodea. El relleno aparece en verde y las separaciones, en morado. Haz doble clic para acercar y pulsa `0` para volver a ver la pantalla completa.

El lado derecho muestra:

- **Size and padding**: el tamaño y el relleno, en forma de caja.
- **Look**: colores, esquinas, borde y fuente. Haz clic en un color para copiarlo como código Rust.
- **State it follows**: el estado que sigue la vista. Apunta a un nombre para ver todas las vistas que siguen el mismo estado.
- **Code**: la línea que creó la vista.
- **Press**: ejecuta en la app la acción de un botón.

El lado izquierdo enumera lo que hay en la pantalla. Las filas y columnas que solo contienen una vista quedan ocultas hasta que activas **Show layout wrappers**.

## Red

Abre **Network** para seguir a los [clientes de RNKit](./guide/networking.md). Cada fila representa un
intento HTTP terminado, un evento de socket, un mensaje de gRPC o una llamada completada. Las filas de
un mismo stream comparten el ID de llamada. Elige un protocolo, muestra solo los problemas o pausa la
vista mientras comparas peticiones. Al reanudar, se pone al día con el búfer del proceso. **Clear view**
borra las filas de este panel, sin afectar a la aplicación ni a otros inspectores.

El host registra como máximo 256 eventos. Los recuentos de bytes corresponden al contenido que observó el
cliente. Un tiempo agotado, una cancelación o un estado fallido pueden tener cero bytes. Fíjate en los
intentos individuales para diagnosticar lecturas repetidas después de navegar. La etiqueta es un nombre de
operación constante: no pongas en ella datos personales. El registro excluye las URL, las cabeceras, las
credenciales, los cuerpos y los detalles de error de texto libre, y no tiene acceso a las llamadas hechas
fuera de estos clientes. Las compilaciones sin aserciones de depuración desactivan el registro.

Los mismos eventos están disponibles con `rnkit inspect --target web network
--json` o con la herramienta MCP `rnkit_network`, que devuelve como máximo los últimos 32.

## Repasar una pulsación

Pulsa algo en la app. Aparece en **Recent presses**. Haz clic ahí para ver la pantalla antes y después, con un destello en cada vista que cambió, y para saber cuántas propiedades se actualizaron y cuántas vistas se volvieron a crear.

## Ver las capas

Pulsa `L` para separar la pantalla en capas y arrastra para girarla. Así ves qué está encima de qué.

## Pasárselo a una IA

Elige una vista, escribe qué debe cambiar y pulsa Intro. Un número marca el lugar. Añade todas las notas que quieras. **Copy for AI** las copia con el lugar en el código, los valores actuales y el estado de cada vista.

Un asistente [conectado a la app](start/ai.md) lee las notas por sí mismo. Dile «mira mis notas».

## Teclas

| Tecla | Qué hace |
| --- | --- |
| Flechas | Recorrer la lista |
| `Esc` | Seleccionar lo que rodea a la vista |
| `F` | Acercar a la vista |
| `0` | Mostrar la pantalla completa |
| `L`, `V` | Ver las capas y volver a la pantalla |
| `N` | Escribir una nota |
| `/` | Buscar una vista |

## Leer los datos sin procesar

%%code 1%%

Para una instancia concreta, usa los ID de ejecución, ventana y vista de la sesión actual.

%%code 2%%

Solo puede haber una grabación activa por runtime. Los límites normales son 2048 eventos y 15 segundos; los máximos, 8192 eventos y 60 segundos. Primero se descartan los eventos más antiguos. `dropped` cuenta todos los que se descartaron de la grabación. Un `gap` que no esté vacío cuenta los que se perdieron desde el cursor pedido. Una grabación nueva borra la anterior.

### Seguir una pantalla durante una reconexión

Anota con `rnkit look` el contenedor de desplazamiento, el campo con foco y un botón cercano. Interrumpe
el servidor de prueba sin cerrar esta pantalla y sigue los intentos de conexión en Network. Restablece el
servidor y compara los mismos controles en la misma ejecución. Un ID de contenedor nuevo puede explicar
que se perdiera la posición de desplazamiento. Antes de reemplazar una página entera por un cambio de
estado, comprueba qué entrada de `switch_view` cambió.

En la VM de recarga en caliente, el reloj de la traza de pantalla marca cero por ahora. Usa los números de
secuencia y los recuentos de eventos para comprobar qué se crea y qué se quita. Detén de forma explícita
un perfil en marcha con `rnkit inspect stop`. Mide la latencia de la pantalla en una compilación nativa.
Las duraciones de red usan el reloj del host del cliente y son independientes de esta traza.

## Integración con editores

Inicia `rnkit inspect rpc --target web` desde el proyecto e intercambia peticiones [JSON-RPC 2.0](https://www.jsonrpc.org/specification) en UTF-8 por la E/S estándar. Usa un objeto por línea, con un ID de texto o entero sin signo y parámetros con nombre. El puente atiende las peticiones de una en una y en orden. Ignora las notificaciones y no admite lotes. Limita cada petición de diagnóstico a 8 KiB y su respuesta a 512 KiB.

%%code 3%%

Usa el `result.run` que recibes en todas las llamadas siguientes. La versión 3 del protocolo tiene estos métodos.

| Método | Parámetros obligatorios | Parámetros opcionales |
| --- | --- | --- |
| `session.open` | ninguno | ninguno |
| `window.list` | run | after, limit |
| `tree.snapshot` | run, window | after, limit, revision |
| `view.inspect` | run, window, view | ninguno |
| `state.dependencies` | run, window, view | ninguno |
| `profile.start` | run | duration_ms, capacity |
| `profile.stop` | run | ninguno |
| `trace.since` | run | after, limit |
| `network.since` | run | after, limit |
| `screen.read` | run, window | after, limit, revision |
| `screen.image` | run, window | ninguno |
| `input.press` | run, window, view | ninguno |
| `input.edit` | run, window, view, text | ninguno |
| `input.adjust` | run, window, view, value | ninguno |

Usa un tamaño de página de 1–128. Si `next` no es null, pásalo como `after` de la página siguiente. Para un árbol, pasa también la revisión de la primera respuesta. Con `STALE_SNAPSHOT`, descarta las páginas parciales. Con `STALE_VIEW` o `STALE_WINDOW`, actualiza la ventana o la instancia correspondiente. Con `STALE_RUN`, vuelve a empezar con `session.open`. Un informe de dependencias incluye los totales y hasta 128 vínculos y 512 aristas; mira los totales antes de dar por completas todas las lecturas. `screen.image` puede responder `IMAGE_PENDING` mientras la plataforma sigue dibujando: vuelve a pedirla al cabo de un momento. Windows responde `IMAGE_UNSUPPORTED`. Consulta los [tipos del protocolo](../crates/rnkit-inspect-protocol/src/lib.rs) y la [prueba del cliente](../tools/rnkit/check-stdio.cjs).

Para `network.since`, lee `result.page.events`. Usa `result.page.next` como `after` mientras queden
páginas, y después `result.page.cursor` para la siguiente consulta. `dropped` cuenta los eventos
descartados del búfer limitado. En una ejecución nueva, empieza otra vez desde cero. El búfer de red es
independiente del profiler y no necesita llamar a `profile.start`.

## Acceso local

DevTools y la vista previa web solo escuchan en este equipo. El [transporte para un iPhone emparejado](sdk.md#choose-a-development-device) usa el túnel privado de desarrollo. La dirección contiene una clave para una sola sesión, así que no la compartas, ni abras el puerto mediante un túnel público.

DevTools, `rnkit look` y las herramientas de IA muestran lo que muestra la app: textos, imágenes y lo que hayas escrito en un campo. Usa datos de prueba cuando compartas la pantalla o dejes que un asistente lea la app. `rnkit build` y `rnkit run` no incluyen nada de esto.

## Reproducir la medición del runtime

Desde la copia del framework, usa el mismo optimizador y las mismas aserciones para las dos comparaciones instrumentadas.

%%code 4%%

El [benchmark](../crates/rust-native-kit/examples/inspection_cost.rs) usa un renderer que no dibuja nada, dos escrituras de estado por pulsación, una sola etiqueta y el mismo árbol montado. Muestra la mediana y el p95 en lotes de 1000 pulsaciones con la grabadora inactiva, en marcha y detenida. Las cifras no incluyen el transporte, la disposición ni el dibujo de la interfaz.

## Entender una compilación nativa

Una importación privada con nombre, como `use rust_native::fit_box;`, puede quedarse en una actualización
de pantalla cuando solo la usan los builders de pantallas y componentes. Las funciones auxiliares
compartidas, las reexportaciones, las importaciones con comodín, la posible resolución de traits y los
módulos con dependencias hijas sin resolver cuentan, por prudencia, para la clave nativa. La CLI reúne los
guardados cercanos antes de compilar e indica, cuando puede, la declaración y la línea que cambiaron. Las
actualizaciones de pantalla conservan el proceso; un arranque nativo inicia uno nuevo. Si falta la
confirmación local del guest, trae la app al primer plano y pulsa `r` para enviar un guest completo, o `R`
para reiniciar.
