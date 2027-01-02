<!-- english: 7b23fe194374 -->
# Temas y tamaño de ventana

Estilos reutilizables, colores claros y oscuros, y disposiciones que siguen a la ventana.

Un estilo es una función de Rust. Las reglas de un botón según su estado se aplican campo a campo, con esta prioridad: desactivado, pulsado, con el puntero encima y con el foco. Los campos que omitas toman el siguiente valor que corresponda y, al final, el estilo base. Un ajuste base posterior puede cambiar el valor predeterminado sin quitar las reglas. El estado con el puntero encima necesita un dispositivo de entrada que lo permita. Un botón desactivado se ve atenuado. Si defines `.disabled(...)` o `.opacity(...)`, se usa tu aspecto.

%%code 1%%

`environment()` usa la ventana actual. Lee `width()`, `height()`, `size()`, `width_class()`, `safe_area()`, `scale()`, `text_scale()`, `appearance()`, `right_to_left()`, `reduce_motion()`, `active()` o `locale()` en el closure de una propiedad. Las clases de ancho son compacta por debajo de 600 unidades lógicas, mediana por debajo de 840 y expandida a partir de 840. Un vínculo que solo lee la clase puede pasar por alto los cambios de tamaño dentro de ella. Son puntos de corte de la ventana, independientes de la familia del dispositivo y del ancho de cada control.

Para las pantallas plegables de Android, activa `rust-native-kit/android-folds`. Lee `window.fold()` o `window.folds()` para conocer la postura actual y la geometría de la bisagra, aparte del tamaño de la ventana y de los márgenes seguros. Una pantalla normal, o un host sin proveedor, no devuelve pliegues. Mira el [ejemplo de pantalla plegable y su comprobación en el emulador](../../scripts/folds/README.md).

## Cuando la app deja el primer plano

`active()` indica si la app está en primer plano, donde el usuario puede usarla. Léelo en un efecto para detener el trabajo y volver a empezarlo.

%%code 2%%

| Plataforma | `active()` es false cuando |
| --- | --- |
| iOS | otra app o la pantalla de inicio tapan la app, la pantalla se bloquea, o están abiertos el selector de apps o una hoja del sistema |
| Android | la actividad está en pausa: hay otra app o actividad delante, o la pantalla está apagada |
| macOS | hay otra app en primer plano |
| Windows | hay una ventana de otro programa en primer plano |
| Web | la página está en una pestaña que no se ve o en una ventana minimizada |

## El idioma del usuario

`locale()` es el primer idioma que el usuario eligió para el dispositivo o el navegador.

%%code 3%%

`locale().tag()` es el nombre completo, como `ko-KR` o `zh-Hant-TW`. `language()` es `ko` y `region()` es `Some("KR")`. Hasta que el host indique otro idioma, es inglés.

## Colores que siguen a la ventana

Los tokens de color sin calificar siguen a la ventana. `Theme::preference(state(|| None))` puede cambiar la apariencia de un grupo de controles que usan `theme.bind(ACCENT)`. Al quitar la preferencia, vuelven a seguir la apariencia del sistema. `Theme::fixed(appearance)` es útil para las vistas previas. Mira [tints](../../examples/counter/src/tints.rs) y [adaptive](../../examples/counter/src/adaptive.rs).

Los observadores nativos se inician la primera vez que se usan y se comparten con las filas incrustadas. Los hosts de comandos personalizados pueden aportar un `WindowSource` mediante `Connections::open_in` o `reconnect_in`. Un árbol desconectado conserva sus últimas medidas. Antes de recibir las primeras usa tamaño cero, modo claro y escala uno. Las señales del sistema que un host no puede observar mantienen su valor predeterminado.
