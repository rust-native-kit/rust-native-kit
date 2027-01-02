<!-- english: f70e2170606b -->
# Som

Registre um arquivo WAV ou Ogg Vorbis em `assets.json` com o tipo `audio`. Selecione um objeto, escolha o som em **Project** e aperte **Assign**. Para uma cachoeira ou uma música de fundo, isso basta.

## Pelo código

%%code 1%%

Há cinco grupos: `Music`, `Effects`, `Voice`, `Ambience` e `Ui`. Cada um tem um volume próprio, que você pode oferecer no menu de opções. Até 32 sons tocam ao mesmo tempo. Passando disso, ficam os mais importantes e mais altos.

## Som posicional

Um som com posição fica mais baixo com a distância e vem do lado certo. Coloque um **Audio listener** na câmera ou no herói.

| Adicione | Para quê |
| --- | --- |
| Reverb zone | Um salão, uma caverna. **Decay** é o tempo até o eco sumir. |
| Sound zone, High cut 500 | Debaixo d'água |
| Sound zone, Low cut 400 e High cut 3000 | Um rádio, um telefone |
| Sound zone, Quieter by 0.6 while `voice` plays | Música que abaixa quando alguém fala |

Paredes podem abafar um som. Quem diz o que está no caminho é o seu jogo:

%%code 2%%

## Jogos de ritmo

`SongClock` segue o som que está sendo ouvido, e não o relógio do computador. `Lane` avalia se o jogador apertou no tempo certo.

%%code 3%%

Permita que o jogador ajuste o atraso dos fones de ouvido.
