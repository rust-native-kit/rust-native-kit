<!-- english: d3473b6d72a6 -->
# APIs da plataforma

Use em uma tela qualquer classe de view da plataforma ou acesse o objeto nativo por trás de um controle do kit.

A [tela de switch](../../examples/counter/src/lib.rs) do exemplo põe um switch da própria plataforma ao lado de um texto do kit: `NSSwitch`, `UISwitch`, `android.widget.Switch`, um `ToggleSwitch` do WinUI ou um elemento `<input>`. [A parte de plataforma](../../examples/counter/src/platform.rs) tem um módulo por alvo. Esta é a implementação do Android.

%%code 1%%

- `native(create)` coloca qualquer classe de view da plataforma como se fosse um controle embutido. O tamanho é definido pela plataforma, e você pode impor mínimos com `min_width` e `min_height`. A função fica em `rust_native::macos`, `ios`, `web`, `android` e `windows`.
- `.with_native(|object: &T| ...)` empresta o objeto que o kit criou para uma view, depois de definidas as propriedades declaradas e antes de existirem os filhos. A montagem dá panic se o objeto não for um `T`.
- `.bind_native(value, apply)` faz o mesmo a cada vez que `value` muda. É assim que uma view da plataforma acompanha o estado.
- `updater()` serve para mudanças que não começam no kit, como as de um listener em uma view da plataforma. `update.run(change)` executa a mudança e atualiza a tela. Ele pertence à tela ou ao componente que o pediu. Quando esse dono deixa de existir, `run` retorna `None` sem executar a mudança.
- `macos::on_action` e `ios::on_event` ligam uma closure Rust ao target e à action de um controle. `web::listen` faz o mesmo com um evento do DOM, e `windows::on_event`, com um evento de um objeto do WinUI. O objeto da plataforma é dono da closure. Use o argumento da closure em vez de capturar o objeto. Do contrário, um mantém o outro vivo para sempre.
- No Android, uma rotação substitui a Activity. `create` e `with_native` rodam de novo para a view nova, e `bind_native` aplica uma vez o valor atual.
- No Windows, uma chamada ao WinUI retorna um `Result`, então as closures de `native`, `with_native` e `bind_native` também retornam um. Um erro encerra `windows::open` com a resposta do Windows.

O módulo Windows da mesma tela, com o evento do switch indicado pelo método dele:

%%code 2%%

Use `#[cfg]` em volta dos imports e das chamadas de uma plataforma. Os tipos vêm de `objc2-app-kit`, `objc2-ui-kit`, `web-sys`, `rnkit-android-sdk` e `rnkit-windows-sdk`. No navegador, `rnkit-web-sdk`, que um app [obtém do git](./web.md), traz o que falta em `web-sys`: é dele que vem o `role` do checkbox do exemplo. No macOS e no iOS, `rust_native::macos::sdk` e `rust_native::ios::sdk` trazem o que falta nos crates do objc2. Nada neste exemplo precisa de `unsafe` nem de um arquivo em outra linguagem. Implementar um protocolo de delegate da Apple ainda exige a macro `define_class!` do objc2.


## Hot reload de uma view da plataforma

Telas feitas com os controles do kit já participam do hot reload. Use uma factory para acrescentar um novo tipo de view da plataforma, como um mapa de um SDK nativo. O autor do componente declara a factory uma vez, fora dos módulos de cada alvo, e fornece a implementação para cada plataforma compatível. A partir daí, qualquer tela pode usar o componente. Dê a cada instância uma chave estável.

O host guarda os objetos da plataforma e os callbacks deles. Uma edição de propriedade compatível atualiza a view existente. Uma edição de estrutura substitui a tela. No macOS, no iOS e no Android, o host consegue mover para a nova árvore uma view nativa que não mudou, mesmo que um irmão inserido altere a posição dela. Editar a própria implementação da plataforma exige um build nativo.

%%code 3%%

- Coloque os imports da plataforma dentro do módulo do alvo. Use `#[cfg(all(target_arch = "wasm32", not(rnkit_vm_guest)))]` para as APIs do navegador. Tanto o host web quanto as telas do interpretador compilam para WebAssembly.
- O primeiro argumento é um `NativeProp<T>`. A chave precisa ser única para essa factory na janela e ter de 1 a 160 bytes. Use uma struct para vários campos reativos. O valor precisa ser clonável e aceitar serde. Os outros argumentos são enviados uma vez, na criação do controle. Se uma substituição tiver uma chave duplicada, a tela atual continua rodando. Corrija a chave e salve de novo.
- Chame `changed.send(value)` na thread de interface. Ele retorna false quando a tela não existe mais. Um build nativo comum atualiza de forma síncrona. Alguns switches também avisam os listeners quando um binding define o valor. Os exemplos do Android e do Windows lembram o valor exibido, para que uma atualização de estado não dispare um segundo evento.
- Use `native`, `.with_native` e `.bind_native` dentro da factory. Na tela, aplique layout, gestos e estilo ao resultado. Mantenha a criação do objeto da plataforma dentro da closure passada a `native`. O kit pode avaliar a factory ao validar uma tela que nunca chega a aparecer.
- Atualizar um valor reconfigura o controle existente. O switch acima recebe um `NativeEvent`, então substituir esta tela cria um switch e um handler novos. Mudar a factory recompila o app. Aumente a versão quando o significado das entradas mudar. Uma atualização OTA precisa da factory correspondente no app instalado, mesmo para uma tela que só aparece mais tarde. Guarde o [registro do build de loja](/ota#check-a-store-build) para conferir, antes de assinar, as versões das factories e as chaves de implementação.

Uma closure ligada diretamente a um controle qualquer do kit não pode ser enviada ao interpretador. O exemplo só aplica a marca opcional de plataforma ao texto em builds nativos.

## Quando a mesma view pode continuar viva

Acrescentar um botão de barra acima de um mapa, por exemplo, pode manter o mapa original e a câmera dele. O host compara a janela, a factory (com a versão), a chave, os argumentos serializados, o valor atual da propriedade e o layout. Dê a cada documento uma chave diferente ou passe o identificador dele como argumento. O host não consegue detectar uma troca de documento escondida em uma variável global.

As closures de criação e de configuração inicial continuam ligadas a uma view reaproveitada. Novas mudanças de propriedade ainda chegam aos bindings dela. A view pode sair do pai por um instante, então uma superfície da plataforma talvez ainda precise tratar um redimensionamento ou um novo drawable.

O host cria uma view nova se um callback como `NativeEvent` pertence à tela anterior, se a tela acrescenta efeitos como pintura ou gestos diretamente à view ou se o renderizador não consegue movê-la. Uma nova Activity do Android sempre cria a própria view. Use `NativeProp::session` para um estado de edição que também deve sobreviver a uma montagem nova.

## Manter o estado de edição quando a tela é substituída

Clone o `NativeProp` antes de movê-lo para a closure `native` da plataforma. Dentro dela, chame `input.session(&document_id, || std::cell::Cell::new(1.0_f32))` para obter um valor de zoom compartilhado. Use um ID de dono não vazio que distinga cada documento ou instância de tela. Junte em uma só struct os valores relacionados.

O host reaproveita um mesmo `Rc<T>` quando a janela, a factory, a versão, a chave da instância, o dono e o tipo Rust coincidem. Uma tela recusada não mexe na sessão atual. Não guarde na sessão objetos da plataforma nem handlers de eventos, para que o novo controle possa criar os dele. Remover o controle ou reiniciar o app encerra a sessão. Esse mecanismo não conserva dados em um reinício por OTA.

## Desanexar uma superfície no macOS, iOS e Android

Use `native_with_cleanup`, de `macos`, `ios` ou `android`, quando a view for dona de uma superfície de desenho ou de uma observação. Retorne um par com a view e uma closure que libera a ligação. O renderizador a chama uma vez na thread de interface, enquanto ainda segura a view. Mover a mesma view mantém a ligação viva. Quando o host precisa de uma view nova, ele roda a limpeza antes de montar a substituta, mesmo que o sistema mantenha vivo o objeto antigo.

Um editor, por exemplo, pode ser dono do documento, do zoom, do histórico e do dispositivo de GPU. Cada chamada a `attach` retorna uma superfície que pertence a uma só view.

%%code 4%%

Desenhe o documento atual assim que a superfície estiver pronta e redesenhe-o quando o tamanho do drawable mudar. Na ação de limpeza, pare os callbacks de quadro. Mantenha fora da sessão a view da plataforma, a superfície e os callbacks dela.

No Android, a closure de criação recebe `env` e `context`. Uma referência local JNI expira quando a chamada retorna. Capture uma referência global na closure de limpeza e use `android::sdk::attach` para acessá-la. Uma `TextureView` pode perder a superfície com a view ainda montada. Libere a superfície tanto no callback de destruição quanto na limpeza, tirando-a de um `Option` para que a segunda chamada não tenha efeito. Desconecte os listeners antes que a Activity deixe de existir. Veja o [exemplo do Android](../../vm/fixtures/native/android.rs).

Em um mapa, leia na limpeza as coordenadas da câmera e das anotações da view que sai. Guarde esses valores na sessão do documento e aplique-os quando a próxima view for montada. O [exemplo do MapKit](../../vm/fixtures/native/map.rs) usa um frame inicial fixo para que a região tenha uma proporção conhecida.

## Terminar um traço antes do hot reload

Em uma view registrada, chame `input.hold_reload()` no handler nativo de início do toque. Guarde junto com esse contato o `rust_native::ReloadGuard` retornado. Descarte-o quando o toque terminar ou for cancelado, ou quando a view for desanexada. Cada contato pode ter o seu. Com uma só caneta, o contato pode ser dono dos pontos e do guard.

%%code 5%%

O host nativo de desenvolvimento mantém ligados a view e o reconhecedor de entrada atuais até que não reste nenhum guard nas views montadas da janela. O `rnkit dev` tenta de novo com a tela pendente mais recente e tira o snapshot de estado depois do fim do gesto. Salvar outra vez substitui a edição pendente. Segure o guard só enquanto houver entrada ativa. Um guard esquecido adia a substituição até a view deixar de existir. Edições de propriedade na hora ainda podem ser aplicadas. Isso vale para uma prévia de VM nativa em execução. Rebuilds nativos, reinícios do app, prévias no navegador e aberturas por OTA ficam fora do alcance do guard.

No macOS e no iOS, `watch_pointer(&view, true, receive)` envia ao host lotes de amostras locais, incluindo as posições agrupadas que o UIKit fornece. `watch_size(&view, changed)` informa os limites da view em pontos e a escala da tela. Use as duas funções de `macos` ou de `ios`. Guarde os dois valores de retorno na closure de limpeza e descarte-os antes de desanexar a superfície. Ignore limites zerados durante o layout. Quando o tamanho ou a escala mudar, atualize a camada, configure o drawable em pixels e pinte de novo o documento atual. O [teste de integração do Metal](../../vm/fixtures/gpu/metal.rs) é um exemplo completo e usa um texel por ponto para ter contagens de pixels reproduzíveis.

No Android, `android::watch_pointer(view, true, receive)` entrega os eventos de movimento em unidades independentes de densidade, incluindo as posições históricas. Com `true`, o pai é avisado para deixar o gesto com esta view. O binding ocupa os listeners de toque e de hover da view. Guarde-o até a limpeza e descarte-o antes de liberar a superfície. Acompanhe as mudanças de tamanho do drawable pelos callbacks de superfície da plataforma.
