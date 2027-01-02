<!-- english: 62cf0fdf916c -->
# Traducciones

Muestra la app en el idioma de cada usuario. Activa la feature en `Cargo.toml`:

%%code 1%%

Pon en `locales` un archivo por idioma:

%%code 2%%

%%code 3%%

Cada entrada se convierte en una función:

%%code 4%%

- Llama a `words()` en la pantalla y a las entradas en closures. Así el texto cambia con el idioma.
- Una entrada desconocida o un argumento que falta no compilan. Tampoco un archivo de idioma con una entrada, o un nombre entre llaves, que no exista en el idioma base.
- El idioma base suple los textos que faltan. Es `en`, o el que indiques: `translations!("locales", base = "ko")`.
- Una tabla con `other` es un plural. Sus formas son `zero`, `one`, `two`, `few`, `many` y `other`, y `count` elige una según las reglas del idioma.
- Los nombres de los argumentos van en orden alfabético, después de `count`. Para escribir llaves, usa <span v-pre>`{{`</span> y <span v-pre>`}}`</span>.
- `pt-BR` usa `pt-BR.toml`, después `pt.toml`, después otra región del portugués y, por último, el idioma base.

## Dejar que el usuario elija

%%code 5%%

La app recuerda la elección. Una segunda ventana que ya esté abierta la adopta en el siguiente inicio.

Con `languages` en `Cargo.toml`, los ajustes de iOS y de Android 13 y posteriores ofrecen elegir un idioma solo para esta app. La app sigue esa elección por sí sola.
