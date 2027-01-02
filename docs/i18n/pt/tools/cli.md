<!-- english: 775bf9117d23 -->
# Linha de comando

| Comando | O que faz |
| --- | --- |
| `rnkit init my-app` | Cria um app |
| `rnkit doctor` | Mostra o que cada plataforma exige e se oferece para instalar o que falta |
| `rnkit devices` | Lista celulares, simuladores e emuladores |
| `rnkit dev ios` | Executa o app e o recarrega quando você salva. Veja as [teclas](../start/run.md#keys-while-rnkit-dev-runs) |
| `rnkit run ios` | Executa o app uma vez |
| `rnkit build ios` | Gera um build de release |
| `rnkit build ios --ios-device --signed` | Gera e assina um build para uma loja. Veja [Publicar um app](../start/release-app.md) |
| `rnkit doctor ios --release` | Verifica o que uma loja exige |
| `rnkit dev ios --env dev` | Usa um [ambiente](../start/settings.md#environments). Funciona com todos os comandos |
| `rnkit test` | Roda os testes |
| `rnkit devtools` | Abre o [DevTools](../devtools.md) para o app em execução |
| `rnkit look` | Lista o que o app em execução mostra. `--picture screen.jpg` salva uma imagem |
| `rnkit press "Save"` | Aperta um botão do app em execução e diz o que mudou |
| `rnkit logs` | Mostra o que o app em execução imprimiu |
| `rnkit ai` | Prepara o app para [assistentes de IA](../start/ai.md) |
| `rnkit target add web` | Adiciona uma plataforma a um app |
| `rnkit upgrade` | Atualiza de uma vez a CLI, o app, os crates do mesmo repositório e os projetos nativos. Use `--check` para ver o que está desatualizado. Veja [Atualizar para a 0.4](../start/upgrade). |
| `rnkit clean` | Mostra quanto espaço os arquivos de build ocupam e pergunta se pode apagá-los |

Acrescente `--help` a qualquer comando para ver as opções dele.

## Para editores, scripts e CI

Pesquise a API e leia informações do projeto a partir de um editor, de um script ou da CI.

%%code 1%%

Use `rnkit api --summary` para examinar os catálogos nativos. Um relatório de um alvo específico mostra os principais motivos para a falta de caminhos em Rust. O JSON inclui `byKind`, `unboundReasons` com uma linha de exemplo do código-fonte e uma contagem separada, `calls`, de métodos, construtores, funções, setters, acesso por índice ou nome, operadores e subscripts. Tipos, propriedades gerais, campos e regras de herança continuam em `rows`. Uma classe final, por exemplo, pode ter um construtor público mesmo sem aceitar subclasses. Um mapeamento identifica um caminho em Rust. Faça um build do alvo e execute a sua chamada para confirmá-la no sistema escolhido. As camadas se sobrepõem, sobretudo Swift e cabeçalhos da Apple, ou membros da web e suas sobrecargas. Mantenha os totais separados.

A CLI monta o índice comum a partir da fachada pública em Rust. Um resultado pode incluir a assinatura em Rust, as configurações de compilação condicional, exemplos correspondentes e a linha em que o host escolhido cria um controle. Em nomes com sobrecarga, confira o tipo a que pertencem e a declaração. Os links de exemplo só procuram pelo nome e não levam em conta o tipo em que o método é chamado.

A consulta nativa lê as tabelas do repositório para um alvo. Se o checkout usado para compilar a CLI mudou de lugar, aponte `--kit-path` para um checkout confiável do kit. A opção `--simulator` aplica as diferenças de Swift do iOS. Uma declaração mapeada tem um binding na tabela. Um resultado para revisão tem um candidato cuja sobrecarga precisa ser conferida. Uma declaração sem binding traz o motivo informado pelo gerador. A disponibilidade em execução ainda depende do dispositivo, do sistema e das features ativadas, e o resultado JSON mantém essa situação separada. Use `--limit` e a posição `next` retornada para avançar pelas páginas de uma busca.

Com um app RNKit selecionado, confira `lock.status` em `rnkit api --json` e `rnkit context --json`. Uma versão travada diferente ou ambígua também gera um aviso no terminal. A CLI descreve a própria versão da API comum. Uma string de versão igual não revela diferenças entre checkouts locais.

Uma busca sem resultados na primeira página pode retornar até três sugestões de grafia, com a posição no código-fonte. Experimente `rnkit api Button.on_perss` e depois procure `Button::on_press`. As sugestões não entram na contagem de resultados, que continua em zero. As dicas de grafia nativas usam um prefixo seletivo e só incluem candidatos mapeados.

## Descobrir chamadas de rede

%%code 2%%

Os resultados de rede incluem `features`, um link para o `guide`, a assinatura e as condições. Os pontos de entrada comuns trazem também uma expressão `usage`. Antes de usar uma API opcional, confira o manifesto Cargo do app atual. A [inspeção de rede](../devtools.md#network) lê os metadados do host de debug, sem precisar de uma sessão do profiler.

## Consultar um projeto a partir de um editor ou da CI

%%code 3%%

- `context` lista os alvos configurados, os caminhos dos hosts escolhidos e as versões de `rust-native-kit` encontradas no Cargo.lock. Se houver várias, aparecem juntas. A varredura lê os metadados e os nomes de arquivo do app, ignora links simbólicos e saídas de build e limita a lista a 128 arquivos. Nunca compila código. Antes de confiar nos resultados, confira `truncated` e o `source` do lock.
- `doctor` valida as configurações do projeto e informa as ferramentas de cada alvo. Cada entrada de `checks` tem `name`, `suggestion` e `required`. `buildsHere` é false para uma plataforma que precisa de outro sistema operacional, e isso só conta como falha se você selecionar essa plataforma. Acrescente `--tools` para falhar quando faltarem ferramentas, ou `--install` para instalá-las sem perguntar. Use `--target ios --ios-device` para o SDK de dispositivo. A presença das ferramentas, sozinha, não garante a compatibilidade do compilador nem que tudo esteja pronto para assinar.
- Quando a verificação de tipos falha, `check --json` pode informar até 32 códigos do compilador, com a posição relativa no código e links de explicação. O comando comum mostra o diagnóstico completo.
- `build --json` informa o alvo, a triple do Rust, a etapa, o tempo decorrido e o caminho relativo do artefato. `check --release` e `build --release` recusam dependências de desenvolvimento do RNKit ativas, inclusive as indiretas. Builds que gravam no mesmo host de plataforma rodam um depois do outro.
- `test --json` informa as contagens do harness de testes padrão do Rust e, à parte, o resultado do build do host. As contagens de um harness personalizado podem não estar disponíveis. Um filtro que não encontra nenhum teste padrão falha com `NO_MATCHING_TESTS`.

Esses comandos JSON escrevem um único resultado em stdout. Confira o código de saída do processo. As ferramentas de build podem escrever progresso ou diagnósticos em stderr.
