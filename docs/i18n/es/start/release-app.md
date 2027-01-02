<!-- english: 81c4fc80910a -->
# Publicar una app

Firma la app para una tienda o para otros equipos, y revísala antes de subirla.

## Primero, revísala

%%code 1%%

El comando señala lo que una tienda rechazaría o la gente notaría: el identificador de la plantilla, el icono del kit, una clave que falta o una variable que apunta a tu propio equipo. Una línea con `!` es un consejo; una línea con `✗` impide publicar. Mientras quede alguna, el comando termina con error.

Indícale el entorno que vas a publicar: `rnkit doctor ios --release --env staging`.

## Sube la versión

%%code 2%%

`version` es lo que ve la gente. `build` cuenta los envíos, y una tienda acepta cada número una sola vez. Consulta [Ajustes de la app](settings.md#identifier-and-version).

## Fírmala

%%code 3%%

Sin `--signed`, el resultado queda sin firmar, como antes.

### iOS

%%code 4%%

Xcode firma la app y crea el certificado o el perfil si falta. Inicia sesión una vez en Xcode, Settings, Accounts. En un servidor, usa en su lugar una clave de App Store Connect:

| Variable | Valor |
| --- | --- |
| `RNKIT_APPLE_KEY` | Ruta del archivo `.p8` |
| `RNKIT_APPLE_KEY_ID` | ID de la clave |
| `RNKIT_APPLE_KEY_ISSUER` | Emisor de la clave |

Envía el `.ipa` con [Transporter](https://apps.apple.com/app/transporter/id1450874784). RNKit no sube nada.

Toda compilación de iOS contiene un [manifiesto de privacidad](https://developer.apple.com/documentation/bundleresources/privacy-manifest-files) con las funciones del sistema que usa el kit. Añade lo que recopila tu app con los nombres de Apple:

%%code 5%%

Si el proyecto de Xcode del host tiene un `PrivacyInfo.xcprivacy`, ese reemplaza al generado.

### Android

Crea la clave de subida una sola vez y guarda una copia. Google Play solo acepta los envíos posteriores si usan la misma clave.

%%code 6%%

%%code 7%%

La contraseña nunca se escribe en un archivo. Define `RNKIT_ANDROID_STORE_PASSWORD`, y también `RNKIT_ANDROID_KEY_PASSWORD` si la clave tiene la suya. También sirve un host que define `signingConfig` por su cuenta: en ese caso, omite la tabla. RNKit comprueba la firma del resultado en los dos casos.

### macOS

Para una app fuera de la App Store, indica un certificado Developer ID de los que muestra `security find-identity -v -p codesigning`:

%%code 8%%

Además, Apple tiene que revisar la app; si no, macOS muestra una advertencia a quien la abre. Guarda la cuenta con `xcrun notarytool store-credentials notes` y compila con `RNKIT_NOTARY_PROFILE=notes`. RNKit espera la respuesta y la adjunta a la app.

### Windows

%%code 9%%

Los tres datos aparecen en Partner Center. Microsoft Store firma el paquete por su cuenta, así que ahí basta con un MSIX sin firmar. Para otras descargas, apunta `RNKIT_WINDOWS_CERTIFICATE` a un archivo `.pfx` cuyo sujeto sea el `publisher`, y pon su contraseña en `RNKIT_WINDOWS_CERTIFICATE_PASSWORD`.

## Guarda los símbolos

Con cada versión, guarda una copia del dSYM de iOS, del `mapping.txt` de Android y de la biblioteca con sus símbolos. Sin ellos cuesta leer un [informe de fallos](../guide/crashes.md).
