<!-- english: 66a9e9a6812d -->
# Bindings de Android

El SDK de Android, AndroidX y Material, listos para llamar desde Rust.

`tools/rnkit-codegen` genera `platforms/android/rnkit-android-sdk` a partir de `android.jar`. La base combinada de las API 37.0 y 36 enlaza 99 485 de 99 559 declaraciones. Las otras 74 son miembros protegidos de clases finales, a los que no llega ninguna clase. [`api.tsv`](../../platforms/android/rnkit-android-sdk/api.tsv) enumera cada declaración con su nombre en Rust, o el motivo por el que no lo tiene, y fija esos nombres para versiones posteriores del SDK. También marca las 2319 declaraciones que solo alcanza una subclase: los miembros protegidos y los constructores de clases abstractas.

Usa la columna `since` con `rnkit_android_sdk::with_api(env, 30, || manager.get_current_window_metrics())`. Comprueba `SDK_INT` antes de entrar en el closure y devuelve `UnsupportedApi { required, actual }` en dispositivos más antiguos. Deja la búsqueda y la construcción de clases dentro del closure. Los permisos, las funciones opcionales y las extensiones del SDK se comprueban aparte. Las llamadas directas al SDK siguen dando por hecho que el miembro existe.

Con la feature `android-os`, `api_version(env)` lee una sola vez las versiones mayor y menor del SDK. Por debajo de 36 devuelve la versión mayor y cero. Usa `with_api_range(env, (36, 1).., || ...)` para las API añadidas en 36.1. Cuando el SDK registra que algo se eliminó, la columna `removed` de la tabla da un límite superior exclusivo. Por ejemplo, los bindings antiguos de FingerprintManager se conservan para `(23, 0)..(37, 0)`. La tabla recoge declaraciones de los dos JAR, y un dispositivo puede admitir solo una parte.

Los listeners de interfaz locales que se instalan en las fábricas de controles de Android o en closures de configuración pertenecen a esa vista. Se revocan al quitar el control o desconectar la Activity. Un listener desconectado devuelve el valor predeterminado de Java para su tipo de retorno. Los proxies compartidos, el trabajo fuera de esos closures y la pantalla lógica tienen su propia vida. `Subclass::state` devuelve ahora una guarda que se desreferencia al valor. Para comprobar la identidad, toma prestado `&*guard`. Las implementaciones de argumentos de JNI tienen que cumplir el contrato inseguro de `Arg`. Las referencias locales temporales no pueden salir de su marco de JNI.


- Cada paquete de Java con funciones es una feature de Cargo. Son 297, así que el crate queda por debajo de las 300 que acepta crates.io. Los tipos se compilan siempre; los miembros, con su feature. Los tres paquetes que solo tienen constantes, `android.telephony.ims.stub`, `dalvik.annotation.optimization` y `javax.xml`, no tienen feature, y sus constantes se compilan siempre.
- Una referencia es el handle de JNI: `&TextView` no tiene envoltorio ni recuento de referencias. Usa `global()` para conservar una más allá de la llamada nativa actual.
- Los retornos `@NonNull` son `&T`, y los demás, `Option<&T>`. Las excepciones declaradas son un `Result`. Las otras se propagan hasta la frontera y se vuelven a lanzar en Java. `catch` detiene una antes.
- Cada una de las 1099 interfaces tiene un trait `_Impl` con `implement` e `implement_local`. Las 477 que tienen un solo método abstracto también aceptan un closure mediante `from_fn` y `from_fn_local`. Las llamadas pasan por una pequeña clase incrustada y `java.lang.reflect.Proxy`, así que una app no escribe nada en Java.
- Con la feature `extend`, Rust puede extender cualquiera de las 2114 clases que no son finales y tienen constructor. El binding escribe la clase cuando la app la pide, como archivo dex en Android y como archivo class en una VM de escritorio, y Java la carga desde la memoria. Tampoco para esto la app escribe Java.

%%code 1%%

- `class` tiene una función por cada método que puede redefinir una subclase, 20 521 en total, cada una escrita para la primera clase que declara el método. El cuerpo recibe el valor de Rust, el objeto y los argumentos. `this.above()` es el `super` de Java, y `this.protected()` tiene los miembros protegidos. Los constructores de la clase superior conservan su nombre y reciben el valor de Rust como un argumento más.
- Un cuerpo no captura nada, porque Java llama a una función normal. Lo que necesita está en el valor de Rust. Un cuerpo que captura no compila.
- Java descarta el valor de Rust después de recoger el objeto. `extend` acepta un valor que pueda usar cualquier hilo. `extend_local` mantiene el valor en el hilo que creó el objeto.
- No se puede dar cuerpo a un método que una subclase haya declarado final: es un error de tipos, no un error en el dispositivo.
- La clase puede tener interfaces que no tiene la superior. `class.implement::<Checkable>()` da las funciones para los métodos de `android.widget.Checkable`. Así, una lista puede marcar una fila escrita en Rust, y un adaptador escrito en Rust es `Filterable`.
- Al definir la clase se rechaza, con su nombre, cualquier método sin cuerpo: un método abstracto de una clase superior, o uno de una interfaz añadida que no tenga cuerpo predeterminado. El generador saca esos métodos de la API pública, y el dispositivo indica si alguna clase superior ya responde a uno.

%%code 2%%

Android crea por su cuenta los componentes del manifiesto a partir de un nombre: una Activity, un servicio, un receiver, un provider. Una clase que Rust escribe mientras la app se ejecuta no tiene un nombre que Android pueda cargar, así que se le indica a Android que pregunte. El manifiesto señala como fábrica de componentes la única clase de Java de este repositorio, y esa clase carga la biblioteca de Rust y le pregunta primero.

%%code 3%%

%%code 4%%

- `rust_native::android::activity` es la Activity de una pantalla del kit. Conserva el estado de la pantalla cuando Android reemplaza la Activity, como al girar.
- [`Components.java`](../../platforms/android/rnkit-android-sdk/java/dev/rnkit/Components.java) es igual en todas las apps. Añade su carpeta a las fuentes de Java del host. Un nombre que Rust no enumera sigue siendo una clase de la app, así que en un mismo manifiesto pueden convivir componentes de Kotlin y de Rust.
- Android tiene la fábrica desde la API 28. En las API 26 y 27 no se inician los nombres a los que solo responde Rust.
- Una vista indicada en un archivo de layout y el objeto `Application` siguen creándose a partir de clases de la app.

%%code 5%%

El tercer comando ejecuta los bindings de `java.*` en una VM de Java de la máquina que compila, con `-Xcheck:jni`, incluidas las clases que extiende Rust y la macro `components!`. Sin un JDK, las pruebas lo indican y pasan. El último comando vuelve a generar el crate y lo compara con el del repositorio. Generarlo dos veces da los mismos bytes, y los nombres son los mismos aunque no exista la tabla de una ejecución anterior.

## AndroidX y Material

El crate opcional [rnkit-android-libraries](../../platforms/android/rnkit-android-libraries) usa los mismos handles de JNI que la plataforma. Activa la feature de Cargo del paquete al que llamas, como `androidx-core-graphics` o `com-google-android-material-color`. El host de Android tiene que incluir el AAR correspondiente. El contador de depuración usa `androidx.core:core:1.18.0` y `com.google.android.material:material:1.13.0` para comparar las llamadas generadas de Rust con las de Kotlin. Su manifiesto de depuración elige la fábrica de componentes de RNKit. Los dos APK incluyen AndroidX RecyclerView 1.3.2 para el ejemplo del historial. Las comprobaciones opcionales de Material solo se ejecutan en el APK de depuración.

El generador lee cada `classes.jar` anidado, comprueba la versión incrustada del artefacto, descarta los propietarios sintéticos y restringidos, visita las clases contenedoras y registra los niveles de `@RequiresApi`. Las reglas de visibilidad fijadas también excluyen las declaraciones de Java ocultas y los puntos de entrada internos de Kotlin que hay en estas dos versiones. Antes de actualizar cualquiera de las dos dependencias, revisa esas reglas con los nuevos archivos de código fuente. [LibraryVisibility.java](../../tools/rnkit-codegen/scripts/LibraryVisibility.java) enumera las declaraciones de Java marcadas con `@hide` sin ejecutar la biblioteca.

La [tabla de bibliotecas](../../platforms/android/rnkit-android-libraries/api.tsv) contiene 615 tipos (341 de Core y 274 de Material), 7129 miembros que se pueden llamar o que son solo para subclases, 107 implementaciones de interfaces y 198 clases con subclases de Rust. Las 83 features de paquetes se activan por separado. Usa `androidx-core` o `material` para un grupo entero, y `extend` junto con el paquete propietario para redefinir un método. Un host JNI independiente tiene que llamar a `activity.register_class_loader()` antes del primer callback. La actividad del kit instala su cargador por ti.

- Una clase concreta cuya base se conoce solo en parte expone únicamente las redefiniciones que declara ella misma. Las 55 filas marcadas `declared` siguen esta regla. Las bases abstractas con contratos incompletos y las firmas con clases ocultas no están disponibles. Mira el motivo en cada fila sin resolver. Con esta API no se pueden crear subclases de una clase final ni de una sin constructor accesible.
- La [jerarquía de dependencias resuelta](../../tools/rnkit-codegen/src/android/libraries/references.tsv) aporta 62 tipos de referencia. Conserva conversiones como la de MaterialButton a Button y a View. No añade bindings de métodos de terceros.
- El host de Android de depuración compara el [inventario de la ABI](../../platforms/android/rnkit-android-libraries/abi.tsv) con las clases instaladas en el APK. En los emuladores de teléfono con API 36 y de tableta con 36.1, la prueba resolvió los 7129 descriptores de miembros y comprobó 829 relaciones de asignación. Otras pruebas de ejecución cubren la dirección del texto, los colores, un botón Material con una redefinición en Rust, el callback de un deslizador con tipo borrado y conversión comprobada, y un pool de AndroidX con una llamada a su superclase. El inventario no está en el APK de release.
- Al actualizar las dependencias del host, vuelve a generar la instantánea de referencia con el classpath real de Gradle en tiempo de ejecución. Revisa las diferencias antes de reemplazar el archivo del repositorio. El archivo de classpath contiene rutas locales y está en `target`.

%%code 6%%

%%code 7%%

## Una pantalla en otra app

`rust_native::android::open(root, 0, view)` pone una pantalla del kit en un `FrameLayout` de una app que no está hecha con él, como una de Expo o de Kotlin. Devuelve una clave. Pasa el botón Atrás a `system_back(env, key)`, que indica si la pantalla tenía algo a lo que volver, y llama a `close(env, key)` cuando desaparezca la vista.

Copia también los archivos de Kotlin que el kit añade a sus propias apps. Elegir un archivo o pedir un permiso necesita una respuesta de la Activity, que aquí pertenece a la otra app. El kit añade entonces `dev.rnkit.RnkitResults`, un fragmento sin vista, y recibe ahí la respuesta. La Activity no necesita código para eso.

Un paquete lee datos del sistema con `rust_native::android::with_context(|context| ...)`. Responde `None` antes de que se abra la primera pantalla y en cualquier hilo que no sea el de la interfaz.

## Dependencias nativas y almacenamiento

`rnkit check` y `rnkit build` configuran, para cada ABI de Android, el compilador de C, el de C++, el
archivador y el ranlib del NDK elegido. Los mismos ajustes se aplican a una compilación nativa durante
`rnkit dev`. Si defines tus propias herramientas, se respetan. Un `cargo check` normal, fuera de la CLI,
usa el entorno que le des. Consulta la [guía del NDK de Android para otros sistemas de compilación](https://developer.android.com/ndk/guides/other_build_systems).

El host de Android aporta el contexto de la aplicación y empaqueta automáticamente la extensión
`RnkitSecrets.kt`. Usa el [almacenamiento del dispositivo](../guide/device.md#native-storage) desde el
código Rust común.

En instalaciones existentes con una clave de base de datos antigua, activa la migración solo si la app
anterior usaba AES-GCM de Android Keystore con una etiqueta de 128 bits, y guardaba en SharedPreferences
el texto cifrado y el IV por separado y en Base64.

%%code 8%%

`store.database_key(slot, true)` importa el valor solo cuando la base de datos existente no tiene clave en
el almacén nuevo. Si la clave antigua falta o no se puede leer, devuelve un error. La preferencia original
queda intacta. Las bases de datos nuevas, las llamadas normales a `get` y `set` y los demás sistemas
operativos ignoran esta opción.
