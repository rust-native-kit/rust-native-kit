<!-- english: 77bd63934e30 -->
# Fontes

Como usar fontes próprias e ajustar a altura de linha e o espaço entre letras.

Liste os arquivos de fonte em `[package.metadata.rnkit.app]`, no Cargo.toml do app, com caminhos relativos à raiz do app.

%%code 1%%

No código, indique a fonte pelo nome da família. O arquivo é escolhido pelo peso do texto.

%%code 2%%

O build lê a família e o peso de cada arquivo e os mostra:

%%code 3%%

Use a família que aparece nessa linha. É a família tipográfica da fonte, a mesma para os arquivos mais leves e mais pesados. O nome do arquivo não importa.

Uma família que o app não lista é uma fonte do sistema, como `Georgia`. Se nem o app nem o sistema tiverem a família, o texto usa a fonte padrão da plataforma.

## Altura de linha e espaço entre letras

%%code 4%%

Os dois são em pontos e funcionam com qualquer fonte, mesmo sem `.font(...)`. Um espaço negativo aproxima as letras.

## Sublinhado e riscado

`.underline()` desenha uma linha embaixo das letras, e `.strikethrough()` uma linha por cima delas. Os leitores de tela não anunciam nenhuma das duas. Se o risco indica que algo não vale mais, diga isso também em palavras.

## Regras para os arquivos

- Use arquivos TrueType ou OpenType com uma só fonte: `.ttf` e `.otf`. Coleções (`.ttc`) e fontes da web (`.woff2`) são recusadas.
- Os arquivos ficam em `assets/` e podem ter até 32 MiB.
- Cada peso e inclinação de uma família tem um só arquivo. O build recusa um segundo arquivo com a mesma família, peso e inclinação.
- Um texto com um peso que a família não tem usa o peso mais próximo.

## Onde ficam as fontes depois do build

O RNKit copia os arquivos para `rnkit-fonts/` com nomes que indicam a família e o peso.

| Plataforma | Como o app encontra uma fonte |
| --- | --- |
| iOS | `UIAppFonts` no Info.plist |
| macOS | `ATSApplicationFontsPath` no Info.plist |
| Android | `assets/rnkit-fonts/` |
| Windows | `rnkit-fonts/` ao lado do programa |
| Web | `rnkit-fonts.css` com um `@font-face` para cada arquivo |

Não escreva `UIAppFonts` nem `ATSApplicationFontsPath` na tabela de plist do Cargo.toml. Quem os escreve é o build.

Na web, sirva `rnkit-fonts/` e `rnkit-fonts.css` com o resto do site. Até o arquivo carregar, o texto aparece com a fonte alternativa.

## Fontes dentro de um pacote

Um pacote de biblioteca lista as fontes dele em `[package.metadata.rnkit]`. Todo app que depende do pacote as recebe.

%%code 5%%

O código do pacote e o do app usam o mesmo nome de família.

## Licenças

Ao incluir uma fonte no app, você está distribuindo uma cópia dela. Confira se a licença da fonte permite incluí-la em um aplicativo.
