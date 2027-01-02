<!-- english: 7118c683ecca -->
# Impresión e imágenes del portapapeles

El paquete `rnkit-output` muestra la ventana de impresión, pone imágenes en el portapapeles, las lee de ahí y hace una captura de la app, en iOS y Android. Para el texto del portapapeles está [`device::clipboard`](./device.md), del propio kit.

%%code 1%%

Los demás sistemas responden `OutputError::Unsupported`.

## Imprimir

%%code 2%%

`path` es un PDF del dispositivo. El usuario elige la impresora, las páginas y las copias en la ventana del sistema. En Android, desde ahí también se puede guardar el archivo.

Conserva el archivo hasta que `print` responda. Lo hace cuando la ventana se ha cerrado y ya nada lee el archivo. No indica si se llegó a imprimir, porque los sistemas no lo dicen.

## Imágenes en el portapapeles

%%code 3%%

`copy_picture` recibe un archivo PNG. El número indica cuántos píxeles tiene una unidad de pantalla. En iOS, otra app muestra una imagen con 2.0 a la mitad de sus píxeles, nítida.

`copied_picture` convierte en PNG lo que haya dejado ahí otra app. `own` indica que lo puso tu propia app, y así puedes pegar el original en lugar de su imagen. iOS pregunta al usuario antes de entregar una imagen de otra app. Android reduce las imágenes de más de 4096 píxeles por lado.

En Android, las demás apps leen una imagen copiada mediante un content provider que el paquete añade a la app. Solo entrega esa imagen.

## Una captura de la pantalla

`screen_picture().await` devuelve lo que muestra ahora la ventana de la app, sin las barras ni las ventanas del sistema que tenga encima. Un video o una vista protegida pueden salir en negro.
