<!-- english: 6c07e18700e8 -->
# Informes de fallos

Averigua qué falló en una app que la gente ya está usando. Añade `"crash"` a las features de `rust-native-kit`.

%%code 1%%

`send_report` es tu propia [función de API](api-functions.md). Nada sale del dispositivo por sí solo, y los informes se quedan en él hasta que llamas a `forget`. Se guardan los 20 más recientes.

| | Panic en Rust | Fallo fuera de Rust | La app no responde |
| --- | --- | --- | --- |
| iOS, macOS | sí | sí, desde MetricKit | sí |
| Android | sí | sí, desde Android 11 | sí, desde Android 11 |
| Windows | sí | no | no |
| Web | sí | errores de scripts | no |

- `kind` es `Panic`, `Native`, `Hang` o `Script`. También se informa de un panic al que la app sobrevivió, como el de una tarea fallida.
- El sistema comunica un fallo nativo solo en un arranque posterior, y el informe de Apple puede tardar un momento más. Vuelve a consultar `pending` más tarde o en el siguiente arranque.
- En Android, un panic que cerró la app puede llegar dos veces: una desde Rust y otra desde el sistema.
- El mensaje de un panic puede contener lo que tu app haya puesto en él. Revisa tus propios panics antes de enviar datos personales a un servidor, y declara los datos de fallos en la información de privacidad de las tiendas.

## Leer una traza

Una app publicada no contiene nombres. Cada línea da el archivo y la dirección dentro de él:

%%code 2%%

Busca la dirección en los símbolos de esa misma compilación. En los sistemas de Apple usa `atos -o App.app.dSYM/Contents/Resources/DWARF/App -arch arm64 -offset 0x1a2b3c`, y en Android, `llvm-symbolizer --obj=<unstripped library> 0x1a2b3c`.
