<!-- english: 5382d01878a7 -->
# ランキングと実績

`rnkit-scores` パッケージは、スコアと実績を、iOS と macOS では Game Center に、Android では Google Play Games に送ります。Windows、Linux、Web にはこうしたサービスがなく、どの呼び出しも `ScoresError::Unsupported` を返します。macOS 12 より前でも同じです。

## 準備する

%%code 1%%

- **iOS、macOS**: 識別子の Game Center をオンにし、App Store Connect でランキングと実績を作ります。
- **Android**: Play Console の Play Games Services でゲームを作り、ビルドの署名をそこに登録します。実績を少しずつ報告する場合は、100 ステップの段階的な実績にします。

## 使う

%%code 2%%

ゲームの開始時に、`sign_in` を一度呼びます。サインインしていなければ、ほかの呼び出しはどれも `ScoresError::SignedOut` を返し、ゲームはそのまま続きます。`show_board` と `show_achievements` は、システムが描くページを開きます。

スコアは、遊んでいる人のデバイスから届くので、偽造できます。価値のあるものは、自分のサーバーで検証してください。
