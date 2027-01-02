<!-- english: d5d0882bd968 -->
# Multiplayer

%%code 1%%

O comando abre um servidor e duas janelas no seu computador. Ande em uma e observe a outra.

## Quem decide

A partida que vale é a do servidor. O cliente mostra na hora o movimento do próprio jogador e corrige a posição se o servidor discordar. Os outros jogadores aparecem com um pequeno atraso, para que o movimento deles seja suave.

| Arquivo | O que há nele |
| --- | --- |
| `rules/src/lib.rs` | As regras. Servidor e clientes rodam o mesmo código. |
| `server/src/main.rs` | Quem pode entrar, o que cada jogador pode ver, o que é salvo |
| `src/multiplayer.rs` | A conexão, e como os outros são mostrados |

Para mudar o movimento, altere `Position::apply` nas regras. No servidor, deixe fora de `view` o que o jogador não deve ver, como um inimigo atrás da parede. O cliente não tem como mostrar o que nunca recebeu.

## Simule uma conexão ruim

%%code 2%%

O primeiro comando perde e atrasa pacotes, e o segundo derruba a conexão por um instante. Os dois rodam dois clientes sem janela e comparam o que cada um vê.

## Pela internet

%%code 3%%

O comando mostra um fingerprint e o que rodar no outro computador. As conexões usam QUIC com TLS 1.3, então tudo é criptografado. Para ser alcançado de fora, o servidor precisa de um endereço público ou da porta UDP 7777 aberta. Não há conexão direta entre os jogadores.

`server/data` guarda a chave secreta e todos os saves. Faça uma cópia e nunca a coloque em um repositório público. Se a chave se perder, os jogos já publicados não encontram mais o servidor.

| Quem identifica o jogador | Para quê | Use |
| --- | --- | --- |
| O dispositivo | Jogos pequenos sem conta | `Gate::devices()`, como em um projeto novo |
| Um ticket | Jogos com login próprio | Seu servidor de login o emite com `TicketKey::issue` |
| Um token existente | Serviços que já têm um | `Gate::default().check_with(..)` |

Nunca coloque o segredo de um `TicketKey` no jogo.

Quem perde a conexão mantém o lugar por 20 segundos e volta automaticamente. Uma conexão que envia dados demais é derrubada, e um único endereço não consegue ocupar toda a fila de login. Em um servidor aberto com chaves de dispositivo, defina `OnlineConfig::places`.

## Quantos jogadores

Em um teste em rede doméstica, 256 jogadores se moveram a 60 passos por segundo em um Mac mini com M4 durante 20 segundos. Ninguém caiu, e cada passo levou 1,35 ms no percentil 99. Mas as regras eram só de movimento. Meça o seu próprio jogo:

%%code 4%%

O multiplayer ainda não foi testado pela internet com muita gente, e ninguém de fora do projeto revisou a segurança. Planeje as duas coisas antes de um grande lançamento.
