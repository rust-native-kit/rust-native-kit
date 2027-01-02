<!-- english: c25815b49d5c -->
# Páginas web en la app

El paquete `rnkit-webview` muestra una página web, o tu propio HTML, como parte de una pantalla, con la vista web de cada plataforma.

| Plataforma | Vista |
| --- | --- |
| iOS, macOS | `WKWebView` |
| Android | `android.webkit.WebView` |
| Windows | `WebView2` |
| Web | Un `<iframe>`, que puede hacer menos. Consulta [En un navegador](#in-a-browser) |

Para llevar a alguien a un sitio web basta con `device::open_link`, sin ningún paquete. Google no permite iniciar sesión en su servicio dentro de una vista web.

%%code 1%%

## Mostrar una página

%%code 2%%

Una página no tiene tamaño propio, así que dáselo a la vista. El origen es una función: cuando cambia un estado dentro de ella, la vista carga la página nueva. `WebSource::html(html)` muestra HTML de la app, y `.base(url)` define dónde empiezan sus enlaces relativos.

`page` es un valor pequeño que copias en los manejadores. Tiene `back`, `forward`, `reload` y `stop`, que devuelven `WebError::NotShown` mientras la vista no está en pantalla.

## Seguir la página

| `WebEvent` | Cuándo |
| --- | --- |
| `Started { url }` | Una página empieza a cargarse |
| `Finished { url, back, forward }` | Ya se cargó. Los dos indicadores dicen si hay adónde ir |
| `Failed { url, message }` | No se cargó la página en sí. No se avisa de una imagen que falta |
| `Title(text)` | Cambió el título |
| `Message { text, origin }` | La página envió un mensaje |
| `Outside(url)` | Un enlace que la regla no mantiene dentro |

## Elegir qué enlaces se quedan

- `Links::all()` mantiene dentro todas las direcciones web. Es el valor predeterminado.
- `Links::only(["example.com", "*.example.com"])` mantiene dentro estos hosts. `*.` abarca los subdominios, pero no el propio host.
- `.report_only()` te entrega los demás enlaces como `WebEvent::Outside` sin abrirlos.

Un enlace que no cumple la regla se abre en el navegador si empieza por `http`, `https`, `mailto`, `tel` o `sms`. De las demás direcciones solo se avisa, porque una página podría usarlas para abrir cualquier app. Un enlace que pide una ventana nueva se abre en la misma vista.

## Hablar con la página

`evaluate` ejecuta JavaScript y devuelve el último valor como JSON:

%%code 3%%

La página envía un texto con `rnkit.postMessage("saved")` y tú recibes `WebEvent::Message`. Puede llamarlo cualquier página que abra la vista, así que comprueba `origin` antes de actuar.

Cuando un script lanza una excepción, recibes `WebError::Script` en iOS, macOS y Windows, y también con tu propio HTML en un navegador. Android responde `null`. Los mensajes en Android necesitan un Android System WebView que admita web message listeners; en uno más antiguo, la página no tiene el objeto `rnkit`.

## En un navegador

Un navegador no deja que un sitio acceda al interior de otro. Con una dirección de otro sitio, `back`, `forward`, `stop` y `evaluate` devuelven `WebError::Unsupported`. `Title`, `Failed` y la regla de enlaces no funcionan, y `reload` vuelve a la primera dirección. Una página así envía mensajes con `parent.postMessage("saved", "https://your-app.example")`. Además, un sitio puede negarse a mostrarse en un marco.

Tu propio HTML se ejecuta en un sandbox sin acceso a tu sitio. Ahí sí funcionan `evaluate`, el título, los mensajes y la regla de enlaces.

## Cuando se cierra la pantalla

La vista detiene la página y devuelve su memoria. En Android, la página también se pausa mientras la app está detrás de otras. Los demás sistemas la pausan por su cuenta.

Las cookies se quedan en el almacén de la app, separadas de las del navegador. En Windows están en `%LOCALAPPDATA%\rnkit`. Windows 11 incluye el runtime de WebView2. Un Windows más antiguo puede necesitar el [instalador de Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/).
