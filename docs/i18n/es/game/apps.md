<!-- english: 75145d672acf -->
# Un juego dentro de una app

Un juego puede ser una vista más de una app de [Rust Native Kit](/), entre botones y listas normales.

%%code 1%%

`--dry-run` muestra antes los cambios. Tus pantallas no se tocan.

%%code 2%%

- El juego empieza cuando aparece la vista y termina cuando desaparece.
- Se detiene mientras la app está en segundo plano, y continúa donde estaba.
- `try_game_view` es para una escena que puede no cargarse. En ese caso, muestra un mensaje.
- Una vista puede dibujar todo el tiempo, solo cuando algo cambia, o nunca. Un juego de mesa que espera una jugada no debería calentar el teléfono.

En iPhone, Android, macOS y Windows, la GPU dibuja la vista directamente, sin navegador.
