<!-- english: b4798b1bc65a -->
# O que continua compatível

O que continua funcionando quando você atualiza para uma versão mais nova.

O Rust Native Kit ainda não chegou à 1.0. Versões de uma mesma linha, como 0.4.0 e 0.4.7, são compatíveis: um app feito para a linha compila com todas as versões seguintes dela. Uma linha nova, como a 0.5, pode mudar a API, e o [guia de atualização](./upgrade) dela lista cada mudança. Da 1.0 em diante, a linha é o primeiro número.

## O que está garantido

- Todos os itens documentados de `rust-native-kit`, as features e os nomes do prelude. Um nome só entra no prelude em uma linha nova, porque poderia esconder um módulo do seu app.
- Os itens documentados de `rnkit-test` e dos pacotes que você mesmo adiciona, como `rnkit-media`.
- As configurações de `Cargo.toml` em `[package.metadata.rnkit]`.
- Os comandos e opções do `rnkit` e os campos da saída JSON. Novos campos podem surgir.
- As funções que os arquivos em `hosts` chamam. [`rnkit upgrade`](./upgrade#native-projects) faz o merge das mudanças nesses arquivos.
- A ponte entre um app publicado e as [atualizações](../ota) dele.

## O que não está garantido

- Itens que não aparecem na documentação, `__private` e pacotes que só o próprio kit usa.
- Os bindings gerados das plataformas. Eles acompanham os SDKs da Apple, do Google, da Microsoft e da web.
- A aparência de um controle nativo. Quem decide e muda isso é o sistema.
- O texto de mensagens e logs.

## Tipos que podem crescer

Tipos como `Permission` são `non_exhaustive`: uma versão futura pode acrescentar um valor. Ao fazer um `match` neles, inclua um braço `_`.

%%code 1%%

## Remoção

Antes de ser removido, um item fica marcado como deprecated por pelo menos uma linha, e o compilador indica o substituto.

## Como isso é verificado

A cada push, a API pública é comparada com a da última versão publicada, e os apps de exemplo dessa versão são compilados e testados com o código novo. O código Rust desta documentação também é compilado. Veja as [verificações](../../.github/workflows/checks.yml).
