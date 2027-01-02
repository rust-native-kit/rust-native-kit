<!-- english: d77e4cacef45 -->
# Compras en la app

El paquete `rnkit-store` vende productos y suscripciones mediante la tienda de cada plataforma: StoreKit 2 en iOS y macOS, Google Play Billing en Android y Microsoft Store en Windows. La web no tiene una tienda así, y ahí todas las llamadas responden `StoreError::Unsupported`. Lo mismo ocurre antes de macOS 12.

## Configuración

%%code 1%%

Crea los productos en App Store Connect, Play Console y Partner Center. Antes, firma allí los contratos para apps de pago; si no, las tiendas no devuelven ningún producto.

- **iOS, macOS**: activa In-App Purchase para el identificador. Prueba con una cuenta de sandbox o con TestFlight.
- **Android**: sube una vez una compilación firmada a un canal de pruebas y añádete como tester de licencias. El paquete ya trae el permiso de facturación.
- **Windows**: la app tiene que venir de la tienda como MSIX. Indica los productos por su Store ID.

## Mostrar productos y comprar uno

%%code 2%%

Muestra `product.price` tal como viene: la tienda ya eligió la moneda. En Google Play, una suscripción puede tener varios planes básicos, que están en `product.offers`. Pasa el token de uno a `Order::offer`.

`account` vincula la compra a una cuenta de tu servicio. Usa un UUID aleatorio que tu servidor guarde para la cuenta. Apple no acepta otra cosa.

## Recibir otras compras

Las renovaciones, las compras hechas en otro dispositivo y los pagos que estaban pendientes llegan más tarde. Escúchalos desde la primera pantalla de la app:

%%code 3%%

Una misma compra puede llegar más de una vez, también después de que `purchase` la haya devuelto. Tu servidor tiene que tratar la segunda vez como algo ya sabido.

## Finalizar cada compra

Llama a `finish` cuando el usuario ya tenga lo que pagó, y a `consume` cuando se trate de algo que se gasta, como unas monedas. Si no recibe ninguna de las dos llamadas, Google Play devuelve el dinero a los tres días. Hasta entonces, la compra vuelve en cada inicio mediante `listen` y `purchases`, así que no se pierde nada si la app falla a mitad del proceso.

`purchases` devuelve lo que el usuario posee ahora. Pon en la app un botón «Restaurar compras» que llame a `restore`. Apple lo exige, y muestra un inicio de sesión.

## Comprobar la compra en tu servidor

Cualquiera puede modificar una app en su propio dispositivo. La respuesta de la tienda dentro de la app basta para dibujar una pantalla, pero no para entregar algo que te cuesta dinero. Envía `purchase.proof` a tu servidor y deja que decida él:

| `store` | Qué hace el servidor |
| --- | --- |
| `app_store` | Comprueba la firma de `jws` hasta el certificado raíz de Apple, con la App Store Server Library de Apple. Compara el identificador del bundle, el producto y `appAccountToken` |
| `google_play` | Consulta `token` en la Google Play Developer API y compara el producto y la cuenta. `signature` firma `purchase` con la clave de tu app |
| Microsoft | La compra no incluye ningún comprobante. Pasa un ticket de tu servidor a `microsoft_store_key` y consulta a Microsoft Store con la clave que devuelve |

Recuerda cada transacción, para que un mismo comprobante no desbloquee dos cuentas. Además, mientras la app está cerrada, las suscripciones terminan, se reembolsan o entran en un periodo de gracia. Suscribe tu servidor a las App Store Server Notifications y a las notificaciones en tiempo real de Google Play.

## No incluido

Cambiar de una suscripción a otra en Google Play, las ofertas promocionales firmadas por un servidor, las solicitudes de reembolso y los pagos fuera de las tiendas.
