<!-- english: 66a9e9a6812d -->
# Bindings do Android

O SDK do Android, o AndroidX e o Material, chamados a partir do Rust.

`platforms/android/rnkit-android-sdk` é gerado de `android.jar` por `tools/rnkit-codegen`. A base combinada das APIs 37.0 e 36 tem bindings para 99.485 de 99.559 declarações. As outras 74 são membros protegidos de classes finais, que nenhuma classe alcança. [`api.tsv`](../../platforms/android/rnkit-android-sdk/api.tsv) lista cada declaração com o nome em Rust ou com o motivo de não ter um, e fixa esses nomes para as próximas versões do SDK. Também marca as 2.319 declarações que só uma classe derivada alcança: membros protegidos e construtores de classes abstratas.

Use a coluna `since` com `rnkit_android_sdk::with_api(env, 30, || manager.get_current_window_metrics())`. A função verifica `SDK_INT` antes de entrar na closure e retorna `UnsupportedApi { required, actual }` em dispositivos mais antigos. Mantenha dentro da closure a busca de classes e a construção. Verificações de permissão, recursos opcionais e extensões do SDK são à parte. Chamadas diretas ao SDK continuam supondo que o membro existe.

Com a feature `android-os`, `api_version(env)` lê uma vez as versões maior e menor do SDK. Abaixo da 36, retorna a versão maior e zero. Use `with_api_range(env, (36, 1).., || ...)` para APIs acrescentadas na 36.1. Quando o SDK registra uma remoção, a coluna `removed` da tabela traz um limite superior exclusivo. Os bindings antigos de FingerprintManager, por exemplo, foram mantidos para `(23, 0)..(37, 0)`. A tabela registra as declarações dos dois JARs. Um dispositivo pode oferecer só uma parte delas.

Listeners de interface locais, instalados em factories de controles Android ou em closures de configuração, pertencem à view. Remover o controle ou desconectar a Activity os revoga. Um listener desanexado retorna o valor padrão do Java para o seu tipo de retorno. Proxies compartilhados, trabalho fora dessas closures e a tela lógica têm os próprios tempos de vida. `Subclass::state` agora retorna um guard que se desreferencia para o valor. Para comparar identidade, empreste `&*guard`. Implementações de argumentos JNI precisam cumprir o contrato unsafe de `Arg`. Locais temporários não podem escapar do frame JNI deles.


- Cada pacote Java com funções é uma feature do Cargo. São 297, o que mantém o crate abaixo das 300 que o crates.io aceita. Os tipos sempre compilam. Os membros compilam com a feature deles. Os três pacotes que só têm constantes, `android.telephony.ims.stub`, `dalvik.annotation.optimization` e `javax.xml`, não têm feature, e as constantes deles sempre compilam.
- Uma referência é o handle JNI: `&TextView` não tem wrapper nem contagem de referências. Use `global()` para conservá-la além da chamada nativa atual.
- Retornos `@NonNull` são `&T`, e os outros, `Option<&T>`. Exceções declaradas são um `Result`. As outras sobem até a fronteira e são lançadas de novo no Java. Com `catch`, você captura uma exceção antes disso.
- Cada uma das 1.099 interfaces tem um trait `_Impl` com `implement` e `implement_local`. As 477 com um único método abstrato também recebem uma closure por `from_fn` e `from_fn_local`. Uma pequena classe embutida e `java.lang.reflect.Proxy` transportam as chamadas, então um app não escreve nada em Java.
- Com a feature `extend`, o Rust estende cada uma das 2.114 classes que não são finais e têm construtor. O binding escreve a classe quando o app a pede, como arquivo dex no Android e como arquivo class em uma VM de desktop, e o Java a carrega da memória. Também aqui o app não escreve Java.

%%code 1%%

- `class` tem uma função para cada método que uma classe derivada pode sobrescrever, 20.521 ao todo, cada uma escrita para a classe que declara o método primeiro. O corpo recebe o valor Rust, o objeto e os argumentos. `this.above()` é o `super` do Java, e `this.protected()` traz os membros protegidos. Os construtores da classe base mantêm os nomes e recebem o valor Rust como argumento adicional.
- Um corpo não captura nada, porque o Java chama uma função simples. Tudo de que ele precisa está no valor Rust. Um corpo que captura não compila.
- O Java descarta o valor Rust depois de coletar o objeto. `extend` recebe um valor que qualquer thread pode usar. `extend_local` mantém o valor na thread que criou o objeto.
- Um método que uma classe intermediária tornou final não pode ter corpo: isso é um erro de tipo, e não um erro no dispositivo.
- A classe pode ter interfaces que a classe base não tem. `class.implement::<Checkable>()` fornece as funções dos métodos de `android.widget.Checkable`. Assim, uma lista marca uma linha escrita em Rust, e um adaptador escrito em Rust é `Filterable`.
- Um método sem corpo é recusado quando a classe é definida, com o nome dele: um método abstrato de uma classe base ou um método de uma interface acrescentada que não tem corpo padrão. O gerador lista esses métodos a partir da API pública, e o dispositivo diz se uma classe base já responde por algum.

%%code 2%%

É o próprio Android que cria os componentes do manifesto, a partir de um nome: uma Activity, um serviço, um receiver, um provider. Uma classe que o Rust escreve durante a execução não tem um nome que o Android consiga carregar, então é preciso que ele peça a classe ao Rust. Para isso, o manifesto indica a única classe Java deste repositório como factory dos componentes, e essa classe carrega a biblioteca Rust e consulta-a primeiro.

%%code 3%%

%%code 4%%

- `rust_native::android::activity` é a Activity de uma tela do kit. Ela mantém o estado da tela quando o Android substitui a Activity, como depois de uma rotação.
- [`Components.java`](../../platforms/android/rnkit-android-sdk/java/dev/rnkit/Components.java) é igual para todos os apps. Acrescente a pasta dele ao código Java do host. Um nome que o Rust não lista continua sendo uma classe do app, então componentes em Kotlin e em Rust podem conviver em um manifesto.
- O Android tem essa factory a partir da API 28. Nas APIs 26 e 27, os nomes que só o Rust responde não iniciam.
- Uma view indicada por um arquivo de layout e o objeto `Application` ainda são criados a partir de classes do app.

%%code 5%%

O terceiro comando roda os bindings de `java.*` em uma VM Java da máquina de build com `-Xcheck:jni`, incluindo as classes que o Rust estende e a macro `components!`. Sem um JDK, os testes informam isso e passam. O último comando gera o crate de novo e o compara com o do repositório. Gerar duas vezes produz os mesmos bytes, e os nomes são os mesmos sem a tabela de uma execução anterior.

## AndroidX e Material

O crate opcional [rnkit-android-libraries](../../platforms/android/rnkit-android-libraries) usa os mesmos handles JNI da plataforma. Ative a feature do Cargo do pacote que você chama, como `androidx-core-graphics` ou `com-google-android-material-color`. O AAR correspondente precisa estar no host Android. O contador de debug usa `androidx.core:core:1.18.0` e `com.google.android.material:material:1.13.0` para comparar chamadas geradas em Rust com chamadas em Kotlin. O manifesto de debug escolhe a factory de componentes do RNKit. Os dois APKs incluem o AndroidX RecyclerView 1.3.2 para o exemplo de histórico. As verificações opcionais dos bindings do Material só rodam no APK de debug.

O gerador lê cada `classes.jar` aninhado, confere a versão embutida do artefato, descarta donos sintéticos e restritos, visita as classes que os contêm e registra os níveis de `@RequiresApi`. As regras de visibilidade fixadas também excluem declarações Java ocultas e pontos de entrada internos do Kotlin encontrados nessas duas versões. Revise essas regras com os novos arquivos de código-fonte antes de atualizar qualquer das dependências. [LibraryVisibility.java](../../tools/rnkit-codegen/scripts/LibraryVisibility.java) lista as declarações Java marcadas com `@hide` sem executar a biblioteca.

A [tabela de bibliotecas](../../platforms/android/rnkit-android-libraries/api.tsv) contém 615 tipos (341 do Core e 274 do Material), 7.129 membros chamáveis ou só para subclasses, 107 implementações de interface e 198 classes com subclasses em Rust. As 83 features de pacote podem ser ativadas separadamente. Use `androidx-core` ou `material` para um grupo inteiro, e `extend` junto com o pacote dono para sobrescrever um método. Um host JNI independente precisa chamar `activity.register_class_loader()` antes do primeiro callback. A activity do kit instala o próprio carregador para você.

- Uma classe concreta cuja base é só parcialmente conhecida expõe apenas as sobrescritas que ela mesma declara. As 55 linhas marcadas com `declared` seguem essa regra. Bases abstratas com contratos incompletos e assinaturas que envolvem classes ocultas continuam indisponíveis. Cada linha não resolvida traz o motivo. Uma classe final ou sem construtor chamável não pode ter subclasses por esta API.
- A [hierarquia de dependências resolvida](../../tools/rnkit-codegen/src/android/libraries/references.tsv) fornece 62 tipos de referência. Ela preserva conversões como de MaterialButton para Button e para View. Não acrescenta nenhum binding de método de terceiros.
- O host Android de debug compara o [inventário de ABI](../../platforms/android/rnkit-android-libraries/abi.tsv) com as classes instaladas no APK. Nos emuladores de celular com API 36 e de tablet com 36.1, o teste resolveu todos os 7.129 descritores de membros e verificou 829 relações de atribuição. Testes de execução à parte cobrem a direção do texto, as cores, um botão do Material com uma sobrescrita em Rust, um callback de slider com tipo apagado e downcast verificado, e um pool do AndroidX com uma chamada à superclasse. O inventário não está no APK de release.
- Ao atualizar as dependências do host, gere de novo o snapshot de referências a partir do classpath de execução real do Gradle. Revise o diff antes de substituir o arquivo do repositório. O arquivo de classpath contém caminhos locais e fica em `target`.

%%code 6%%

%%code 7%%

## Uma tela em outro app

`rust_native::android::open(root, 0, view)` põe uma tela do kit em um `FrameLayout` de um app que não foi feito com o kit, como um de Expo ou de Kotlin. A função retorna uma chave. Repasse o botão de voltar a `system_back(env, key)`, que diz se a tela tinha para onde voltar, e chame `close(env, key)` quando a view sair.

Copie também os arquivos Kotlin que o kit acrescenta aos próprios apps. Escolher um arquivo e pedir uma permissão dependem de uma resposta da Activity, que aqui pertence ao outro app. Nesse caso, o kit acrescenta `dev.rnkit.RnkitResults`, um fragment sem view, e recebe a resposta ali. A Activity não precisa de nenhum código para isso.

Um pacote lê algo do sistema com `rust_native::android::with_context(|context| ...)`. A resposta é `None` antes de a primeira tela abrir e em qualquer thread que não seja a de interface.

## Dependências nativas e armazenamento

`rnkit check` e `rnkit build` configuram, para cada ABI do Android, o compilador C, o compilador C++, o archiver e o ranlib do NDK escolhido. As mesmas configurações valem para um build nativo durante o `rnkit dev`. Ferramentas definidas explicitamente são preservadas. Um `cargo check` simples, rodado fora da CLI, usa o ambiente que você fornecer. Veja o [guia do Android NDK para outros sistemas de build](https://developer.android.com/ndk/guides/other_build_systems).

O host Android fornece o contexto do aplicativo e empacota automaticamente a extensão `RnkitSecrets.kt`. No código Rust compartilhado, use o [armazenamento do dispositivo](../guide/device.md#native-storage).

Em instalações existentes com uma chave de banco de dados mais antiga, só ative a migração se o app antigo usava AES-GCM do Android Keystore com tag de 128 bits, e com o texto cifrado e o IV em Base64 guardados separadamente em SharedPreferences.

%%code 8%%

`store.database_key(slot, true)` só importa o valor quando o banco existente não tem chave no novo armazenamento. Uma chave antiga que falta ou não pode ser lida retorna um erro. A preferência original fica intacta. Bancos novos, chamadas comuns de `get` e `set` e outros sistemas operacionais ignoram essa opção.
