<!-- english: 55d0dbc25fd8 -->
# Bindings de Apple

AppKit, UIKit y el resto de los SDK de macOS e iOS.

En macOS e iOS, los bindings son los crates de frameworks de [objc2](https://docs.rs/objc2), uno por framework, y junto a ellos `rnkit-apple-sdk` para lo que les falta. Ese crate lo escribe `tools/rnkit-codegen`. clang lee las cabeceras de todos los frameworks, igual que para la documentación de Apple; la herramienta busca cada declaración en el código de los crates y escribe un binding para cada una que no esté. [`api-macos.tsv`](../../platforms/apple/api-macos.tsv) y [`api-ios.tsv`](../../platforms/apple/api-ios.tsv) enumeran todas las declaraciones con la ruta de Rust que llega a ellas y las features de Cargo que necesita esa ruta, o con el motivo por el que no hay ninguna.

| SDK 27.2 | Frameworks | Con cabeceras | Con un crate | Declaraciones | Directamente con objc2 | Con `rnkit-apple-sdk` | Con una ruta de Rust |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| macOS | 332 | 230 | 159 | 205 859 | 112 717 | 85 780 | 198 497 (96.4%) |
| iOS | 314 | 205 | 144 | 127 502 | 84 386 | 40 598 | 124 984 (98.0%) |

Algunos selectores tienen en objc2 un método que exige un valor aunque el SDK permita de forma explícita un resultado nil. En cada plataforma, el generador dirige 20 declaraciones a métodos de extensión distintos que terminan en `_nullable`. Por ejemplo, importa `rnkit_apple_sdk::Photos::PHAssetExt` y usa `asset.addedDate_nullable()` dentro de un bloque unsafe en iOS o macOS 26 y posteriores. Un recurso vacío devuelve `None`. El método inherente original sigue existiendo en el tipo de objc2; con un nombre distinto se evita que Rust lo elija primero. Las firmas ambiguas del SDK, las entradas opcionales y los punteros sin procesar necesitan una revisión aparte. El inventario de firmas mantiene visible la discrepancia original.

GameKit puede reenviar un getter aunque su selector no esté en la tabla de métodos de la clase. En diez getters conocidos que pueden devolver nil, la compilación de depuración comprueba la respuesta y la firma de la instancia antes de usar `performSelector:` si la búsqueda falla. Solo valen los getters sin argumentos que devuelven un objeto sin ceder su propiedad. Las compilaciones de release envían el getter directamente. Las [pruebas de muestra del SDK](../../platforms/apple/rnkit-apple/tests/sdk.rs) escriben y leen el identificador de un `GKAchievement` sin conexión. El inventario del runtime sigue informando de cada entrada que falta en la tabla, también de los getters cuyo comportamiento solo se puede comprobar con una instancia.

%%code 1%%

- Una declaración es una clase, un protocolo, un método, una propiedad y su setter, un enum y cada caso, un struct y cada campo, una función, una constante o una macro que las cabeceras ofrecen a Objective-C y C. Los crates son objc2 0.6.5 y sus 180 crates de frameworks en la versión 0.3.2.
- Todas las clases, protocolos y enums de los dos SDK tienen una ruta de Rust: 5196 clases, 1050 protocolos y 3057 enums en macOS, y 5480, 1141 y 2885 en iOS. Los frameworks con los que dibuja el kit están casi completos: 14 125 de 14 153 declaraciones de AppKit, 12 220 de 12 269 de UIKit y 7605 de 7904 de Foundation en macOS.
- Cada framework es un módulo de `rnkit-apple-sdk` con una feature de Cargo de su mismo nombre. Son 193, y `all` las activa todas. Cada feature compila por separado y trae los crates de objc2 que menciona el módulo. `rust_native::macos::sdk` y `rust_native::ios::sdk` son ese crate, y una app depende de él para las features que quiera.
- Un tipo que ya tiene un crate de objc2 sigue siendo el de ese crate. Lo que le falta a una clase está en un trait, como `NSViewExt` para `NSView`, y sus métodos aparecen al importar el trait. Lo que le falta a un protocolo está en un trait que tienen todos los tipos con ese protocolo, como `MTLDeviceExt` para `MTLDevice`. Hay 405 traits para clases y 94 para protocolos. Un framework sin crate es un módulo con sus propios tipos: Matter tiene 26 305 declaraciones, y 26 294 están enlazadas.
- Todos los métodos y funciones son `unsafe`, porque las cabeceras no dicen qué necesita una llamada para ser correcta. Un método devuelve un objeto como `Retained`; una función de C, como puntero, porque su cabecera no aclara de quién es.
- Una macro que representa un número o un texto es una constante con el tipo que le da C: 11 534 en macOS y 1611 en iOS, entre ellas las constantes de OpenGL, OpenCL e IOKit. Los crates tienen 2306 y 939 más. clang calcula cada valor, para arm64. Un texto de C es un `&CStr`. `@".."` y `CFSTR("..")` crean un objeto, y eso no puede ser una constante de Rust, así que la constante es el texto (`&str`). En el caso de un UUID que una macro pide a CoreFoundation, son los 16 bytes. Se omiten las macros que representan su archivo o su línea.
- Una función o una variable se enlaza cuando la ofrece una biblioteca del SDK. En macOS hay 729 funciones que están en una cabecera pero en ninguna biblioteca, y no tienen binding.
- Al simulador de iOS le faltan 29 frameworks del SDK. Los 6 módulos que los necesitan, entre ellos MetalFX y ScreenCaptureKit, se excluyen al compilar para el simulador, así que `all` también enlaza ahí.
- Sin enlazar quedan 7362 declaraciones en macOS y 2518 en iOS. Los grupos más grandes son las macros que aceptan argumentos (1753 y 395) o que representan un tipo, una marca para el compilador o código (1165 y 675), las funciones y los métodos con un vector del procesador (732 y 474), las funciones que define la propia cabecera (537 y 419) y los campos que son unos bits de un número (705 y 10). Cada fila indica cuál es su caso.
- Las tablas de Clang conservan una fila por cada módulo sin cabeceras. El [catálogo del SDK de Swift](../swift.md) cubre aparte las declaraciones de Swift de los frameworks mixtos, los frameworks de Swift y los overlays del SDK.
- La biblioteca de C, el runtime de Objective-C y libdispatch están fuera de los frameworks, en `usr/include`, y fuera de la tabla. Los structs de ahí que usan los frameworks están en el módulo `c`.

%%code 2%%

El primer comando escribe un paquete que depende de todos los crates de frameworks, y el segundo descarga su código en `target`, aparte del registro de la máquina. El tercero necesita Xcode y tarda unos tres minutos: escribe el crate y las dos tablas. Si una cabecera no compila por sí sola, se omite y se indica en la tabla. Hay dos frameworks de macOS que no se leen: DriverKit, que es C++, y Kernel. El cuarto comando vuelve a escribirlo todo en otro sitio y compara cada byte con el repositorio.

Pon en `SIMULATOR_UDID` el identificador de un simulador de iOS arrancado. El último comando muestra los frameworks del SDK de simulador instalado que no existen en ese runtime, y excluye esas features de la compilación de prueba. Para iOS 26.2 con el SDK 27.2 son `LinkSecurity` y `StateReporting`. Una aplicación debe elegir features que existan en el sistema más antiguo que admite: si falta un framework con enlace obligatorio, el cargador puede detenerse antes de la primera comprobación de disponibilidad.

La [prueba de integración de PencilKit](../../platforms/apple/rnkit-ios/tests/pencilkit.rs) se ejecuta en el hilo principal. Crea en Rust un trazo de lápiz, lo pone en un `PKCanvasView` nativo, guarda el dibujo y comprueba los puntos y la presión decodificados. El ejecutor crea un bundle temporal con un identificador para que PencilKit pueda guardar el estado de réplica del dibujo. Se usa `rnkit_apple_sdk::PencilKit` junto con `objc2_pencil_kit`. Construir trazos requiere iOS 14; solo la comprobación aparte de `substrokeWithRange:` requiere iOS 27. La prueba usa muestras generadas por programa y no mide la latencia del lápiz.

En iOS 26.2 ya existen, con tipos incompatibles, dos selectores de `CPNavigationWaypoint` y uno de `PKStroke`. Las llamadas generadas comprueban en qué versión se hicieron públicos (iOS 26.4 para CarPlay e iOS 27 para PencilKit) y en versiones anteriores provocan un panic antes de enviar el mensaje. Comprueba la disponibilidad antes de llamar. La prueba los cuenta aparte. Los getters de `PHAsset` para ajustes y reproducción inspeccionan una vez por selector la codificación de su resultado, para admitir tanto el antiguo unsigned short como el `NSInteger` del SDK. La prueba del SDK lee los dos valores en un recurso vacío.

Qué se comprueba del crate generado:

- Pasa la comprobación de tipos con todas las features para macOS, para iOS y para el simulador de iOS. La disposición en memoria de cada struct es la que le da clang para arm64, y ahí el crate no compila si un struct de Rust sale distinto.
- [La comprobación del runtime de macOS](../../platforms/apple/rnkit-apple-sdk/tests/runtime_macos.rs) inspeccionó 20 646 métodos y 10 097 funciones y variables en macOS 27.2.1. La [de iOS](../../platforms/apple/rnkit-apple-sdk/tests/runtime_ios.rs) inspeccionó 22 199 métodos y 4889 funciones y variables en un simulador 27.2. Todos los símbolos a los que se hace referencia existían en los dos runtimes. Ningún método encontrado en su clase declarada tenía otra codificación. En macOS, 120 métodos no estaban en la clase que los declara. En el simulador, 10 clases no disponibles explicaban 30 métodos, y otros 50 selectores no estaban en la clase que los declara. Los hallazgos sobre protocolos y subclases se informan aparte.
- En el simulador 26.2, al conjunto reducido de features anterior le faltaban 148 símbolos. Un binario con ese mismo conjunto se comprobó de nuevo en 27.2, donde estaban los 4889. Que algo esté declarado en el SDK no demuestra que exista en la versión de destino. Comprueba la versión del sistema antes de llamar a funciones nuevas o acceder a variables.
- `rnkit_apple_sdk::class_available::<T>()` busca una clase de Objective-C por su nombre sin pedir su objeto de clase mediante `T::class()`. Para eso, el framework que la contiene tiene que estar cargado. En los métodos de instancia opcionales con sondas `supports_…` generadas, comprueba el receptor exacto. Cinco subclases implementan `commitEditing` con retorno void donde la extensión de AppKit espera un booleano. Estas llamadas protegidas comprueban la firma del receptor también en las compilaciones de release. Las [pruebas del SDK](../../platforms/apple/rnkit-apple/tests/sdk.rs) cubren receptores ausentes, incompatibles y compatibles. Las demás llamadas sin comprobar siguen necesitando las comprobaciones de seguridad y disponibilidad que indica su documentación.
- Las mismas pruebas preguntan a cada clase del sistema que está por debajo de una clase del crate, porque un objeto recibe un mensaje tal como lo tiene su propia clase. Así se descubrió `NSUUID`: sus objetos reciben los bytes como puntero donde la cabecera escribe un array, y el crate tiene los dos métodos de esa manera.
- También preguntan por los métodos de los protocolos, 459 en macOS y 518 en el simulador, y por cada clase que tiene por sí misma el protocolo y el método. El runtime tiene un protocolo cuando lo usa código ya cargado: en macOS no están 31 protocolos con 120 de los métodos, y en el simulador, 55 con 167. Así se descubrió `AudioUnit`: la cabecera de macOS usa el nombre para un puntero a un struct de Carbon, mientras que el sistema y el crate de objc2 lo usan para otro, y el binding toma el tipo del crate.
- Las pruebas declaran además el tipo de cada bloque del crate como uno en el que se puede convertir un closure de Rust, 306 en macOS y 371 en iOS, y eso lo comprueba el compilador. Por ese motivo, un `bool` de C dentro de un bloque es el `Bool` de objc2.
- [`tests/sdk.rs`](../../platforms/apple/rnkit-apple/tests/sdk.rs) de `rnkit-apple` llama a uno de cada tipo y mira lo que devuelve: una clase de Matter que lee un código de emparejamiento, una función de Network que llama a un bloque, métodos que reciben un array, funciones de una biblioteca dentro de Accelerate, un método que un protocolo de AVFoundation obtiene mediante su trait, y macros de cinco tipos. Pasa en macOS y en el simulador de iOS.
- Sin comprobar: los protocolos que no tiene el runtime, las disposiciones en memoria y los valores de las macros para x86_64, un dispositivo con iOS y Mac Catalyst.

## Bindings del SDK de Swift

Elige los frameworks de Apple con features de Cargo en [rnkit-swift-sdk](../../platforms/apple/rnkit-swift-sdk/Cargo.toml). Las compilaciones generan solo los módulos pedidos. La [guía de Swift](../swift.md) trata la propiedad, las versiones de destino, un ejemplo de dibujo con PencilKit y las comprobaciones independientes de las tablas, las funciones exportadas y el comportamiento en ejecución. Las tablas de [macOS](../../platforms/apple/rnkit-swift-sdk/api-macos.tsv) y de [iOS](../../platforms/apple/rnkit-swift-sdk/api-ios.tsv) incluyen el motivo de cada declaración de Swift omitida. Las [diferencias del simulador](../../platforms/apple/rnkit-swift-sdk/simulator.tsv) llegan hasta los métodos individuales.


## Firma de desarrollo

La CLI deja activada la firma de Xcode para el simulador, para que una app simulada pueda usar Keychain.
Los archives de Xcode para dispositivo siguen necesitando tu configuración de firma de distribución.

Los bundles de depuración de macOS usan por defecto una firma ad hoc. Después de una compilación nativa,
macOS puede volver a pedir acceso a Keychain, porque una firma ad hoc identifica una compilación concreta.
Consulta la [explicación de Apple sobre la identidad del código](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements).

Si el proyecto necesita una identidad de desarrollo estable, elige el nombre o el identificador de tu propio
certificado local de Apple Development.

%%code 3%%

Si coinciden varias, usa la identidad completa. RNKit pasa esta elección a `codesign` para la app de
depuración y para la biblioteca de compatibilidad de Swift que lleve incrustada. Si la firma falla, la
compilación se detiene. El ajuste no afecta a la firma de release, a iOS ni a los demás hosts. Si antes
usabas otra identidad, el sistema todavía puede pedir una aprobación más. No guardes en el repositorio
ajustes propios de cada usuario.
