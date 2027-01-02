<!-- english: c25815b49d5c -->
# Páginas web no app

O pacote `rnkit-webview` mostra uma página web ou o seu próprio HTML como parte de uma tela, com a web view de cada plataforma.

| Plataforma | View |
| --- | --- |
| iOS, macOS | `WKWebView` |
| Android | `android.webkit.WebView` |
| Windows | `WebView2` |
| Web | Um `<iframe>`, com menos recursos. Veja [Em um navegador](#in-a-browser) |

Se a ideia é só abrir um site, `device::open_link` basta, sem nenhum pacote. O Google não permite fazer login nele dentro de uma web view.

%%code 1%%

## Mostrar uma página

%%code 2%%

Uma página não tem tamanho próprio, então defina o da view. A origem é uma função: quando muda um estado lido nela, a view carrega a nova página. `WebSource::html(html)` mostra HTML do app, e `.base(url)` define de onde partem os links relativos.

`page` é um valor pequeno que você copia para os handlers. Ele tem `back`, `forward`, `reload` e `stop`, que retornam `WebError::NotShown` enquanto a view não está na tela.

## Acompanhar a página

| `WebEvent` | Quando |
| --- | --- |
| `Started { url }` | Uma página começa a carregar |
| `Finished { url, back, forward }` | Ela terminou de carregar. Os dois booleanos dizem se dá para voltar ou avançar |
| `Failed { url, message }` | A página em si não carregou. Uma imagem que falta não gera esse evento |
| `Title(text)` | O título mudou |
| `Message { text, origin }` | A página enviou uma mensagem |
| `Outside(url)` | Um link que a regra manda abrir fora |

## Quais links abrem dentro do app

- Com `Links::all()`, todos os endereços da web abrem na view. É o padrão.
- `Links::only(["example.com", "*.example.com"])` só abre na view esses hosts. `*.` cobre os subdomínios, mas não o próprio host.
- `.report_only()` entrega os outros links a você como `WebEvent::Outside`, sem abri-los.

Um link fora da regra abre no navegador quando começa com `http`, `https`, `mailto`, `tel` ou `sms`. Os outros endereços só geram o evento, porque uma página poderia usá-los para abrir qualquer app. Um link que pede uma janela nova abre na mesma view.

## Conversar com a página

`evaluate` executa JavaScript e retorna o último valor como JSON:

%%code 3%%

A página envia um texto com `rnkit.postMessage("saved")`, e você recebe `WebEvent::Message`. Qualquer página aberta na view pode chamar isso, então verifique `origin` antes de agir.

Quando um script lança um erro, você recebe `WebError::Script` no iOS, no macOS, no Windows e, no navegador, com o seu próprio HTML. O Android responde `null`. As mensagens no Android exigem um Android System WebView compatível com web message listeners. Nas versões mais antigas, o objeto `rnkit` não existe na página.

## Em um navegador

Um navegador não deixa um site mexer em outro. Com um endereço de outro site, `back`, `forward`, `stop` e `evaluate` retornam `WebError::Unsupported`. `Title`, `Failed` e a regra de links não funcionam, e `reload` volta ao primeiro endereço. Uma página assim envia mensagens com `parent.postMessage("saved", "https://your-app.example")`. Um site também pode se recusar a aparecer em um frame.

O seu próprio HTML roda em uma sandbox sem acesso ao seu site. Ali funcionam `evaluate`, o título, as mensagens e a regra de links.

## Quando a tela fecha

A view para a página e devolve a memória. No Android, a página também pausa enquanto o app está atrás de outros. Os outros sistemas a pausam sozinhos.

Os cookies ficam no armazenamento do app, separados dos do navegador. No Windows, ficam em `%LOCALAPPDATA%\rnkit`. O Windows 11 inclui o runtime do WebView2. Um Windows mais antigo pode precisar do [instalador da Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/).
