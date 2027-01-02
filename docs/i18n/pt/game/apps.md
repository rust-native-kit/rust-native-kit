<!-- english: 75145d672acf -->
# Um jogo dentro de um app

Um jogo pode ser só mais uma view em um app do [Rust Native Kit](/), ao lado de botões e listas comuns.

%%code 1%%

Use `--dry-run` para ver antes o que vai mudar. Suas telas não são alteradas.

%%code 2%%

- O jogo começa quando a view aparece e termina quando ela some.
- Ele pausa quando o app vai para segundo plano e depois continua de onde estava.
- Se a cena pode falhar ao carregar, use `try_game_view` e mostre uma mensagem nesse caso.
- A view pode desenhar o tempo todo, só quando algo muda ou nunca. Um jogo de tabuleiro à espera de uma jogada não precisa esquentar o celular.

No iPhone, no Android, no macOS e no Windows, a view é desenhada direto na GPU, sem navegador.
