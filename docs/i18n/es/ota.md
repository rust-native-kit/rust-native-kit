<!-- english: 1396217d5fab -->
# Actualizaciones OTA

Corrige una app publicada sin pasar por una nueva compilación de tienda. Las actualizaciones OTA (over-the-air) se descargan en segundo plano y la app las usa desde el siguiente inicio.

Están desactivadas hasta que las actives. Son experimentales, así que antes de publicarlas prueba en cada plataforma una actualización completa y otra que falle.

Guarda el `Cargo.lock` de la compilación de tienda junto con su código fuente. Las versiones originales
hasta la 0.1.3 usaban el formato de pantalla 4. Las 0.1.4 y 0.1.5 salieron con el formato 5. Las 0.1.6 y
0.1.7, con el formato 6, para los cajones, las hojas configuradas y las fuentes en los editores. Las 0.2 y
0.3 usan el formato 7, para los límites nativos, las curvas de animación, la superposición del teclado y los
tiradores flotantes de las hojas. Publica una
[nueva compilación de tienda](./start/upgrade#store-builds-and-ota) antes de enviar actualizaciones de
formato 7: un host de formato 6 las rechaza. Con una compilación más antigua, restaura su lockfile antes de
empaquetar una corrección. Si se vuelven a resolver las dependencias, se puede elegir un puente más nuevo
aunque la app indique un kit más antiguo. Compara el formato real con el registro de la compilación de tienda.

## Qué puede cambiar una actualización

| En una actualización | En una nueva compilación de tienda |
| --- | --- |
| Pantallas, textos, colores y disposición | Imágenes y otros archivos empaquetados |
| Los manejadores y el resto de tu código Rust | Permisos, entitlements y el proyecto nativo |
| La navegación entre pantallas | Código y paquetes nativos, y una versión nueva del kit |

Una función marcada con [`#[api]`](/guide/api-functions) pertenece a la compilación de tienda. Una actualización puede llamar a las que tiene la app, y la app rechaza una actualización que necesite una que no tiene o que ha cambiado.

Una actualización también puede cambiar la disposición, las entradas y los manejadores de eventos de una
[vista de plataforma registrada](/native/#hot-reload-for-a-platform-view). `rnkit ota pack` enumera las
fábricas `#[native_view]` necesarias con sus versiones, y puede
[compararlas con una compilación de tienda](#check-a-store-build). Antes de mostrar la primera pantalla, la
app comprueba todas las fábricas importadas, incluidas las que se usan en pantallas posteriores. Añadir o
cambiar una fábrica nativa exige una nueva compilación de tienda.

Las actualizaciones funcionan en iOS, Android, macOS y Windows. Un sitio web no las necesita: basta con volver a publicarlo.

La app de la tienda se ejecuta como código máquina. Una app actualizada ejecuta las pantallas nuevas en un intérprete, que es más lento para los cálculos pesados. Incluye la misma corrección en tu siguiente compilación de tienda.

Respeta las reglas de cada tienda. Tanto Apple como Google limitan lo que puede cambiar una app después de la revisión.

## Cómo funciona

1. Compilas y firmas la actualización en tu máquina con `rnkit ota pack`.
2. Pones los archivos en tu propio servidor HTTPS. RNKit no gestiona ningún servicio.
3. Después de un inicio, la app pregunta a tu servidor si hay una versión más nueva, comprueba su firma y la guarda.
4. El siguiente inicio la usa. Una actualización nueva está a prueba hasta que lleva diez segundos en marcha. Si la app falla en ese tiempo, vuelve a la última actualización que funcionó o a la versión de la tienda.

Superada la prueba, la actualización se queda. Cerrar la app antes de tiempo no la elimina.

Con un porcentaje de despliegue puedes enviar primero una actualización a una parte de tus usuarios.

## Activar las actualizaciones en una versión nativa

Añade las siguientes tablas al Cargo.toml de la app. Usa la identidad de tu app y, para la raíz sin conexión,
los 64 caracteres hexadecimales que muestra `rnkit ota public`. Incluye solo las plataformas activadas en esta
app. Cada URL indica un directorio de tu propio servidor HTTPS, que tiene que servir `latest.json` y
`patches/` directamente, sin redirecciones, credenciales ni cadena de consulta.

%%code 1%%

Ejecuta `rnkit doctor --target ios` para comprobar la configuración y `rnkit build ios` para compilar esa
versión. La compilación activa el intérprete y el cliente de actualizaciones solo en las plataformas de
release configuradas. Si hace falta, Android recibe el permiso INTERNET en el manifiesto generado. Las
sesiones de desarrollo usan el transporte local de su VM. Los despliegues web usan los recursos normales de
su sitio. Si omites las tablas de OTA, las comprobaciones automáticas siguen desactivadas.

El host nativo abre su almacén privado sin conexión. Después de montar la raíz, programa un callback de la
interfaz para 32 ms más tarde. Es una aproximación a la primera presentación; no puede verificar que se haya
mostrado un fotograma físico. Un parche nuevo tiene que funcionar bien durante los diez segundos siguientes a
ese callback. Eso lo confirma, y un parche confirmado no vuelve a estar a prueba. Salir antes de la
confirmación se ve igual que un fallo, también si se cierra rápido de forma normal, así que el siguiente
inicio prueba el parche una vez más. Una segunda salida antes de confirmar lo rechaza. Si falla una entrada en
la VM, se monta de inmediato la raíz empaquetada y se retira la versión que falló, aunque ya estuviera
confirmada. El siguiente inicio puede usar el parche confirmado anterior. Volver atrás no deshace los cambios
en la base de datos de la aplicación.

Después del arranque nativo, o de una confirmación correcta, un worker consulta el feed una vez. Cada
instalación conserva un grupo aleatorio de 0 a 99. Un despliegue de 20 incluye los valores de 0 a 19. Con cero
se pausan las descargas nuevas, y las versiones ya preparadas o activas siguen donde están. Publica el
artefacto firmado antes que su índice. Para reemplazar una versión defectuosa, publica una con un número de
código mayor. Guarda las semillas de firma fuera de la app y del feed.

## Comprobar una compilación de tienda

Una versión nativa con OTA activado, compilada con `rnkit build`, escribe un registro local de las funciones
y las vistas de plataforma que tiene registradas la app. En una compilación para dispositivo iOS con la
versión de código 100, el archivo es `target/rnkit/ota/hosts/ios/100.json`. Una compilación para el simulador
de iOS no toca este archivo. En Android, el registro contiene solo lo que está en todas las ABI configuradas.

**Archiva el JSON junto con el binario que envías a la tienda.** Al limpiar el proyecto se borra la copia
local, y una nueva compilación de la misma plataforma y versión de código puede reemplazarla. El archivo
contiene la clave raíz pública y las claves de registro completas. Guárdalo en un almacenamiento de
compilaciones de confianza, fuera del feed.

`rnkit ota pack` busca automáticamente el registro que corresponde a la plataforma y al `code_version`
incluido en Cargo.toml. Comprueba la actualización compilada antes de leer la semilla de firma o crear el
directorio de la versión. `rnkit ota verify` autentica el parche y compara sus importaciones con el mismo
registro. Se comprueban el ID de la app, la raíz pública, la plataforma, la API del host, la versión de
código, las versiones del puente y del bytecode, y todas las claves `#[api]` y `#[native_view]` importadas.
Eso incluye el código Rust compartido que cubre [la clave del paquete](/guide/api-functions#updates-over-the-air).
El registro puede contener otras funciones a las que la actualización nunca llama.

Para comprobar en CI versiones archivadas, pasa `--store-build` a los dos comandos. Las rutas explícitas
reemplazan la búsqueda automática. Repite la opción por cada compilación que deba aceptar la actualización.
Con los archivos de firma del [ejemplo local](#make-a-local-release-candidate), ejecuta

%%code 2%%

Si falta un archivo explícito, el registro no se puede leer o la compilación no es compatible, el comando
falla. Si no hay registro automático ni ruta explícita, la CLI avisa y continúa con las comprobaciones de
firma y verificación habituales, para dar soporte a SDK antiguos y hosts personalizados. Que la firma sea
correcta no confirma por sí solo qué funciones nativas tiene una app instalada. La app sigue comprobando la
actualización en el dispositivo.

## Crear una versión candidata local

Guarda dos semillas Ed25519 distintas fuera del árbol de la aplicación. Cada archivo contiene exactamente 32
bytes aleatorios. En Unix, da acceso solo al propietario. Mantén sin conexión la semilla raíz. Entre el entorno
de la autoridad y el de publicación, intercambia solo las claves públicas y el certificado. Los siguientes
comandos muestran el proceso completo para una prueba local. Pon en `ROOT_FILE` y `SIGNER_FILE` las rutas de
cada semilla, y usa un directorio de salida nuevo.

%%code 3%%

Mantén fijada en el binario nativo la clave pública raíz. Para rotar claves, aumenta la época del firmante. Usa
versiones de código crecientes en las versiones nativas y en los parches. El número de API del host representa
las funciones nativas que necesita el guest. Cambiar el código nativo, los entitlements, los recursos o la API
del host exige una nueva compilación nativa.

Con los metadatos configurados, `pack` y `verify` leen de Cargo.toml el ID de la app, la API del host y la raíz
pública, y rechazan los valores que los contradigan. La verificación usa por defecto la versión empaquetada.
Para verificar otra instalación, indica su versión con `--installed`.

## Ciclo de vida en un host personalizado

Los hosts generados se encargan de estos pasos automáticamente. En un host personalizado, conecta tú el mismo
comportamiento.


1. Añade `rnkit-ota` con la feature `host` al crate del host nativo. Añade `https` para el cliente bloqueante
   opcional. Deja las herramientas de firma fuera del host.
2. Construye `Host` con el ID de la app, la plataforma, la API del host, la versión de código empaquetada y la
   clave pública raíz fijada, de 32 bytes. Llama a `Store::open` con un directorio persistente, privado y
   dedicado para cada aplicación y plataforma. El almacén gestiona sus propios archivos y borra los parches
   numerados que ya no sirven.
3. En el hilo de la interfaz, llama a `Store::activate()` una vez antes de montar la primera raíz. Conserva el
   `Launch` que devuelve mientras viva la raíz. Monta la app incluida como siempre. Si no se puede abrir el
   almacén, continúa con la raíz empaquetada. Si un parche no logra arrancar, se puede recurrir a una imagen
   confirmada antes o a la app incluida.
4. Llama a `Launch::first_frame_presented()` después del primer fotograma visible. En el mismo hilo, llama a
   `Launch::confirm()` tras diez segundos sin problemas. Solo lo necesita un parche nuevo:
   `Launch::on_trial()` lo indica, y `confirm()` no hace nada con un parche confirmado en un inicio anterior. Si
   el proceso termina antes de la confirmación, el siguiente inicio prueba el parche una vez más. La segunda
   salida de este tipo lo rechaza.
5. Si falla un evento incrustado, usa `Launch::reject_failed()` para guardar el fallo aunque la actualización ya
   estuviera confirmada. Aplica los comandos del renderer de reserva antes de aceptar más entradas.
6. Después del arranque, ejecuta `store.check_https(base_url, bucket)` en un worker, o usa `check_with` para
   aportar tu propio descargador. Usa un grupo de instalación estable de 0 a 99. El cliente comprueba el índice
   firmado, el despliegue, la plataforma, la versión y el formato antes de descargar un artefacto de tamaño
   limitado. El almacén vuelve a comprobar al inicio la firma y el resumen de la imagen. La caducidad se aplica a
   las descargas nuevas, así que una instalación existente puede arrancar sin conexión.

Usa solo código de aplicación de confianza. La vía de actualización comparte con la VM la ABI del guest y sus
limitaciones. Cada versión se tiene que probar en su plataforma nativa real. Por defecto no hay configurado
ningún servicio de distribución ni ningún despliegue.

Para probar una candidata en el renderer de prueba del SDK, usa un proyecto de prueba de iOS con la versión de
código 101, la API de host 1 y el despliegue activado. Ejecútalo desde la copia del SDK, con el directorio
absoluto de la candidata y su clave pública.

%%code 4%%


Con OpenSSL en el PATH, ejecuta las pruebas HTTPS locales con un certificado temporal. No cambian los certificados
de confianza del sistema. En el renderer de prueba, cubren un periodo de prueba completo de diez segundos, una descarga
truncada, el fallo de un evento y un nuevo inicio sin conexión de la última pantalla confirmada.

%%code 5%%
