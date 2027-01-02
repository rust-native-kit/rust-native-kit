<!-- english: ee5f4dad9e09 -->
# Comandos

Todos começam com `rnkit game`. Na pasta de um projeto, eles já usam esse projeto. Fora dela, passe `--project PATH`. Acrescente `--help` para ver todas as opções.

| Comando | O que faz |
| --- | --- |
| `init NAME` | Cria um projeto. `--dimension 3d`, `--player`, `--touch`, `--tiles`, `--landscape`, `--hz 120` |
| `add` | Adiciona a engine a um app |
| `run` | Roda a cena salva |
| `rnkit studio` | Abre o editor. `--with-game` inclui o seu código Rust, `--check` verifica a cena sem janela. |
| `level NAME` | Adiciona uma cena. `--from main` copia uma; sem nome, lista todas. |
| `test` | Roda os testes. `--input-script FILE` reproduz comandos gravados do jogador. |
| `doctor` | Encontra o que falta ou está errado. `--target android`, `--json` |
| `build` | Gera um app. `--target macos`, `windows`, `ios`, `ios-sim`, `android` |
| `profile` | Mede os quadros |
| `report` | Mostra e compara medições |
| `sync` | Atualiza `Cargo.lock` depois de uma mudança em `Cargo.toml` |
| `import` | Lê um mapa do Tiled ou do LDtk |
| `tiles` | Grava uma camada grande de tiles em um arquivo lido aos poucos |

## As ferramentas

O editor e o empacotador são programas separados. Quando um comando precisa de um deles pela primeira vez, ele é baixado do crates.io e instalado em `~/.rnkit/tools`. Cada versão do `rnkit` tem as suas próprias ferramentas, então projetos antigos continuam funcionando. Defina `RNKIT_HOME` para guardá-los em outro lugar.

## Atualizar

%%code 1%%

Depois, mude a versão de `rnkit-game` em `Cargo.toml` para o mesmo número e rode `rnkit game sync` e `rnkit game test`.
