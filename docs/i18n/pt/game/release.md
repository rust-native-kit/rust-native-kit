<!-- english: ec291bbbf936 -->
# Publicar um jogo

%%code 1%%

O build para Windows é feito no Windows, e o de iPhone e Mac, em um Mac. `--target ios-sim` é para o simulador. `rnkit game doctor --target android` mostra o que falta, sem você precisar esperar um build.

## Em game.json

%%code 2%%

- **icon** é um PNG de 1024 × 1024 sem transparência.
- **build** precisa aumentar a cada envio para uma loja.
- **orientation** é `landscape`, `portrait` ou `any`.
- **android** cria um pacote que pode usar compras, placares, controles e vibração. Projetos novos já vêm com ele. As chaves são as mesmas de [um app](/start/settings).

O build de iPhone inclui um arquivo de privacidade que declara que nenhum dado é coletado. Se o seu jogo coleta algum, coloque o seu próprio `PrivacyInfo.xcprivacy` no projeto.

## Compras

Liste o que você vende em um arquivo do tipo story. Os nomes são os ids dos produtos na loja.

%%code 3%%

[Compras no app](/guide/store) descreve o pacote que se comunica com as lojas. Para cada compra que chega:

1. Espere se ela estiver `pending`.
2. Chame `progress.deliver(&book.story, &purchase.product, &purchase.id)`. Cada compra é entregue uma única vez, mesmo que a loja avise duas vezes.
3. Salve. Só então avise a loja com `finish`, ou com `consume` para algo que pode ser comprado de novo.

Valide os itens caros em um servidor seu.

## Placares

[Placares e conquistas](/guide/scores) trata do Game Center e do Google Play Games.

## O que já foi testado

| | Situação |
| --- | --- |
| Mac (Apple silicon) | Jogos, Studio, pacotes |
| Windows com Direct3D 12 | Jogos, Studio, pacotes |
| iPhone 17 | Jogos independentes e dentro de um app, a 60 e 120 quadros por segundo |
| Android | Só no emulador. Ainda não em um celular. |
| Linux | Servidores e ferramentas. Não há pacote para jogadores. |
| Web | Não compatível |

Alguns recursos estão escritos e compilam, mas ainda não foram testados na prática: a vibração de controles e as compras e placares de um jogo publicado em uma loja. Também não há ainda um pacote para anúncios.

Há um problema em aberto: o iPhone reiniciou sozinho uma vez, durante horas de testes em janeiro de 2027. Não sabemos a causa, e não voltou a acontecer.

A engine é nova. Os nomes da API em Rust ainda podem mudar, e cada mudança é avisada no [changelog](https://github.com/rust-native-kit/rust-native-kit/blob/main/CHANGELOG.md).
