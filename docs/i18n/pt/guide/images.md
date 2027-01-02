<!-- english: c92bd4926c8a -->
# Imagens

Como mostrar imagens empacotadas com o app ou baixadas da rede.

Declare os recursos públicos em `[package.metadata.rnkit.app]`, no Cargo.toml do app. Os caminhos são relativos à raiz do app.

%%code 1%%

%%code 2%%

Use exatamente a mesma grafia, as mesmas maiúsculas e barras normais nos dois lugares. Mantenha os caminhos dentro de `assets/`. O build recusa pastas e arquivos ocultos, links simbólicos, saídas duplicadas e arquivos acima de 16 MiB. Ele verifica as assinaturas de PNG, JPEG, GIF e WebP. A decodificação depende do host. Para maior portabilidade, prefira PNG ou JPEG sem animação. A verificação de assinatura não garante que a imagem seja válida. Se um recurso faltar ou não puder ser lido, o runtime deixa vazio o espaço reservado.

O RNKit copia os arquivos listados para `rnkit-images/` com nomes portáveis. O componente de imagem decodifica sob demanda e compartilha as entradas decodificadas até a remoção, a falta de memória ou a limpeza explícita do cache. Apps nativos usam os recursos empacotados sem precisar de permissão de rede. O build da web mantém as imagens separadas do Wasm. Sirva o site inteiro, incluindo `rnkit-images/`, a partir de uma única origem. O nome de um recurso vem do caminho dele. Ao trocar o conteúdo no mesmo caminho, revalide os arquivos ou use um nome com versão. No primeiro acesso, o navegador precisa que o site sirva a imagem.

A [verificação de imagens offline](../../scripts/pictures/README.md) mostra como inspecionar uma versão e testar a mesma tela em vários hosts.

## Imagens dentro de um pacote

Um pacote de biblioteca pode trazer as próprias imagens. Todo app que depende dele as inclui sem copiar arquivos. Liste-as no Cargo.toml do pacote, e não em `app`:

%%code 3%%

No código do pacote, use `asset!` para indicá-las. Ele aponta para a pasta `assets/` do próprio pacote, então o mesmo caminho no app ou em outro pacote nunca entra em conflito.

%%code 4%%

O build segue as dependências normais do app, incluindo pacotes do crates.io, e faz as mesmas verificações das imagens do app. Mantenha `assets/` entre os arquivos publicados. O Cargo já inclui a pasta, a menos que o pacote defina `include` ou `exclude` de um jeito que a deixe de fora. No código do próprio app, continue usando `image("assets/...")`.

## Imagens da rede

%%code 5%%

Por padrão, uma imagem reserva um espaço de 48 × 48. Para um quadrado de outro tamanho, use `.size(40)`, por exemplo. `Cover` centraliza e recorta o conteúdo, enquanto `Contain` mostra a imagem inteira. Use `image(move || url.get())` com uma string reativa para atualizar o controle existente. Imagens indisponíveis deixam o espaço vazio. Se a imagem transmite alguma informação, dê a ela um rótulo de acessibilidade.

## Enquanto a imagem carrega e quando falha

`.on_load` avisa quando a imagem chegou (`true`) ou não pôde ser carregada (`false`): sem rede, arquivo inexistente ou um arquivo que não é imagem. Enquanto isso, mostre o que quiser.

%%code 6%%

O handler é chamado uma vez para cada origem, mesmo que a imagem já tenha sido carregada antes ou venha com o app. Se a origem é reativa, zere o seu estado ao trocá-la.

- No Android, o app precisa da permissão de rede: `internet = true` em `[package.metadata.rnkit.permissions]`, no Cargo.toml. Veja [Permissões](permissions.md). Um app novo com host Android já tem essa linha. Sem ela, toda imagem da rede falha, e o log diz qual linha falta.
- Para uma imagem pública estática, forneça uma URL HTTPS absoluta. Durante o desenvolvimento, o componente também aceita HTTP em `127.0.0.1` e `localhost`, se a política do host permitir. O navegador aceita URLs blob e exige CORS para buscar em outras origens. Esta API não tem cabeçalhos de requisição personalizados. Use URLs com versão para conteúdo que muda.
- O [pool em Rust](../../crates/rnkit-image/src/pool.rs) compartilha downloads e decodificações pendentes por URL, tamanho em pixels e ajuste, em cada thread de interface. Remover o último binding pede o cancelamento. Resultados atrasados não conseguem atualizar uma célula reciclada. Listas nativas podem manter o binding de uma linha carregada com antecedência ou vista há pouco.
- O cache padrão de imagens decodificadas guarda até 32 MiB e 256 entradas por thread de interface. Entradas HTTP seguem um `max-age` explícito, limitado a cinco minutos, e excluem `private`, `no-cache` e `no-store`. Controles ativos, buffers temporários do decodificador e o cache HTTP consomem memória adicional. Apple e Android configuram caches HTTP em disco de 64 MiB. Windows e navegadores usam o cache HTTP do sistema. O reaproveitamento entre aberturas do app depende dos cabeçalhos do servidor e da política do host.
- A Apple usa miniaturas do ImageIO, o Android usa ImageDecoder ou BitmapFactory com amostragem, e o WinUI usa o Windows Imaging Component. O navegador desenha um ImageBitmap assíncrono em um canvas do tamanho do dispositivo e libera o bitmap. Por um momento, ele pode decodificar a origem em resolução completa. Para originais grandes, sirva arquivos em tamanho de miniatura.
- Em hosts Android personalizados, inclua [RnkitImages.kt](../../platforms/android/rnkit-android/kotlin/dev/rnkit/RnkitImages.kt), `android.permission.INTERNET` e `com.squareup.okhttp3:okhttp:4.12.0`. Em um host WinUI personalizado, inclua [RnkitImage.cs](../../platforms/windows/rnkit-windows/RnkitImage.cs) e chame `RnkitImage.Install(module, window)` no dispatcher antes de montar, junto com `RnkitList.Install(module)` para listas. O exemplo usa o caminho de controle em Rust nos dois sistemas.

Use `rust_native::image_cache()` na thread de interface para controlar o reaproveitamento. `stats()` informa os bytes decodificados, o limite, o número de entradas e as requisições pendentes. `set_budget(bytes)` remove na hora as miniaturas usadas há mais tempo, se for preciso. Zero desativa o reaproveitamento. `clear()` preserva o limite. Requisições iniciadas antes de uma limpeza podem atualizar views montadas sem encher de novo o cache que foi limpo.

A primeira requisição se conecta aos [avisos de memória do iOS](https://developer.apple.com/documentation/uikit/uiapplication/didreceivememorywarningnotification), aos [eventos de pressão do macOS](https://developer.apple.com/documentation/dispatch/dispatchsource/makememorypressuresource%28eventmask%3Aqueue%3A%29) ou aos [callbacks de memória do Android](https://developer.android.com/reference/android/content/ComponentCallbacks2). Pressão de aviso ou crítica no macOS, um aviso no iOS ou um app Android que esconde a interface liberam as imagens reaproveitáveis. Views ativas ficam com as suas. Windows e navegador oferecem os mesmos controles explícitos de cache.

Rode `cargo test --locked -p rnkit-image` para os [testes de pool e de quadros](../../crates/rnkit-image/tests/pipeline.rs). Para rodar o [exemplo de 100.000 linhas](../../examples/counter/src/lib.rs), inicie `python3 examples/counter/photos.py` na máquina que atende o endereço de loopback do app. Ele serve 16 PNGs gerados na porta 18637 e atrasa o primeiro de propósito. Cada par de linhas vizinhas usa a mesma URL. Swap muda só a primeira imagem. Mid, End e Back exercitam a reciclagem.

| Host | Rode com o servidor de teste ativo |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_history` |
| Simulador de iOS | Abra o Counter com o argumento `-photos` no Xcode. |
| Android debug | Rode `adb -s emulator-5554 reverse tcp:18637 tcp:18637` e depois `python3 examples/counter/hosts/android/check.py emulator-5554 --photos`. Para uso interativo, abra CounterActivity com `--es screen photos`. Depois dos testes, remova o mapeamento com `adb -s emulator-5554 reverse --remove tcp:18637`. Só o exemplo de debug permite HTTP para 127.0.0.1. |
| Windows | Rode o exemplo WinUI com `--photos --check` em uma sessão de desktop interativa. |
| Web | Abra [a tela de fotos](http://127.0.0.1:4173/#photos) depois do [build do navegador](../counter.md#browser). Os testes no Chromium iniciam um servidor HTTP à parte para verificar decodificação, requisições compartilhadas, cancelamento e reaproveitamento de linhas em 50.000 URLs distintas. |

As [sondas de desempenho da lista de fotos](../../examples/counter/bench/README.md) comparam abrir, rolar e fechar a mesma lista com código direto da plataforma.
