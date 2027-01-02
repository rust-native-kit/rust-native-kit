<!-- english: 6a80d11d9462 -->
# Notificações push

O seu servidor envia a mensagem pelo serviço de cada plataforma, e um toque nela abre uma tela do app. O pacote `rnkit-push` obtém o token de que o servidor precisa, avisa quando chega uma mensagem com o app aberto e entrega o link da notificação tocada como qualquer outro link.

| Plataforma | Serviço | O que o token contém |
| --- | --- | --- |
| iOS, macOS | Apple Push Notification service | Um token do dispositivo e se ele pertence à sandbox |
| Android | Firebase Cloud Messaging | O ID de instalação do Firebase |
| Windows | Windows Push Notification Services | Um endereço de canal. Só para um MSIX com identidade do Partner Center |
| Web | Web Push | Uma assinatura do navegador |

Para uma notificação que o próprio dispositivo agenda, não é preciso nenhum pacote. Veja [`device::Notice`](./device.md).

## Configurar

%%code 1%%

- **iOS**: `push = true` acrescenta a capability de push. Ative Push Notifications para o identificador no portal de desenvolvedores da Apple e crie uma chave do APNs, com a qual o seu servidor assina. `rnkit build ios --signed` para App Store, ad hoc ou enterprise usa o serviço de produção. Todos os outros builds usam a sandbox. Para escolher você mesmo, defina `"aps-environment"` em `[package.metadata.rnkit.ios.entitlements]`.
- **macOS**: o macOS não abre um app que declara push sem um perfil. Por isso, os builds de desenvolvimento respondem com um erro da Apple. Para `rnkit build macos --signed`, crie um perfil Developer ID com notificações push e defina `profile = "Notes.provisionprofile"` em `[package.metadata.rnkit.macos]`.
- **Android**: adicione um app com o seu identificador no console do Firebase e baixe o `google-services.json`. O build lê a entrada com o identificador do app, então um único arquivo serve para todos os [ambientes](../start/settings.md) que você adicionou lá. Os dispositivos precisam do Google Play Services.
- **Windows**: reserve o app no Partner Center e defina `identity`, `publisher` e `publisher_name` em `[package.metadata.rnkit.windows]`. Um build que não veio de um MSIX com essa identidade responde `PushError::Unsupported`. A Microsoft descreve esse canal para apps UWP e recomenda, para apps de desktop, o gerenciador de notificações do Windows App SDK. Esse gerenciador não funciona em todo app self-contained, que é o tipo que o kit gera.
- **Web**: crie um par de chaves VAPID com a sua biblioteca de Web Push e coloque a chave pública em `PUSH_WEB_KEY`. A chave privada fica no servidor. O push exige `https` ou `localhost`. No iPhone, o usuário precisa antes adicionar o app à tela de início.

## Obter o token

%%code 2%%

`register` pede a permissão, então na primeira vez chame-o a partir de um botão. Depois disso, chame-o a cada abertura e envie o token de novo ao servidor, porque o serviço pode trocá-lo. `Token` é serializado como JSON com o nome do serviço:

%%code 3%%

`unregister` interrompe as mensagens para este dispositivo, por exemplo depois de um logout. `show_while_open(false)` faz com que, com o app aberto, as mensagens não apareçam e só cheguem ao seu código. É útil para a conversa que já está na tela. O navegador as mostra de qualquer forma.

## Enviar uma mensagem

Coloque em `link` o endereço de uma tela. Um toque abre o app nela, por [`on_open_url` e as rotas](./navigation.md) que os outros links usam. Use um dos `schemes` ou `domains` do app.

**APNs**: envie um POST para `api.push.apple.com`, ou para `api.sandbox.push.apple.com` quando `sandbox` for true. O tópico é o identificador do app. `link` fica ao lado de `aps`.

%%code 4%%

**FCM**: use a API HTTP v1, com o ID de instalação em `fid`. Envie só `data`. Assim é o próprio app que mostra a mensagem, com o ícone dele, esteja aberto ou fechado.

%%code 5%%

Se houver uma parte `notification`, quem mostra a mensagem de um app fechado é o Firebase. O link de `data` continua funcionando. Defina `android.notification.icon` como `rnkit_notification` para usar o ícone monocromático do app.

**WNS**: envie o toast para o canal com o cabeçalho `X-WNS-Type: wns/toast`. O próprio Windows abre o link, então ele precisa usar um dos `schemes` do app.

%%code 6%%

**Web Push**: criptografe este JSON com a sua biblioteca. `link` é um endereço do mesmo site. `tag` substitui uma mensagem anterior com a mesma tag.

%%code 7%%

Qualquer outro texto ao lado de `link`, na Apple e no Android, ou dentro de `data`, na web, chega em `message.data`. O serviço que transporta a mensagem consegue ler o título e o corpo, então deixe de fora o que deve continuar privado.

## O que não está incluído

- Mensagens que acordam um app fechado sem mostrar nada. Com o app fechado, o Android não roda nenhum código Rust seu para uma mensagem.
- Imagens, botões e respostas dentro de uma notificação.
- `Event::Message` para uma mensagem que o sistema mostrou enquanto o app estava em segundo plano.
