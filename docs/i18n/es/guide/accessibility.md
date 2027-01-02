<!-- english: 89e3434de2fc -->
# Accesibilidad

Nombres, roles e identificadores para las tecnologías de asistencia y las pruebas.

La [lista de lecturas](../../examples/counter/src/reading.rs) usa campos de texto y botones
nativos. El texto visible del botón puede ser breve, mientras que su nombre accesible identifica el libro.

%%code 1%%

Los nombres y las pistas aceptan literales y closures reactivos. Incluye la etiqueta
visible en el nombre para que funcione el control por voz. Da a cada encabezado un nivel
del 1 al 6. Usa un identificador de prueba estable, sin traducir y sin datos del usuario;
es independiente del nombre hablado. Una descripción estática no añade ninguna suscripción
al estado, y un cambio en la etiqueta hablada reutiliza el control montado. En las pruebas
de Rust, usa `renderer.with_test_id("save-book")` e inspecciona el `accessibility()` del
control.

| Host | Comportamiento nativo |
| --- | --- |
| [UIKit](https://developer.apple.com/documentation/uikit/uiaccessibility) y [AppKit](https://developer.apple.com/documentation/appkit/nsaccessibilityprotocol) | Etiqueta, pista o ayuda, e identificador. UIKit aplica el rasgo de encabezado. AppKit aplica el rol de encabezado en macOS 26 y posteriores. |
| [Android](https://developer.android.com/guide/topics/ui/accessibility/principles) | El nodo nativo conserva su clase y sus acciones. Los editores conservan el valor y usan la pista hablada como nombre. Los controles del kit exponen el ID de prueba como nombre de recurso del nodo y la pista como texto de tooltip. Una vista aportada por ti conserva su propio delegado y se encarga de esos campos. |
| [WinUI](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.automation.automationproperties) | Nombre de automatización, texto de ayuda, ID y nivel de encabezado. |
| [Web](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-label) | Los controles nativos usan nombres y descripciones ARIA. Los encabezados llevan su nivel. Las pruebas usan `data-testid`. Cuando un texto simple necesita otro nombre hablado, el host aporta [texto oculto a la vista](https://www.w3.org/WAI/WCAG22/Techniques/css/C7) y oculta del árbol de accesibilidad solo la copia visible. |

UIKit sigue Dynamic Type en las etiquetas simples y con estilo, los títulos de los
botones, los campos y las áreas de texto y las filas de texto nativas. Un tamaño, un
límite de líneas o una altura de fila explícitos siguen restringiendo el contenido, así
que deja espacio para letras más grandes. El ejemplo de iOS prueba a cambiar la categoría
de tamaño del contenido con los controles montados.

El host y la tecnología de asistencia deciden cuándo leer las pistas. Para una acción, usa
un botón nativo: dar nombre a un grupo genérico no lo convierte en un control manejable
con el teclado. Al probar la app, comprueba en cada plataforma el escalado del texto, el
orden del foco y lo que dice el lector de pantalla.
