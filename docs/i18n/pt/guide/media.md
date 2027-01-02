<!-- english: d2f213615e54 -->
# Vídeo, som e gravação

O pacote `rnkit-media` toca vídeos e sons e grava o microfone, com o player de cada plataforma.

| Plataforma | Player | Imagem | Gravador |
| --- | --- | --- | --- |
| iOS | `AVPlayer` | `AVPlayerViewController` | `AVAudioRecorder` |
| macOS | `AVPlayer` | `AVPlayerView` | `AVAudioRecorder` |
| Android | Media3 `ExoPlayer` | `PlayerView` | `MediaRecorder` |
| Windows | `MediaPlayer` | `MediaPlayerElement` | `MediaCapture` |
| Web | `<video>` | `<video>` | `MediaRecorder` |

%%code 1%%

## Tocar um vídeo

%%code 2%%

`player()` pertence à tela que o criou e para quando ela fecha. `load` abre o arquivo e espera. Use `Media::file(path)` para um arquivo no dispositivo.

| Chamada | |
| --- | --- |
| `play`, `pause`, `toggle` | `play` depois do fim começa de novo |
| `seek(seconds)` | |
| `volume(0.0..=1.0)` | Os navegadores do iPhone ignoram |
| `rate(0.25..=4.0)` | O tom da voz não muda |
| `repeat(true)` | Começa de novo no fim |

A imagem vem com os controles do sistema. `.controls(false)` os esconde para você usar os seus, e `bind_controls` e `bind_fit` acompanham um estado. Mostre cada player em um só lugar por vez.

## Tocar um som

Um som é um player sem `video`:

%%code 3%%

## Acompanhar o player

`status()` mantém uma view atualizada, cerca de quatro vezes por segundo durante a reprodução:

- `state`: `Idle`, `Loading`, `Playing`, `Paused`, `Ended` ou `Failed`
- `position`, `duration` e `buffered`, em segundos. `duration` é `None` antes de o arquivo abrir e em uma transmissão ao vivo
- `error`: o que o sistema disse. Serve para quem desenvolve, não para mostrar ao usuário

Os navegadores só tocam som depois de alguma ação do usuário. Antes disso, `error` traz o motivo e o player continua pausado.

## Gravar

%%code 4%%

%%code 5%%

`start` pede a permissão do microfone, se preciso, e retorna `MediaError::Denied` em caso de recusa. `status().level` vai de 0 a 1 e é atualizado cerca de dez vezes por segundo, para um medidor de nível. `cancel` descarta a gravação, e fechar a tela também.

O arquivo é AAC em um M4A, entre os arquivos temporários do app, então mova-o ou envie-o para conservá-lo. Em um navegador, `path` é um endereço `blob:` e `mime` informa o formato, que pode ser WebM.

No Windows, quem decide sobre o microfone são as configurações de privacidade do sistema. Se elas o recusarem, `start` retorna `MediaError::Denied`. `level` mostra o microfone padrão.

## Com o app em segundo plano

- **iOS**: o player pausa. A gravação é interrompida quando o sistema suspende o app.
- **Android**: o player pausa. Também pausa por uma ligação, por outro player e quando o fone é desconectado. O Android silencia o microfone de um app que continua em segundo plano.
- **macOS, Windows, Web**: o som continua.

Para as amostras do microfone, som produzido pelo app e vídeos a partir de pixels, veja [`rnkit-av`](./av.md).

Este pacote não inclui reprodução em segundo plano, controles na tela de bloqueio, legendas, um picture-in-picture próprio nem vídeos protegidos. Os arquivos que tocam dependem do sistema. MP4 com H.264 e AAC é a escolha segura. HLS toca no iOS, no macOS e no Android. No Windows e no navegador, teste antes o seu stream.
