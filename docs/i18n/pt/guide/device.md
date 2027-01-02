<!-- english: 0b9e1954b2e7 -->
# Recursos do dispositivo

Use a área de transferência, o compartilhamento, o armazenamento e outros recursos do sistema a partir do código compartilhado.

Chame estas funções a partir de um botão ou de outro evento. A resposta chega à tela que fez a chamada. Se essa tela já tiver fechado, a resposta é descartada.

%%code 1%%

| Função | iOS | Android | macOS | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `clipboard`, `storage`, `open_link`, `toast`, `choose`, `pick_date`, `pick_time` | sim | sim | sim | sim | sim |
| `share` | sim | sim | sim | não | se o navegador tiver |
| `platform`, `development`, `today` | sim | sim | sim | sim | sim |
| `secrets` | sim | sim | sim | sim | não |
| `data_dir`, `SecretStore` (código nativo) | sim | sim | sim | sim | não |
| `pick_file`, `files().read` | sim | sim | sim | não | sim |
| `files().copy` | sim | sim | sim | não | não |
| `take_photo` | sim | sim | não | não | se o navegador tiver |
| `notify` | sim | sim | sim | não | se o navegador tiver |
| `Notice` na hora | sim | sim | sim | não | se o navegador tiver |
| `Notice` para depois | sim | sim | sim | não | não |
| `permission` | sim | sim | sim | não | se o navegador tiver |
| `open_settings` | sim | sim | sim | sim | não |
| `connection` | sim | sim | sim | sim | online ou não |
| `keep_awake` | sim | sim | sim | sim | se o navegador tiver |
| `locate` | sim | sim | sim | sim | sim |
| `authenticate` | sim | sim | sim | sim | não |
| `Haptic` | sim | sim | não | não | não |
| `StatusBar` | sim | sim | não | não | não |

`Answer::Unsupported` significa que o dispositivo ou a plataforma não tem o recurso. `Answer::Denied` significa que o usuário recusou.

## Escolher um arquivo de qualquer tamanho

`pick_file` e `files().read` entregam o nome e os bytes. Não há limite de tamanho, e a tela continua funcionando durante a leitura. Os bytes ocupam a mesma quantidade de memória, então peça um caminho para um vídeo ou um documento grande:

%%code 2%%

Um tipo é uma extensão ou um tipo MIME. Onde a plataforma permite, os outros arquivos nem podem ser escolhidos. Mesmo assim, confira o que chegou.

A cópia fica na pasta de arquivos temporários e pertence ao seu app. Mova-a para conservá-la. O kit remove as cópias com mais de um dia.

## O host atual

Use `device::platform()` quando a apresentação depender do host. Por exemplo, `device::platform().mobile()` cobre iOS e Android. Uma tela na VM de hot reload vê o host real. Um build normal para navegador retorna `device::Platform::Web`. O enum é non-exhaustive.

`device::today()` retorna a data local do calendário. `date.weekday()` é zero no domingo e seis no sábado. Se a tela puder ficar aberta de um dia para o outro, leia a data de novo quando o app voltar. `device::development()` informa se o host tem as asserções de debug. O controle de acesso deve ser feito no código nativo e no servidor.

## Armazenamento nativo

Para preferências de interface, `device::storage` oferece operações assíncronas de salvar, carregar e remover. `device::secrets` fornece segredos pequenos a uma tela nos dispositivos compatíveis. Mantenha as chaves de banco de dados e outras credenciais exclusivas do host dentro de um [serviço nativo](api-functions.md#open-a-native-service-once). As APIs síncronas abaixo podem esperar o disco ou a aprovação do sistema.

%%code 3%%

Use um identificador de app estável e um nome de credencial separado para cada banco de dados. `data_dir` cria um subdiretório de Application Support nas plataformas da Apple, do diretório sem backup do app no Android ou de Local AppData no Windows. `SecretStore` usa o Keychain nas plataformas da Apple, o Android Keystore com registros criptografados e privados do app no Android, e o Windows Credential Manager no Windows. Apps de navegador definem a própria estratégia de armazenamento.

- `get` retorna `Ok(None)` para um item que não existe. Um armazenamento inacessível retorna um erro. `StorageError::NoAccess` significa que o sistema negou o acesso na sessão atual. No Windows, confira se o processo roda na sessão de desktop do usuário conectado.
- `set` substitui um valor, e `remove` também dá certo quando o item não existe.
- `database_key` cria uma chave aleatória de 32 bytes, em hexadecimal minúsculo, só para um banco de dados novo. Se já há dados e a chave não existe, retorna `StorageError::Missing`. Mostre o erro e recupere a chave original antes de reabrir o banco.
- Apps Android existentes podem usar uma [migração de chave antiga](../native/android.md#native-dependencies-and-storage) para preferências criptografadas compatíveis.
- `get_or_create_key` serve para a criação inicial. O inicializador põe em fila as chamadas concorrentes de um mesmo processo. Coordene à parte vários processos independentes.

O simulador precisa da assinatura do Xcode para usar o Keychain. No macOS, uma identidade de desenvolvimento pode evitar pedidos de acesso repetidos depois de rebuilds nativos. Veja [assinatura de desenvolvimento](../native/apple.md#development-signing).

## Notificações do dispositivo

%%code 4%%

Uma segunda notificação com o mesmo nome substitui a primeira. Um toque nela abre o app, e o link chega a [`on_open_url`](navigation.md#opening-a-linked-screen). Para que isso funcione com o app fechado, um host iOS criado antes desta versão precisa da chamada a `rnkit_device_ready` do [App.swift atual](../../tools/rnkit-build/templates/hosts/ios/App.swift) e da linha dela em `App.h`. Declare `notifications` em [permissões](permissions.md), ou `scheduled_notifications` se usar `after`. Para poupar bateria, o Android pode entregar uma notificação agendada com alguns minutos de diferença. Ela continua agendada mesmo que o celular seja reiniciado.

## Prepare o usuário antes de pedir permissão

%%code 5%%

O sistema mostra a pergunta uma única vez. Depois de uma recusa, só os ajustes do sistema podem mudar a resposta.

## Rede e tela

`device::connection()` retorna um estado que acompanha como o dispositivo chega à rede: `Offline`, `Wifi`, `Cellular`, `Wired` ou `Other`. Ele é `None` até o sistema responder. O Android precisa de `connection = true` nas permissões. Ter conexão não garante que o seu servidor responda.

`device::keep_awake(true)` mantém a tela ligada, por exemplo enquanto alguém segue uma receita. Chame-o com `false` em `on_dispose`.

## Resposta tátil

Chame `Haptic::Light.play()` no handler de um toque. Isso pede um impacto leve no iOS e `KEYBOARD_TAP` no Android. Use `Haptic::Selection.play()` quando o valor selecionado mudar. Peça a resposta uma vez por interação. Um drawer ou uma barra de abas com `.haptics(true)` já pedem a deles.

%%code 6%%

A vibração depende do hardware e dos ajustes de toque do dispositivo. Confira a intensidade em um celular de verdade.

## Barra de status

A barra do sistema no topo do celular mostra o relógio, o sinal e a bateria. As letras dela seguem a aparência clara ou escura. Escolha a cor delas quando a tela atrás da barra tiver outra cor, ou esconda a barra para uma imagem ou um vídeo em tela cheia.

%%code 7%%

| Chamada | A barra |
| --- | --- |
| `StatusBar::new().apply()` | segue a aparência |
| `StatusBar::new().light().apply()` | letras claras, para uma tela escura |
| `StatusBar::new().dark().apply()` | letras escuras, para uma tela clara |
| `StatusBar::new().hidden().apply()` | escondida |

A barra mantém em todas as telas o que foi aplicado por último. No Android, um deslize a partir da borda superior mostra por um momento uma barra escondida. Desktop e navegador não têm essa barra e ignoram a chamada.

## Seus próprios toasts

`device::toast` mostra uma linha com a aparência do sistema. Um `toaster()` mostra qualquer view e permite escolher de onde ela vem.

%%code 8%%

## Permissões

Declare em `Cargo.toml` o que o app usa. O [guia de permissões](permissions.md) lista todos os nomes e mostra como acrescentar qualquer outra entrada.

%%code 9%%

Sem a linha correspondente, `take_photo`, `locate` e `authenticate` respondem `Answer::Unsupported` nas plataformas da Apple, e o app não contém o código delas.
