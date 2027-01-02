<!-- english: aec823f59458 -->
# Navegación

Pilas, pestañas, enlaces y ventanas independientes.

## Tapar la barra de pestañas o mantenerla

En todas las plataformas, una pantalla de detalle tapa la barra de pestañas y el encabezado. Activa las rutas de shell para mantener la barra de pestañas en pantalla, en toda la app o solo en un detalle.

%%code 1%%

Un detalle abierto encima de otro que tapa la barra también la tapa siempre. El iPad conserva su barra de pestañas, que está arriba.

## Acciones de la barra de herramientas

Usa `toolbar_button(asset, label)` para un icono con etiqueta y una zona de acción de 44 puntos
por defecto. El adaptador de iOS crea un botón del sistema y usa el efecto de cristal si UIKit lo
admite. Los demás hosts usan la imagen de plantilla que aportes. `back_button` usa la flecha de
volver en iOS y, mientras está montado, atiende la acción Atrás del sistema en Android. Conéctalo
a tu navegador de pantallas.

%%code 2%%

`toolbar_action("Save")` es la acción principal de la barra, en palabras. En iOS es un botón
destacado del sistema, de cristal donde lo hay. Los demás hosts dibujan un botón relleno.
`.tint(color)` define el color de su superficie.

%%code 3%%

Usa `.ios_symbol("gearshape")` para preferir un símbolo del sistema en iOS y `.foreground(color)`
para teñir un icono. `bar_material(active, background)` aporta una capa no interactiva para un
encabezado con desplazamiento: material fino en iOS y el color indicado en los demás hosts. La
estructura de la página, el cajón y la presentación los eliges en la app.

## Transiciones

Si no eliges nada, cada plataforma usa su propia transición.

| Plataforma | Al abrir un detalle |
| --- | --- |
| iOS | Entra deslizándose desde el lado, y se vuelve deslizando desde el borde |
| Android | La animación que usa el dispositivo entre dos actividades |
| Windows | Sube un poco mientras aparece |
| macOS, web | Muestra la página siguiente de inmediato |

Elige una para tener el mismo movimiento en todas partes. Al volver se reproduce al revés.

%%code 4%%

`slide`, `slide_up`, `fade`, `zoom`, `none` y `platform` están listas para usar. En `enter` describes dónde empieza la página nueva, y en `exit`, dónde termina la de debajo. Los desplazamientos son fracciones de la página, así que `offset(0.0, 1.0)` es una altura completa más abajo. En iOS, al deslizar desde el borde, la transición elegida se reproduce al revés bajo el dedo.

## Un botón de volver propio

Usa `rust_native::system_back` para llevar la acción Atrás del sistema en Android al mismo
manejador que un botón visible de la página activa. El botón conserva su estilo y su etiqueta de
accesibilidad.

%%code 5%%

Si un editor tiene el teclado abierto, prueba la primera acción Atrás con el teclado visible y la
siguiente cuando ya se ha cerrado. Una sola acción Atrás nunca debe cerrar dos páginas. Consulta
las [comprobaciones de transición de pantalla](../transition-testing).

## Pilas, pestañas y enlaces

El [ejemplo de los capítulos](../../examples/counter/src/chapters.rs) comparte un mismo handle de menú entre botones normales. Una pestaña también se puede elegir desde una barra lateral propia o con un comando de teclado.

%%code 6%%

- Usa `pages.fill()` en una capa superpuesta, o `pages.fill_width().grow(1)` en una columna con altura limitada. Las pilas, capas y vistas de desplazamiento raíz llenan la página por defecto. Usa `.intrinsic()` para centrar un contenedor con el tamaño de su contenido. Una etiqueta o un botón sueltos conservan su tamaño natural. Mira el [ejemplo de páginas redimensionables](../../scripts/layout/README.md#fill-the-active-page-after-a-resize).
- Usa `navigation_stack(home())` para una sola pila, o `tabs().tab(key, screen).initial(key)` para pilas independientes. Declara las pestañas antes de llamar a `.handle()`. El handle se puede copiar. `.selected()` y `.is_selected(key)` son reactivos.
- Los cambios de página se animan por defecto. Usa `.animated(false)` en `navigation_stack`, `tabs` o `tab_scaffold` para desactivar todas las transiciones. Tampoco hay movimiento cuando el sistema pide movimiento reducido.
- El armazón de pestañas de iOS usa controladores de navegación de UIKit. Las pilas incrustadas en iOS usan una transición de Core Animation limitada a sus propios bordes. Android usa transiciones nativas de deslizamiento y fundido dentro de la Activity actual. El primer montaje, restaurar el historial y reconectar un host no repiten transiciones. Tiene prioridad el ajuste de movimiento reducido del host.
- Una pestaña se construye la primera vez que se elige. Una pantalla oculta conserva su estado, sus controles nativos, su posición de desplazamiento y su historial, pero no puede activar botones, completar gestos ni navegar. Su ciclo de vida termina cuando se quita, así que cambiar de pestaña no cancela por sí solo las tareas en segundo plano.
- `nav.push(screen)`, `nav.replace(screen)` y `nav.reset(screen)` se aplican a la pestaña actual. Volver en la raíz de una pestaña nunca elige la pestaña anterior. En una pila anidada puede volver al detalle que la contiene. Devuelve las peticiones desde una acción, llama a `.send()` o espera un resultado con tipo. `nav.finish(value)` devuelve un valor y `nav.back()` cancela. Un callback no puede escribir en un propietario ya eliminado.
- `.dismissible(false)` impide que el sistema cierre un detalle. Una acción explícita todavía puede llamar a `.back()`. Un callback del sistema se limita a su detalle original y no puede cerrar otro. `Runtime::system_back()` devuelve false cuando le toca al sistema encargarse de Atrás.
- UIKit admite en un detalle un gesto interactivo desde el borde inicial. AppKit, WinUI y el DOM atienden Escape dentro de la ventana o del punto de montaje. WinUI también acepta Go Back y el botón B del mando. Android se registra en el dispatcher del sistema a partir de la API 33.
- En Android 14 y posteriores, el gesto de volver del sistema puede descubrir desde cualquiera de los dos bordes la página conservada. La vista previa usa una capa nativa si la página anterior ya tiene tamaño. Un enlace profundo puede crear una página sin medir; en ese caso solo se desliza el contenido que sale. Si se cancela, se mantienen el borrador, el foco y la ruta. Una tecla o una animación desactivada confirman el cambio directamente. Con el APK de depuración, en un emulador con navegación por gestos y animaciones activadas, ejecuta `python3 examples/counter/hosts/android/check.py emulator-5554 --predictive`.
- Una Activity propia que use el callback anterior de la plataforma puede reenviarlo a `android::system_back(env, key)`, y llamar a la superclase si devuelve false.
- Ejecuta el host en Rust con `--chapters` en macOS, `-chapters` en iOS, `--rust --chapters` en Windows, `--es screen chapters` en Android o `#chapters` en la web. Los hooks de presentación necesitan vistas nativas gestionadas por Rust.
- Las pestañas web no tocan la URL ni el historial del navegador si su propietario no llama a `.browser_history(...)` o, a más bajo nivel, a `web::bind_history`. La [demo de páginas enlazadas](../../examples/counter/src/links.rs) usa las mismas pilas conservadas y los mismos tipos de pantalla.

### Abrir una pantalla enlazada

Da a las raíces de pestaña públicas rutas de aplicación únicas. Las demás se mantienen privadas con `.tab(...)`. Resuelve cada detalle de forma explícita, incluido el permiso del usuario para verlo.

%%code 7%%

- Llama a `menu.open_path(path)` desde una acción o cuando el grupo ya esté montado. Si devuelve true, la petición se aceptó. Usa `menu.visit()` en un efecto para observar la ruta confirmada. Con un historial externo o un enlace inicial, usa `menu.restore_path(path)`. Devuelve false si el propietario está cerrado, la transición bloqueada o la ruta es desconocida.
- Pasa una ruta de aplicación absoluta y decodificada, de hasta 4096 bytes. Se rechazan los separadores codificados. En la ruta decodificada no valen los segmentos vacíos o de puntos, los espacios, los caracteres de control, las barras invertidas, los signos de porcentaje, las consultas ni los fragmentos. Las funciones nativas y las web usan el mismo decodificador de rutas.
- En una app nativa nueva, añade `schemes = ["notes"]` en `[package.metadata.rnkit.app]`. Llama a `menu.bind_url("notes", "open")` al construir la pantalla propietaria para aceptar `notes://open/diary/42`. Cada enlace se limita a la ventana que lo recibe. Registra el esquema y comprueba en el resolvedor si el usuario tiene acceso: un esquema por sí solo no concede permisos.
- Usa `on_open_url` para un tratamiento propio. `link_path(url, "notes", "open")` comprueba el esquema completo y el host ASCII, rechaza puertos y credenciales, y decodifica una ruta absoluta. El [ejemplo de host con sus pruebas](../../scripts/links/README.md) cubre el arranque en frío, las apps en marcha, los enlaces duplicados, las rutas rechazadas, las pestañas conservadas y Atrás.
- La [escena de iOS](https://developer.apple.com/documentation/uikit/uiscene/connectionoptions/urlcontexts), el [delegado de AppKit](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/application(_:open:)) y la [actividad de Android](https://developer.android.com/guide/components/activities/tasks-and-back-stack) de los proyectos recién generados reenvían las direcciones entrantes. Android usa `singleTop` para que la actividad superior pueda recibir otro intent. Windows admite la [activación por protocolo](https://learn.microsoft.com/en-us/windows/apps/develop/launch/handle-uri-activation) y una URL pasada como argumento único del ejecutable. Una instancia en marcha recibe la [activación redirigida](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/applifecycle/applifecycle-single-instance). Las apps sin empaquetar siguen necesitando un instalador que registre el protocolo. El código de host existente es tuyo: al actualizar, incorpora los manejadores correspondientes de un proyecto nuevo.
- Encadena `.page(parent_path, parent()).page(path, detail())` para que una entrada en frío tenga un destino de vuelta en cada nivel. Los prefijos existentes conservan sus vistas y sus entradas. Volver a abrir la ruta visible no añade un duplicado. En la navegación normal, usa `nav.push(entry()).path("/diary/42")` con el mismo resolvedor. Las páginas sin ruta registrada no tocan la URL.
- Pon `.browser_history(...)` después de declarar las pestañas y los enlaces, en un solo grupo público por documento. Conecta tanto la VM de desarrollo web como el sitio publicado. Las plataformas nativas mantienen su comportamiento habitual al volver. Si una app web existente usa `web::bind_history`, quédate solo con una de las dos API.
- `BrowserHistory::SingleEntry` mantiene todo el grupo en la entrada actual del navegador. Atrás en el navegador puede salir de la app incluso desde un detalle; volver dentro de la app sigue su propia pila. `BrowserHistory::Details` registra los detalles nuevos con [pushState](https://developer.mozilla.org/en-US/docs/Web/API/History/pushState). Los cambios de pestaña usan [replaceState](https://developer.mozilla.org/en-US/docs/Web/API/History/replaceState), así que una entrada anterior del navegador todavía puede reabrir otra pestaña. Restaurar mediante [popstate](https://developer.mozilla.org/en-US/docs/Web/API/Window/popstate_event) no crea entradas.
- `BrowserAddress::Fragment` funciona en un alojamiento estático, también en un subdirectorio. Prueba `/?history=single#/diary/42` en la demo del contador. Con `BrowserAddress::Path`, configura el servidor para que sirva `index.html` en las rutas públicas y los recursos en sus rutas originales. La plantilla con rutas define `base_path = "/"` en `[package.metadata.rnkit.web]`, en Cargo.toml. Eso escribe un único `<base>` en el HTML generado, para que los enlaces anidados carguen el mismo Wasm y las mismas imágenes. En un despliegue estático en `/notes/`, usa direcciones con fragmento y `base_path = "/notes/"`. El ajuste sirve para localizar los recursos y no antepone nada a los nombres de las rutas. La vista previa local de la CLI admite rutas de documento sin extensión: prueba ahí `/diary/42?history=details&address=path`. Recargar reconstruye la pantalla. Guarda aparte los datos sin guardar.

### Ventanas independientes

Usa `open_window(screen)` en un callback de entrada. Cada ventana tiene su propio almacén de
modelos, su navegación, su entrada y su cierre. Para compartir un objeto concreto, pásalo de forma
explícita a la pantalla de destino. Guarda el handle débil solo si después vas a tener que enfocar
o cerrar la ventana nueva.

%%code 8%%

- La forma corta, `.on_press(|| open_window(notes()))`, ejecuta la acción y descarta el resultado.
  Usa `.send()` para decidir qué hacer si la petición falla. En un callback externo, captura
  `navigation()` al construir y llama a `nav.open_window(notes()).send()` en el hilo de la
  interfaz. Si el origen se ha eliminado, está oculto o en transición, recibe
  `WindowError::Inactive`. Una celda reciclada también comprueba si sigue viva su pantalla.
- `WindowHandle::is_open()` sigue el aviso de cierre nativo del host. `focus()` y `close()`
  devuelven si el host aceptó la petición. Un handle cerrado no se puede reutilizar para otra
  ventana. El tamaño es una preferencia en unidades lógicas, y el gestor de ventanas puede
  ajustarlo.
- En una [ventana de escritorio](../start/settings.md#desktop-launch-size), encadena
  `.min_size(w, h)`, `.max_size(w, h)` o `.resizable(false)`. Cada ventana empieza con su propia
  política. Las dimensiones nulas o incoherentes devuelven `InvalidOptions`. El navegador puede
  pedir un tamaño inicial. Pasar límites de redimensionado a una ventana emergente del navegador,
  o a un host de Windows que solo admite tamaño, devuelve `Unsupported`.
- La aplicación AppKit independiente y los proyectos nuevos de WinUI admiten ventanas
  independientes. La ventana inicial puede cerrarse primero. Al actualizar un host de Windows,
  cambia `Program.cs` y `entry.rs` a la vez. Un host personalizado puede instalar una fábrica con
  `Runtime::set_window_opener` antes de montar, y guarda un `WindowLease` hasta el aviso de cierre
  nativo.
- El host del navegador usa [window.open](https://developer.mozilla.org/en-US/docs/Web/API/Window/open)
  en el evento de entrada. Si se bloquea la ventana emergente, devuelve `Denied`. Las ventanas
  hijas comparten el módulo original y terminan con él. Solo el documento principal puede vincular
  el historial del navegador. Para otra sesión independiente de la aplicación, navega a un enlace
  público en un documento aparte.
- Los hosts generados para UIKit, con una sola escena, y para Android, con una sola actividad,
  devuelven `Unsupported`. La aplicación decide qué mostrar en su lugar. Consulta el
  [proyecto de varias ventanas y sus pruebas por plataforma](../../scripts/multiwindow/README.md).
