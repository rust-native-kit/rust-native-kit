<!-- english: d00d3449595a -->
# ゲームの構造

ゲームは、`GameScene` を実装した構造体です。`update` は、ゲームクロックの 1 ステップごとに呼ばれます。

%%code 1%%

新しいプロジェクトには、この構造体が `ProjectScene` という名前で入っています。複数のシーン、会話、バッグ、サウンドも扱います。自分のフィールドはここに加えてください。

## 2 つのクロック

ルールは、ゲーム内の 1 秒に 60 回または 120 回動きます。画面の描画は、それとは別のタイミングです。エンジンがステップとステップの間の位置を補間して描くので、リフレッシュレートがいくつでも動きは滑らかです。

そのため、`update` に「前のフレームからの経過時間」は渡されません。`ctx.delta()` は 1 ステップの長さで、変わることはありません。遅いスマートフォンでも速いコンピューターでも、ジャンプの高さは同じです。

## ScenePlayer

実行中のシーンは ScenePlayer が持っています。ここで何を変えても、保存済みのファイルには影響しません。

| したいこと | 呼び出し |
| --- | --- |
| オブジェクトを探す | 開始時に一度だけ `doc.find("Door")` |
| 位置を読む | `player.node(id)` |
| 動かす | `player.move_by(id, offset)`、`player.set_local(id, transform)` |
| 隠す | `player.set_visible(id, false)` |
| ボディを押す | `player.apply_impulse(id, impulse)` |
| 何に触れたかを知る | `player.collisions()`、`player.touching(id)`、`player.contacts(id)` |
| 光、水、表面を変える | `player.set_light(..)`、`player.set_water(..)`、`player.set_surface(..)` |
| ボタンの状態を調べる | `player.ui().clicked(button)` |

Studio の **Copy Rust** は、選んだオブジェクトを探す行をコピーします。

## 外側のアプリとやり取りする

`Command` は外から送られてくるもの、`Event` はゲームが外に送るものです。[アプリへの組み込み](./apps.md)では両方を使います。

%%code 2%%

## 時間のかかる処理を待つ

`Later` は、ゲームを進めたままリクエストを実行します。購入、ランキング、自分のサーバーとの通信に使います。

%%code 3%%

値をドロップすると、リクエストは中止されます。

## テストでプレイする

`SceneTest` は、ウィンドウなしで、コンピューターが出せる最大の速さでシーンをプレイします。

%%code 4%%

ボタンは `click_button` で押し、タップは `tap` で行い、イベントは `take_events` で読みます。`rnkit game test` は、プロジェクトのすべてのテストを実行します。

報告されたバグを再現するには、Studio の **Input → Record** で入力を記録し、テストで再生します。

%%code 5%%

## 土台の Bevy

エンジンは [Bevy](https://bevy.org) の上に作られていて、`rnkit_game::bevy` から同じバージョンの Bevy を使えます。独自のシステムは `ScenePlayer::configure` で、描画用のプラグインは `GameScene::install` で追加します。ほとんどのゲームには、どちらも必要ありません。
