<!-- english: 6c07e18700e8 -->
# Relatórios de falhas

Descubra o que deu errado em um app que já está nas mãos dos usuários. Acrescente `"crash"` às features de `rust-native-kit`.

%%code 1%%

`send_report` é a sua própria [função de API](api-functions.md). Nada é enviado automaticamente, e os relatórios ficam no dispositivo até você chamar `forget`. São guardados os 20 mais recentes.

| | Panic no Rust | Falha fora do Rust | O app não responde |
| --- | --- | --- | --- |
| iOS, macOS | sim | sim, do MetricKit | sim |
| Android | sim | sim, a partir do Android 11 | sim, a partir do Android 11 |
| Windows | sim | não | não |
| Web | sim | erros de scripts | não |

- `kind` é `Panic`, `Native`, `Hang` ou `Script`. Um panic ao qual o app sobreviveu, como em uma tarefa que falhou, também é informado.
- O sistema só informa uma falha nativa em uma abertura posterior, e o relatório da Apple pode demorar um pouco depois dela. Consulte `pending` de novo mais tarde ou na próxima abertura.
- No Android, um panic que encerrou o app pode aparecer duas vezes: uma pelo Rust e outra pelo sistema.
- A mensagem de um panic pode conter dados do seu app. Revise as suas mensagens para não enviar dados pessoais a um servidor, e declare os dados de falhas nas informações de privacidade das lojas.

## Ler um trace

Um app publicado não contém nomes. Cada linha traz o arquivo e o endereço dentro dele:

%%code 2%%

Procure o endereço nos símbolos do mesmo build. Nos sistemas da Apple, use `atos -o App.app.dSYM/Contents/Resources/DWARF/App -arch arm64 -offset 0x1a2b3c`. No Android, use `llvm-symbolizer --obj=<unstripped library> 0x1a2b3c`.
