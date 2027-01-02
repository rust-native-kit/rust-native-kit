<!-- english: 89e3434de2fc -->
# アクセシビリティ

支援技術とテストのための、名前、役割、識別子について説明します。

[読書リスト](../../examples/counter/src/reading.rs)は、ネイティブの入力欄とボタンを使います。ボタンに表示する文字は短いまま、アクセシビリティ用の名前でどの本のことかを伝えられます。

%%code 1%%

名前とヒントには、リテラルもリアクティブなクロージャも使えます。音声入力のために、見えるラベルを名前の中に残してください。見出しには、1 から 6 のレベルを付けます。テスト用の識別子は、変わらず、翻訳されず、ユーザーのデータを含まないものにします。テスト ID は、読み上げる名前とは別のものです。静的な説明は、状態を購読しません。読み上げるラベルが変わっても、マウント中のコントロールがそのまま使われます。Rust のテストでは `renderer.with_test_id("save-book")` を使い、コントロールの `accessibility()` を調べます。

| ホスト | ネイティブの動作 |
| --- | --- |
| [UIKit](https://developer.apple.com/documentation/uikit/uiaccessibility) と [AppKit](https://developer.apple.com/documentation/appkit/nsaccessibilityprotocol) | ラベル、ヒントまたはヘルプ、識別子。UIKit は見出しの trait を付けます。AppKit は、macOS 26 以降で見出しの役割を付けます。 |
| [Android](https://developer.android.com/guide/topics/ui/accessibility/principles) | ネイティブのノードは、クラスとアクションを保ちます。エディタは値を保ち、読み上げ用のヒントを名前に使います。キットのコントロールは、テスト ID をノードのリソース名、ヒントをツールチップの文字として公開します。ユーザーが用意したビューは、元のデリゲートを保ち、これらのフィールドも独自に管理します。 |
| [WinUI](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.automation.automationproperties) | オートメーションの名前、ヘルプテキスト、ID、見出しレベル。 |
| [Web](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-label) | ネイティブのコントロールは、ARIA の名前と説明を使います。見出しにはレベルが付きます。テストには `data-testid` を使います。普通の文字に別の読み上げ名が必要なときは、ホストが[見た目には隠れた文字](https://www.w3.org/WAI/WCAG22/Techniques/css/C7)を用意し、見えるほうだけをアクセシビリティツリーから隠します。 |

UIKit では、普通のラベルとスタイル付きのラベル、ボタンのタイトル、入力欄、テキストエリア、ネイティブのテキスト行が Dynamic Type に従います。ただし、明示したサイズ、行数の上限、行の高さは、そのままコンテンツを制限します。大きな文字のための余裕を残してください。iOS の例では、コントロールをマウントしたまま文字サイズのカテゴリを切り替えるテストをしています。

ヒントをいつ読み上げるかは、ホストと支援技術が決めます。アクションには、ネイティブのボタンを使ってください。ただのグループに名前を付けても、キーボードで操作できるコントロールにはなりません。アプリのテストの一部として、文字の拡大、フォーカスの順序、スクリーンリーダーの読み上げをターゲットごとに確認しましょう。
