<!-- english: c718dc529e2c -->
# Trabajar con un asistente de IA

Deja que Claude Code, Cursor u otro asistente escriba tu app, la vea y compruebe su propio trabajo.

Las apps nuevas ya vienen preparadas para esto. Si ya tienes una app, ejecuta esto en su carpeta:

%%code 1%%

Añade una guía y una conexión, y respeta las líneas que tú hayas escrito en esos archivos.

| Archivo | Para qué sirve |
| --- | --- |
| `AGENTS.md` | La guía: cómo escribir una pantalla, los errores habituales y cómo comprobar el trabajo |
| `CLAUDE.md` | Dirige a Claude Code a la guía |
| `.mcp.json` | Conecta Claude Code con la app en marcha |
| `.cursor/mcp.json` | Conecta Cursor con la app en marcha |

## Pruébalo

1. Ejecuta `rnkit dev web`, u otra plataforma, y déjalo abierto.
2. Inicia tu asistente en la carpeta de la app. Es posible que te pregunte si puede usar las herramientas de `rnkit`.
3. Pide algo que puedas ver: «Pon verde el botón de la pantalla de inicio y enséñame la pantalla».

El asistente edita el código, la app abierta se recarga y el asistente mira el resultado.

## Pedir una función de red

Las instrucciones que se generan con el proyecto describen los cinco
[paquetes de red](../guide/networking.md) opcionales. Una buena tarea para un
asistente de programación concreta el contrato con el servidor y lo que hay que verificar.

> Usa el endpoint de títulos que ya existe. Pon la petición en `src/api.rs` y la
> caché en un modelo compartido por las dos pantallas de libros. Incluye la cuenta
> en la clave. Mantén montado el contenedor de desplazamiento mientras se actualiza.
> Verifica que dos lecturas simultáneas envían un solo GET, que el reintento sin
> conexión funciona y que al cerrar sesión se borran los datos. Muestra el resultado
> de `rnkit_network` sin credenciales.

Consulta `rnkit api QueryCache::query --common --json` antes de escribir código.
El resultado incluye la feature necesaria, la firma, la ubicación en el código fuente,
un ejemplo y el enlace a la guía. Comprueba qué plataformas tiene activadas la app. Una
llamada gRPC desde el navegador necesita un endpoint gRPC-Web. Un stream en segundo plano
necesita un propietario y una política de cancelación. No hay que inventar endpoints,
respuestas correctas ni código de enlace con la plataforma.

## Qué puede hacer el asistente

| Herramienta | En una terminal | Qué hace |
| --- | --- | --- |
| `rnkit_look` | `rnkit look --picture screen.jpg` | Muestra la pantalla: una imagen y cada vista con su texto, posición, colores, estado y línea de código |
| `rnkit_press` | `rnkit press "Save"` | Pulsa un botón y dice qué cambió |
| `rnkit_type` | `rnkit type "Email" "a@b.c"` | Escribe texto en un campo |
| `rnkit_set` | `rnkit set "Volume" 40` | Mueve un interruptor, un deslizador o un selector |
| `rnkit_network` | `rnkit inspect --target web network --json` | Muestra los metadatos recientes de HTTP, WebSocket y gRPC del host de depuración. Selecciona la plataforma que está en marcha |
| `rnkit_logs` | `rnkit logs` | Lee lo que imprime la app, los panics y el resultado de la última recarga |
| `rnkit_notes` | `rnkit notes` | Lee las notas que dejaste en DevTools |
| `rnkit_api` | `rnkit api button --common` | Encuentra la firma real de una función |
| `rnkit_context` | `rnkit context` | Enumera las plataformas y los archivos fuente de la app |

Un asistente sin MCP puede usar los comandos de terminal. En Windows todavía no hay imagen, así que el asistente lee la lista.

## Señala lo que quieres decir

Pulsa `d` en la terminal de `rnkit dev` para abrir [DevTools](../devtools.md). Elige una vista, escribe «menos espacio aquí» y dile al asistente: «mira mis notas». Recibe la vista, su línea de código y los valores actuales.

## Otro asistente

Cualquier cliente MCP puede iniciar `rnkit mcp` en la carpeta de la app. Se comunica por la entrada y la salida estándar.

%%code 2%%

Si tienes varias apps en marcha a la vez, añade `"--target", "web"` a los argumentos. Para un chat sin herramientas, pega [llms.txt](https://rnkit.dev/llms.txt) o la versión más larga, [llms-full.txt](https://rnkit.dev/llms-full.txt).

## Privacidad

Las herramientas funcionan solo mientras `rnkit dev` está en marcha, y solo en tu equipo. El asistente ve los textos y las imágenes de la app, así que usa cuentas y datos de prueba. Una compilación de release no incluye ninguna de estas herramientas.
