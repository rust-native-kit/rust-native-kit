<!-- english: 0b9e1954b2e7 -->
# Funciones del dispositivo

Accede desde el código común al portapapeles, al menú de compartir, al almacenamiento y a otras funciones del sistema.

Llámalas desde un botón u otro evento. La respuesta llega a la pantalla que preguntó, y se descarta si esa pantalla ya se cerró.

%%code 1%%

| Función | iOS | Android | macOS | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `clipboard`, `storage`, `open_link`, `toast`, `choose`, `pick_date`, `pick_time` | sí | sí | sí | sí | sí |
| `share` | sí | sí | sí | no | si el navegador lo tiene |
| `platform`, `development`, `today` | sí | sí | sí | sí | sí |
| `secrets` | sí | sí | sí | sí | no |
| `data_dir`, `SecretStore` (código nativo) | sí | sí | sí | sí | no |
| `pick_file`, `files().read` | sí | sí | sí | no | sí |
| `files().copy` | sí | sí | sí | no | no |
| `take_photo` | sí | sí | no | no | si el navegador lo tiene |
| `notify` | sí | sí | sí | no | si el navegador lo tiene |
| `Notice` inmediato | sí | sí | sí | no | si el navegador lo tiene |
| `Notice` programado | sí | sí | sí | no | no |
| `permission` | sí | sí | sí | no | si el navegador lo tiene |
| `open_settings` | sí | sí | sí | sí | no |
| `connection` | sí | sí | sí | sí | con conexión o sin ella |
| `keep_awake` | sí | sí | sí | sí | si el navegador lo tiene |
| `locate` | sí | sí | sí | sí | sí |
| `authenticate` | sí | sí | sí | sí | no |
| `Haptic` | sí | sí | no | no | no |
| `StatusBar` | sí | sí | no | no | no |

`Answer::Unsupported` significa que el dispositivo o la plataforma no tiene esa función. `Answer::Denied` significa que el usuario la rechazó.

## Elegir un archivo de cualquier tamaño

`pick_file` y `files().read` dan el nombre y los bytes. No hay límite de tamaño, y la
pantalla sigue funcionando mientras se lee el archivo. Los bytes ocupan esa misma cantidad
de memoria, así que para un video o un documento grande es mejor pedir una ruta:

%%code 2%%

Un tipo es una extensión o un tipo MIME. Donde la plataforma lo permite, el usuario no puede
elegir otra cosa; aun así, comprueba lo que has recibido.

La copia está en la carpeta de archivos temporales y pertenece a tu app. Muévela si quieres
conservarla: el kit borra las copias de más de un día.

## El host actual

Usa `device::platform()` cuando la presentación dependa del host. Por ejemplo,
`device::platform().mobile()` abarca iOS y Android. Una pantalla en la VM de recarga en
caliente ve su host real. Una compilación normal para el navegador devuelve
`device::Platform::Web`. El enum es no exhaustivo.

`device::today()` devuelve la fecha local del calendario. `date.weekday()` es cero el
domingo y seis el sábado. Si una pantalla puede quedarse abierta toda la noche, vuelve a leer
la fecha al reanudar. `device::development()` indica si el host tiene activas las aserciones
de depuración. El control de acceso tiene que aplicarse en el código nativo y en el servidor.

## Almacenamiento nativo

Para las preferencias de la interfaz, `device::storage` ofrece operaciones asíncronas para
guardar, cargar y borrar. `device::secrets` entrega secretos pequeños a una pantalla en los
dispositivos compatibles. Deja las claves de bases de datos y otras credenciales exclusivas
del host dentro de un [servicio nativo](api-functions.md#open-a-native-service-once). Las API
síncronas de abajo pueden tener que esperar al disco o a la aprobación del sistema.

%%code 3%%

Usa un identificador de app estable y un nombre de credencial distinto para cada base de
datos. `data_dir` crea un subdirectorio de Application Support en las plataformas de Apple,
del directorio de la app sin copia de seguridad en Android, o de Local AppData en Windows.
`SecretStore` usa Keychain en las plataformas de Apple, Android Keystore con registros
cifrados y privados de la app en Android, y Windows Credential Manager en Windows. Las apps
de navegador tienen que aportar su propia estrategia de almacenamiento.

- `get` devuelve `Ok(None)` si el elemento no existe. Si no se puede acceder al almacén, devuelve un error. `StorageError::NoAccess` significa que el sistema denegó el acceso en la sesión actual. En Windows, comprueba que el proceso se ejecute en la sesión de escritorio del usuario conectado.
- `set` reemplaza un valor, y `remove` también tiene éxito si el elemento no existe.
- `database_key` genera una clave aleatoria de 32 bytes, codificada en hexadecimal en minúsculas, solo para una base de datos nueva. Si falta la clave de unos datos que ya existen, devuelve `StorageError::Missing`. Muestra el error y recupera la clave original antes de volver a abrir la base de datos.
- Las aplicaciones de Android existentes pueden activar una [migración de claves antiguas](../native/android.md#native-dependencies-and-storage) para preferencias cifradas compatibles.
- `get_or_create_key` es para la creación inicial. El inicializador pone en serie las llamadas simultáneas de un mismo proceso. Si hay varios procesos independientes, coordínalos aparte.

El simulador necesita la firma de Xcode para usar Keychain. En macOS, una identidad de
desarrollo puede evitar que se pida acceso de nuevo tras cada compilación nativa. Consulta
[la firma de desarrollo](../native/apple.md#development-signing).

## Notificaciones del dispositivo

%%code 4%%

Un segundo aviso con el mismo nombre reemplaza al primero. Al tocarlo se abre la app, y el enlace llega a [`on_open_url`](navigation.md#opening-a-linked-screen). Para el caso en que el toque inicia la app, un host de iOS creado antes de esta versión necesita la llamada a `rnkit_device_ready` del [App.swift actual](../../tools/rnkit-build/templates/hosts/ios/App.swift) y su línea en `App.h`. Indica `notifications` en los [permisos](permissions.md), o `scheduled_notifications` si usas `after`. Para ahorrar batería, Android entrega un aviso programado con unos minutos de margen, y lo conserva aunque se reinicie el teléfono.

## Explicar antes de pedir permiso

%%code 5%%

El sistema muestra su pregunta una sola vez. Después de un rechazo, la respuesta solo se puede cambiar en los ajustes del sistema.

## Red y pantalla

`device::connection()` devuelve un estado que sigue la forma en que el dispositivo se conecta a la red: `Offline`, `Wifi`, `Cellular`, `Wired` u `Other`. Es `None` hasta que el sistema responde. Android necesita `connection = true` en los permisos. Tener conexión no garantiza que tu servidor responda.

`device::keep_awake(true)` mantiene la pantalla encendida, por ejemplo para una receta. Llámalo con `false` en `on_dispose`.

## Respuesta táctil

Llama a `Haptic::Light.play()` en el manejador de un toque. Eso pide un impacto ligero en iOS
y `KEYBOARD_TAP` en Android. Usa `Haptic::Selection.play()` cuando cambie el valor elegido.
Pide la respuesta una sola vez por interacción. Un cajón o una barra de pestañas configurados
con `.haptics(true)` ya piden la suya.

%%code 6%%

Que el usuario note el toque depende del hardware y de los ajustes de respuesta táctil del
dispositivo. Comprueba la intensidad en un teléfono físico.

## Barra de estado

La barra del sistema, en la parte superior del teléfono, muestra el reloj, la señal y la batería. Sus letras siguen la apariencia clara u oscura. Elígelas tú cuando la pantalla de detrás tenga otro color, u oculta la barra para una imagen o un video a pantalla completa.

%%code 7%%

| Llamada | La barra |
| --- | --- |
| `StatusBar::new().apply()` | sigue la apariencia |
| `StatusBar::new().light().apply()` | letras claras, para una pantalla oscura |
| `StatusBar::new().dark().apply()` | letras oscuras, para una pantalla clara |
| `StatusBar::new().hidden().apply()` | oculta |

La barra conserva en todas las pantallas lo último que se aplicó. En Android, al deslizar desde el borde superior, una barra oculta aparece un momento. Los equipos de escritorio y los navegadores no tienen esta barra e ignoran la llamada.

## Tus propios toasts

`device::toast` muestra una línea con el aspecto del sistema. Un `toaster()` muestra cualquier vista y te deja elegir de dónde sale.

%%code 8%%

## Permisos

Indica en `Cargo.toml` lo que usa la app. La [guía de permisos](permissions.md) enumera todos los nombres y explica cómo añadir cualquier otra entrada.

%%code 9%%

Sin su línea, `take_photo`, `locate` y `authenticate` responden `Answer::Unsupported` en las plataformas de Apple, y la app no contiene su código.
