<!-- english: 775bf9117d23 -->
# Línea de comandos

| Comando | Qué hace |
| --- | --- |
| `rnkit init my-app` | Crea una app |
| `rnkit doctor` | Muestra qué necesita cada plataforma y ofrece instalarlo |
| `rnkit devices` | Enumera teléfonos, simuladores y emuladores |
| `rnkit dev ios` | Ejecuta la app y la recarga cuando guardas. Consulta las [teclas](../start/run.md#keys-while-rnkit-dev-runs) |
| `rnkit run ios` | Ejecuta la app una vez |
| `rnkit build ios` | Compila una versión para publicar |
| `rnkit build ios --ios-device --signed` | Compila y firma para una tienda. Consulta [Publicar una app](../start/release-app.md) |
| `rnkit doctor ios --release` | Comprueba lo que pide una tienda |
| `rnkit dev ios --env dev` | Usa un [entorno](../start/settings.md#environments). Funciona con todos los comandos |
| `rnkit test` | Ejecuta las pruebas |
| `rnkit devtools` | Abre [DevTools](../devtools.md) para la app en marcha |
| `rnkit look` | Enumera lo que muestra la app en marcha. `--picture screen.jpg` guarda una imagen |
| `rnkit press "Save"` | Pulsa un botón de la app en marcha y dice qué cambió |
| `rnkit logs` | Muestra lo que ha impreso la app en marcha |
| `rnkit ai` | Prepara la app para [asistentes de IA](../start/ai.md) |
| `rnkit target add web` | Añade una plataforma a una app |
| `rnkit upgrade` | Actualiza a la vez la CLI, la app, los crates de su repositorio y sus proyectos nativos. Usa `--check` para ver qué está atrasado. Consulta [Actualizar a 0.4](../start/upgrade). |
| `rnkit clean` | Muestra cuánto ocupan los resultados de compilación y los borra si lo confirmas |

Añade `--help` a cualquier comando para ver sus opciones.

## Para editores, scripts y CI

Busca en la API y lee información del proyecto desde un editor, un script o CI.

%%code 1%%

Usa `rnkit api --summary` para auditar los catálogos nativos. Un informe de una sola plataforma muestra los motivos más frecuentes por los que falta una ruta de Rust. El JSON incluye `byKind`, `unboundReasons` con una línea de código de ejemplo, y un recuento aparte, `calls`, de métodos, constructores, funciones, setters, accesos por índice o por nombre, operadores y subíndices. Los tipos, las propiedades generales, los campos y las reglas de herencia se quedan en `rows`. Por ejemplo, una clase final puede tener un constructor público aunque no admita subclases. Una correspondencia identifica una ruta de Rust; para verificarla en el sistema elegido, compila para esa plataforma y prueba tu llamada. Las capas se solapan, sobre todo Swift con las cabeceras de Apple y los miembros web con sus sobrecargas, así que no sumes sus totales.

La CLI construye su índice común a partir de la fachada pública de Rust. Un resultado puede incluir una firma de Rust, la configuración de compilación condicional, ejemplos que coinciden y la línea donde el host elegido crea un control. Si un nombre está sobrecargado, comprueba el propietario y la declaración. Los enlaces a ejemplos localizan el nombre escrito y no resuelven el tipo del receptor.

La búsqueda nativa lee las tablas incluidas en el repositorio para una plataforma. Si has movido la copia con la que se compiló la CLI, apunta `--kit-path` a una copia del kit de confianza. La opción `--simulator` aplica las diferencias de Swift en iOS. Una declaración con correspondencia tiene un binding en la tabla. Un resultado por revisar tiene un candidato cuya sobrecarga hay que comprobar. Una declaración sin binding lleva el motivo del generador. Que esté disponible al ejecutar depende todavía del dispositivo, el sistema y las features activadas, y el resultado JSON mantiene ese estado aparte. Usa `--limit` y el desplazamiento `next` que se devuelve para avanzar por las páginas.

Si hay una app de RNKit seleccionada, mira `lock.status` en `rnkit api --json` y `rnkit context --json`. Si la versión fijada es otra o es ambigua, también aparece un aviso en la terminal. La CLI describe su propia versión de la API común. Que las versiones coincidan no permite detectar diferencias entre copias locales.

Una búsqueda sin resultados en la primera página puede devolver hasta tres sugerencias de escritura con su ubicación. Prueba `rnkit api Button.on_perss` y después busca `Button::on_press`. Las sugerencias no cuentan como coincidencias. En las API nativas, las sugerencias usan un prefijo selectivo e incluyen solo candidatos con correspondencia.

## Descubrir las llamadas de red

%%code 2%%

Los resultados de red incluyen `features`, un enlace a la `guide`, la firma y las condiciones. Los
puntos de entrada habituales incluyen además una expresión `usage`. Revisa el manifiesto de Cargo de la
app antes de usar una API opcional. La [inspección de red](../devtools.md#network) lee los metadatos del
host de depuración y no necesita una sesión del profiler.

## Consultar un proyecto desde un editor o CI

%%code 3%%

- `context` enumera las plataformas configuradas, las rutas de los hosts elegidos y las versiones de `rust-native-kit` que aparecen en Cargo.lock. Si hay varias, las muestra juntas. El análisis lee los metadatos y los nombres de archivo de la app, omite los enlaces simbólicos y los resultados de compilación, y limita la lista a 128 archivos. Nunca compila código. Antes de fiarte de los resultados, mira `truncated` y el `source` del lock.
- `doctor` valida los ajustes del proyecto e informa de las herramientas de cada plataforma. Cada entrada de `checks` tiene un `name`, una `suggestion` y `required`. `buildsHere` es false si la plataforma necesita otro sistema operativo, y en ese caso el informe no falla salvo que la elijas. Añade `--tools` para que falle si faltan herramientas, o `--install` para instalarlas sin preguntar. Usa `--target ios --ios-device` para el SDK de dispositivo. Que una herramienta esté presente no garantiza que el compilador sea compatible ni que todo esté listo para firmar.
- Si falla la comprobación de tipos, `check --json` puede mostrar hasta 32 códigos del compilador, con ubicaciones relativas y enlaces a su explicación. El comando normal muestra el diagnóstico completo.
- `build --json` informa de la plataforma, el triple de Rust, la etapa, el tiempo transcurrido y la ruta relativa del resultado. Tanto `check --release` como `build --release` rechazan las dependencias de desarrollo de RNKit que estén activas, también las indirectas. Las compilaciones que escriben en el host de una misma plataforma se ejecutan una detrás de otra.
- `test --json` informa de los recuentos del arnés de pruebas estándar de Rust y, aparte, del resultado de compilar el host. Con un arnés propio, los recuentos pueden no estar disponibles. Un filtro que no coincide con ninguna prueba estándar falla con `NO_MATCHING_TESTS`.

Estos comandos JSON escriben un único resultado en stdout. Comprueba el estado de salida del proceso. Las herramientas de compilación pueden escribir el progreso o los diagnósticos en stderr.
