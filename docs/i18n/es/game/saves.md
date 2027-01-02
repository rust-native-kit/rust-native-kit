<!-- english: 43b4a4539559 -->
# Partidas guardadas

%%code 1%%

Cada archivo lleva una suma de verificación, y el anterior se guarda como copia de seguridad. Si se corta la luz a mitad de la escritura, `load` devuelve el más antiguo y lo indica en `source`.

`SaveWriter` escribe en otro hilo, así que una partida grande no retrasa ningún fotograma.

## Cambiar el formato más adelante

%%code 2%%

Pruébalo con un archivo de la versión que ya tienen los jugadores.

## Tiempo de ausencia

`Away` dice cuánto tiempo estuvo cerrado el juego, hasta un límite que tú pones, para una granja que crece o una tienda que gana dinero. Si alguien atrasó el reloj, da cero.

%%code 3%%
