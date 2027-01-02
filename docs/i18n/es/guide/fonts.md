<!-- english: 77bd63934e30 -->
# Fuentes

Las fuentes de la app, y la familia, la altura de línea y el espacio entre letras de un texto.

Enumera los archivos de fuente en `[package.metadata.rnkit.app]`, en el Cargo.toml de la app,
con rutas relativas a la raíz de la app.

%%code 1%%

Indica una fuente por su familia. El peso del texto determina el archivo.

%%code 2%%

La compilación lee la familia y el peso de cada archivo y los muestra:

%%code 3%%

Usa la familia que aparece en esa línea. Es la familia tipográfica de la fuente, la misma para
sus archivos más finos y más gruesos. El nombre del archivo no importa.

Una familia que la app no enumera es una fuente del sistema, como `Georgia`. Si la familia no
está en ninguno de los dos sitios, el texto usa la fuente de la plataforma.

## Altura de línea y espacio entre letras

%%code 4%%

Las dos van en puntos y funcionan con cualquier fuente, también sin `.font(...)`. Un espacio
entre letras negativo las acerca.

## Líneas debajo y a través

`.underline()` traza una línea bajo las letras y `.strikethrough()`, una a través de ellas. Un
lector de pantalla no menciona ninguna. Si tachar un texto significa que ya no está, dilo en
las palabras que lo rodean.

## Reglas para los archivos

- Archivos TrueType y OpenType con una sola fuente: `.ttf` y `.otf`. Se rechazan las
  colecciones (`.ttc`) y las fuentes web (`.woff2`).
- Rutas dentro de `assets/`. Cada archivo ocupa como máximo 32 MiB.
- Un archivo por cada peso e inclinación de una familia. La compilación rechaza un segundo
  archivo con la misma familia, peso e inclinación.
- Si a la familia le falta el peso de un texto, se usa el más cercano.

## Dónde las pone la compilación

RNKit copia los archivos en `rnkit-fonts/` con nombres que indican la familia y el peso.

| Plataforma | Cómo encuentra la app una fuente |
| --- | --- |
| iOS | `UIAppFonts` en el Info.plist |
| macOS | `ATSApplicationFontsPath` en el Info.plist |
| Android | `assets/rnkit-fonts/` |
| Windows | `rnkit-fonts/` junto al programa |
| Web | `rnkit-fonts.css` con un `@font-face` por archivo |

No escribas `UIAppFonts` ni `ATSApplicationFontsPath` en la tabla plist de Cargo.toml. De eso
se encarga la compilación.

En la web, sirve `rnkit-fonts/` y `rnkit-fonts.css` con el resto del sitio. El texto se muestra
con la fuente de reserva hasta que llega su archivo.

## Fuentes dentro de un paquete

Un paquete de biblioteca enumera sus fuentes en `[package.metadata.rnkit]`. Las reciben todas
las apps que dependen de él.

%%code 5%%

Su código y el de la app indican la familia de la misma manera.

## Licencias

Un archivo de fuente dentro de una app es una copia que distribuyes. Comprueba que la licencia
de la fuente permita incrustarla en una aplicación.
