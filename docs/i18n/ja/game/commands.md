<!-- english: 54981f272333 -->
# コマンド

すべて `rnkit game` で始まります。プロジェクトのフォルダの中では、そのプロジェクトを使います。外では `--project PATH` を渡してください。`--help` を付けると、すべてのオプションを表示します。

| コマンド | 働き |
| --- | --- |
| `init NAME` | プロジェクトを作ります。`--dimension 3d`、`--player`、`--touch`、`--tiles`、`--landscape`、`--multiplayer`、`--hz 120` |
| `add` | アプリにエンジンを追加します |
| `run` | 保存したシーンをプレイします。`--pair` は、2 人分のプレイヤーとサーバーを開きます。 |
| `studio` | エディタを開きます。`--with-game` は自分の Rust コードを含め、`--check` はウィンドウなしでシーンを検査します。 |
| `level NAME` | シーンを追加します。`--from main` はシーンをコピーし、名前を省くとすべてを一覧表示します。 |
| `test` | テストを実行します。`--input-script FILE` は、記録した入力を再生します。 |
| `doctor` | 足りないものや間違いを見つけます。`--target android`、`--json` |
| `build` | アプリを作ります。`--target macos`、`windows`、`ios`、`ios-sim`、`android` |
| `profile` | フレームを計測します |
| `report` | 計測結果を表示し、比較します |
| `server` | マルチプレイのプロジェクトのサーバーを起動します |
| `sync` | `Cargo.toml` を変更した後に `Cargo.lock` を更新します |
| `import` | Tiled または LDtk のマップを読み込みます |
| `tiles` | 大きなタイルレイヤーを、分割して読み込めるファイルとして書き出します |

## ツール

エディタとパッケージャーは、それぞれ独立したプログラムです。必要とするコマンドを初めて実行したときに、crates.io から `~/.rnkit/tools` にインストールされます。`rnkit` のバージョンごとに専用のものを持つので、古いプロジェクトも動き続けます。別の場所に置くには `RNKIT_HOME` を設定します。

## 更新

%%code 1%%

その後、`Cargo.toml` の `rnkit-game` のバージョンを同じ番号に変え、`rnkit game sync` と `rnkit game test` を実行します。
