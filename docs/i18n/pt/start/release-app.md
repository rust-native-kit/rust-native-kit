<!-- english: 81c4fc80910a -->
# Publicar um app

Como assinar um app para as lojas ou para distribuir por conta própria, e o que conferir antes do envio.

## Confira antes

%%code 1%%

O comando aponta o que a loja recusaria ou os usuários estranhariam: o identificador do projeto de exemplo, o ícone do kit, uma chave que falta ou uma variável que ainda aponta para o seu computador. As linhas com `!` são recomendações, e as com `✗` impedem a publicação. Enquanto houver alguma dessas, o comando termina com erro.

Se você usa ambientes, informe qual vai publicar: `rnkit doctor ios --release --env staging`.

## Aumente a versão

%%code 2%%

`version` é a versão que os usuários veem. `build` conta os envios, e a loja só aceita cada número uma vez. Veja [Configurações do app](settings.md#identifier-and-version).

## Assine

%%code 3%%

Sem `--signed`, a saída continua sem assinatura, como antes.

### iOS

%%code 4%%

O Xcode assina o app e cria o certificado ou perfil que faltar. Entre na sua conta uma vez no Xcode, em Settings, Accounts. Em um servidor, forneça uma chave do App Store Connect:

| Variável | Valor |
| --- | --- |
| `RNKIT_APPLE_KEY` | Caminho do arquivo `.p8` |
| `RNKIT_APPLE_KEY_ID` | ID da chave |
| `RNKIT_APPLE_KEY_ISSUER` | Emissor da chave |

Envie o `.ipa` com o [Transporter](https://apps.apple.com/app/transporter/id1450874784). O RNKit não envia nada.

Todo build de iOS contém um [manifesto de privacidade](https://developer.apple.com/documentation/bundleresources/privacy-manifest-files) com as funções do sistema que o kit usa. Acrescente o que o seu app coleta, com os nomes da Apple:

%%code 5%%

Um `PrivacyInfo.xcprivacy` no projeto Xcode do host substitui o gerado.

### Android

Crie a chave de upload uma única vez e guarde uma cópia: o Google Play só aceita os envios seguintes com ela.

%%code 6%%

%%code 7%%

A senha nunca é gravada em arquivo. Defina `RNKIT_ANDROID_STORE_PASSWORD` e, se a chave tiver senha própria, `RNKIT_ANDROID_KEY_PASSWORD`. Um host que define `signingConfig` por conta própria também funciona: nesse caso, não inclua a tabela. Nos dois casos, o RNKit verifica a assinatura do resultado.

### macOS

Para um app fora da App Store, indique um certificado Developer ID dos que aparecem em `security find-identity -v -p codesigning`:

%%code 8%%

A Apple também precisa verificar o app. Sem isso, o macOS mostra um alerta a quem abre o app. Salve a conta com `xcrun notarytool store-credentials notes` e faça o build com `RNKIT_NOTARY_PROFILE=notes`. O RNKit espera a resposta e a anexa ao app.

### Windows

%%code 9%%

O Partner Center mostra os três valores. A Microsoft Store assina o pacote ela mesma, então ali basta um MSIX sem assinatura. Para outros downloads, defina `RNKIT_WINDOWS_CERTIFICATE` com um arquivo `.pfx` cujo titular seja o `publisher`, e `RNKIT_WINDOWS_CERTIFICATE_PASSWORD` com a senha dele.

## Guarde os símbolos

A cada versão publicada, copie o dSYM do iOS, o `mapping.txt` do Android e a biblioteca com símbolos. Sem eles, é difícil ler um [relatório de falhas](../guide/crashes.md).
