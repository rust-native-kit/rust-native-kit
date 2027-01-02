<!-- english: ea08d587e29b -->
# Tu primera app

Vas a crear un contador y a modificarlo mientras funciona. Necesitas un proyecto como el del [inicio rápido](quick-start.md).

## Escribe una pantalla

`src/app.rs` contiene las pestañas de la app, y cada pantalla tiene su carpeta en `src/screens`. Sustituye el contenido de `src/screens/home/mod.rs` por esto:

%%code 1%%

Ejecuta `rnkit dev web` y pulsa los botones. Las pruebas del proyecto nuevo buscan la pantalla que acabas de sustituir, así que cámbialas o elimínalas cuando escribas las tuyas.

- `#[screen]` marca una función que devuelve una pantalla. Se ejecuta una sola vez, al abrir la pantalla.
- `state(|| 0)` crea un valor que pertenece a la pantalla. Puedes copiar `count` en todos los closures que necesites.
- `col!` y `row!` colocan sus elementos en columna y en fila.
- `text(move || ...)` lee `count`, así que cada pulsación actualiza solo esa etiqueta. Los botones ni se tocan.

## Cámbiala mientras funciona

Deja `rnkit dev` en marcha. Añade un tercer botón dentro de `row!` y guarda:

%%code 2%%

El botón aparece en la app abierta. Si el código no compila, sigues viendo la última pantalla que funcionaba, y el error aparece en la terminal. Corrígelo y vuelve a guardar.

## Reutiliza código

Lleva la fila a un componente y pásale el tamaño del incremento:

%%code 3%%

Úsalo en la pantalla con `stepper(count, 1)` y `stepper(count, 10)`. Los dos cambian el mismo número.

## Ejecútala en un teléfono

%%code 4%%

El mismo código usa ahora los controles de UIKit o de Android. Un iPhone real necesita el modo de desarrollador y un certificado de Apple Development. En [Ejecutar y editar una app](run.md) se explican los dispositivos en detalle.

## Siguientes pasos

- [Estado](../guide/state.md): comparte datos entre pantallas.
- [Navegación](../guide/navigation.md): añade pestañas y pantallas de detalle.
- [Pruebas](../testing.md): comprueba la app en todas las plataformas.
