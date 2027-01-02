<!-- english: d2f213615e54 -->
# 動画、音声、録音

`rnkit-media` パッケージは、各プラットフォームのプレーヤーで動画と音声を再生し、マイクを録音します。

| プラットフォーム | プレーヤー | 映像 | レコーダー |
| --- | --- | --- | --- |
| iOS | `AVPlayer` | `AVPlayerViewController` | `AVAudioRecorder` |
| macOS | `AVPlayer` | `AVPlayerView` | `AVAudioRecorder` |
| Android | Media3 `ExoPlayer` | `PlayerView` | `MediaRecorder` |
| Windows | `MediaPlayer` | `MediaPlayerElement` | `MediaCapture` |
| Web | `<video>` | `<video>` | `MediaRecorder` |

%%code 1%%

## 動画を再生する

%%code 2%%

`player()` は、それを作った画面に属し、画面が閉じると止まります。`load` はファイルを開いて待機します。デバイスにあるファイルには `Media::file(path)` を使います。

| 呼び出し | |
| --- | --- |
| `play`、`pause`、`toggle` | 最後まで再生した後の `play` は、最初から始める |
| `seek(seconds)` | |
| `volume(0.0..=1.0)` | iPhone のブラウザでは効かない |
| `rate(0.25..=4.0)` | 声の高さは変わらない |
| `repeat(true)` | 最後まで行くと最初から始める |

映像には、システムのコントロールが付いています。独自のコントロールを使うなら `.controls(false)` で隠します。`bind_controls` と `bind_fit` は状態に従います。1 つのプレーヤーを同時に表示できる場所は 1 つだけです。

## 音声を再生する

音声は、`video` のないプレーヤーです。

%%code 3%%

## プレーヤーの状態を追う

`status()` は、再生中、1 秒に約 4 回ビューを最新の状態にします。

- `state`: `Idle`、`Loading`、`Playing`、`Paused`、`Ended`、`Failed` のどれか
- `position`、`duration`、`buffered`: 秒単位。ファイルが開く前とライブ配信では、`duration` は `None`
- `error`: システムが返したメッセージ。ユーザー向けではなく、開発者が原因を調べるためのもの

ブラウザでは、ユーザーが何かを押すまで音を再生できません。その場合は `error` に理由が入り、プレーヤーは一時停止のままになります。

## 録音する

%%code 4%%

%%code 5%%

`start` は、必要ならマイクの許可を求め、拒否されると `MediaError::Denied` を返します。`status().level` はメーター用の 0 から 1 の値で、1 秒に約 10 回更新されます。`cancel` は録音を破棄します。画面を閉じたときも同じです。

ファイルは M4A に入った AAC で、アプリの一時ファイルの中にあります。残すには、移動するかアップロードしてください。ブラウザでは、`path` は `blob:` のアドレスで、`mime` が形式を示します。WebM になることもあります。

Windows では、マイクの許可をシステムのプライバシー設定が決めます。拒否されていると、`start` は `MediaError::Denied` を返します。`level` は、既定のマイクの値です。

## アプリがバックグラウンドにあるとき

- **iOS**: プレーヤーは一時停止します。システムがアプリを中断すると、録音も進まなくなります。
- **Android**: プレーヤーは一時停止します。電話、別のプレーヤー、ヘッドホンを抜いたときも一時停止します。アプリがバックグラウンドに留まっていると、Android がマイクを無音にします。
- **macOS、Windows、Web**: 音は鳴り続けます。

マイクのサンプル、アプリが作る音、ピクセルから作る動画については、[`rnkit-av`](./av.md) を参照してください。

バックグラウンドでの再生、ロック画面の操作、字幕、独自のピクチャ・イン・ピクチャ、保護された動画は、このパッケージに含まれません。再生できるファイルはシステムによって違います。無難なのは、H.264 と AAC の MP4 です。HLS は iOS、macOS、Android で再生できます。Windows とブラウザでは、先に自分のストリームでテストしてください。
