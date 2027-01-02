<!-- english: 5382d01878a7 -->
# Placares e conquistas

O pacote `rnkit-scores` envia pontuações e conquistas ao Game Center, no iOS e no macOS, e ao Google Play Games, no Android. Windows, Linux e a web não têm um serviço assim, e ali toda chamada responde `ScoresError::Unsupported`. O mesmo acontece antes do macOS 12.

## Configurar

%%code 1%%

- **iOS, macOS**: ative o Game Center para o identificador e crie os placares e as conquistas no App Store Connect.
- **Android**: crie o jogo em Play Games Services, no Play Console, e informe ali a assinatura do build. Se você informa uma conquista em partes, torne-a incremental, com 100 etapas.

## Usar

%%code 2%%

Chame `sign_in` uma vez quando o jogo começar. Sem um usuário conectado, todas as outras chamadas respondem `ScoresError::SignedOut`, e o jogo continua. `show_board` e `show_achievements` abrem as páginas desenhadas pelo sistema.

A pontuação vem do dispositivo do jogador e, portanto, pode ser falsificada. Valide no seu servidor tudo o que tiver valor.
