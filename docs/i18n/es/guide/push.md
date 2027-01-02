<!-- english: 6a80d11d9462 -->
# Notificaciones push

Tu servidor envía un mensaje mediante el servicio de cada plataforma y, al tocarlo, se abre una pantalla de la app. El paquete `rnkit-push` obtiene el token que necesita tu servidor, avisa de los mensajes mientras la app está en marcha y entrega a la app el enlace del mensaje tocado como cualquier otro enlace.

| Plataforma | Servicio | Qué contiene el token |
| --- | --- | --- |
| iOS, macOS | Apple Push Notification service | Un token de dispositivo, y si pertenece al sandbox |
| Android | Firebase Cloud Messaging | El ID de instalación de Firebase |
| Windows | Windows Push Notification Services | La dirección de un canal. Solo para un MSIX con una identidad de Partner Center |
| Web | Web Push | Una suscripción del navegador |

Para una notificación que programa el propio dispositivo no hace falta ningún paquete. Consulta [`device::Notice`](./device.md).

## Configuración

%%code 1%%

- **iOS**: `push = true` añade la capacidad push. Activa Push Notifications para el identificador en el portal de desarrolladores de Apple y crea una clave de APNs con la que firme tu servidor. `rnkit build ios --signed` para la App Store, ad hoc o empresa usa el servicio de producción. Todas las demás compilaciones usan el sandbox. Para elegirlo tú, define `"aps-environment"` en `[package.metadata.rnkit.ios.entitlements]`.
- **macOS**: macOS no inicia una app que declara push sin tener un perfil, así que las compilaciones de desarrollo responden con un error de Apple. Para `rnkit build macos --signed`, crea un perfil de Developer ID con notificaciones push y define `profile = "Notes.provisionprofile"` en `[package.metadata.rnkit.macos]`.
- **Android**: añade en la consola de Firebase una app con tu identificador y descarga `google-services.json`. La compilación lee la entrada con el identificador de la app, así que un solo archivo sirve para todos los [entornos](../start/settings.md) que hayas añadido ahí. Los dispositivos necesitan los servicios de Google Play.
- **Windows**: reserva la app en Partner Center y define `identity`, `publisher` y `publisher_name` en `[package.metadata.rnkit.windows]`. Una compilación que no venga de un MSIX con esa identidad responde `PushError::Unsupported`. Microsoft describe este canal para apps UWP y recomienda el gestor de notificaciones del Windows App SDK para apps de escritorio. Ese gestor no funciona en todas las apps autocontenidas, que son las que crea el kit.
- **Web**: crea un par de claves VAPID con tu biblioteca de Web Push y pon la clave pública en `PUSH_WEB_KEY`. La privada se queda en tu servidor. Push necesita `https` o `localhost`. En un iPhone, el usuario tiene que añadir antes la app a la pantalla de inicio.

## Obtener el token

%%code 2%%

`register` pide el permiso, así que la primera vez llámalo desde un botón. Después, llámalo en cada inicio y vuelve a enviar el token a tu servidor, porque el servicio puede reemplazarlo. `Token` se serializa a JSON con el nombre de su servicio:

%%code 3%%

`unregister` detiene los mensajes a este dispositivo, por ejemplo al cerrar sesión. `show_while_open(false)` oculta los mensajes mientras la app está abierta y solo avisa de ellos, útil para la conversación que está en pantalla. Un navegador los muestra en cualquier caso.

## Enviar un mensaje

Pon en `link` la dirección de una pantalla. Al tocar el mensaje, la app se abre ahí mediante [`on_open_url` y las rutas](./navigation.md) que usan los demás enlaces. Usa uno de los `schemes` o `domains` de la app.

**APNs**: envía un POST a `api.push.apple.com`, o a `api.sandbox.push.apple.com` cuando `sandbox` sea true. El topic es el identificador de la app. `link` va junto a `aps`.

%%code 4%%

**FCM**: usa la API HTTP v1, con el ID de instalación como `fid`. Envía solo `data`. Así es la app la que muestra el mensaje, con su propio icono y de la misma manera esté abierta o cerrada.

%%code 5%%

Si incluyes una parte `notification`, Firebase muestra el mensaje cuando la app está cerrada. El enlace sigue funcionando desde `data`. Pon `rnkit_notification` en `android.notification.icon` para usar el icono monocromo de la app.

**WNS**: envía el toast al canal con un POST y la cabecera `X-WNS-Type: wns/toast`. Windows abre el enlace por su cuenta, así que tiene que ser uno de los `schemes` de la app.

%%code 6%%

**Web Push**: cifra este JSON con tu biblioteca. `link` es una dirección del mismo sitio. `tag` reemplaza un mensaje anterior con la misma etiqueta.

%%code 7%%

Cualquier otro texto que pongas junto a `link` en Apple y Android, o dentro de `data` en la web, llega en `message.data`. El servicio que transporta el mensaje puede leer el título y el cuerpo, así que no pongas ahí nada que deba ser privado.

## No incluido

- Mensajes que despiertan una app cerrada sin mostrar nada. Con la app cerrada, Android no ejecuta nada de tu código Rust al recibir un mensaje.
- Imágenes, botones y respuestas dentro de una notificación.
- `Event::Message` para un mensaje que mostró el sistema mientras la app estaba en segundo plano.
