<!-- english: 62cf0fdf916c -->
# Traduções

Mostre o app no idioma do usuário. Ative a feature em `Cargo.toml`:

%%code 1%%

Coloque em `locales` um arquivo para cada idioma:

%%code 2%%

%%code 3%%

Cada entrada vira uma função:

%%code 4%%

- Chame `words()` na tela e as entradas em closures. Assim o texto muda junto com o idioma.
- Se uma entrada não existe ou falta um argumento, o código não compila. O mesmo acontece se um arquivo de idioma tem uma entrada, ou um nome entre chaves, que não está no idioma base.
- Quando falta uma tradução, aparece o texto do idioma base. Ele é `en` ou o que você indicar: `translations!("locales", base = "ko")`.
- Uma tabela com `other` é um plural. As formas são `zero`, `one`, `two`, `few`, `many` e `other`, e `count` escolhe uma delas pelas regras do idioma.
- Os nomes dos argumentos vêm em ordem alfabética, depois de `count`. Para escrever chaves, use <span v-pre>`{{`</span> e <span v-pre>`}}`</span>.
- `pt-BR` usa `pt-BR.toml`, depois `pt.toml`, depois outra região do português e, por fim, a base.

## Escolha de idioma no app

%%code 5%%

O app guarda a escolha. Uma segunda janela que já esteja aberta só muda de idioma na próxima vez que o app abrir.

Com `languages` em `Cargo.toml`, os ajustes do iOS e os do Android 13 ou mais recente permitem escolher um idioma só para este app, e ele segue essa escolha automaticamente.
