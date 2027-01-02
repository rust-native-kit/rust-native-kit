<!-- english: 7a4db8cfcad3 -->
# キャラクターと操作

**Create → Add player and floor** を選ぶか、`rnkit game init --player` で始めます。画像やモデルをプレイヤーにするには、それを選んで **Make player from selection** を選びます。

| モード | 用途 |
| --- | --- |
| Platformer（横スクロール） | 横からの視点。走る、ジャンプする、ダッシュする。 |
| Top-down（見下ろし） | 8 方向に移動。重力なし |
| Walker（3D の歩行） | 3D。後ろから、固定した側から、または目線から |

## 手触りを整える

| 設定 | 働き |
| --- | --- |
| Speed、Acceleration（加速） | 移動の速さと、その速さに達するまでの早さ |
| Jump height、Time to apex（最高点までの時間） | この 2 つから重力が決まります |
| Coyote time（足場を離れた後の猶予） | 端を離れた直後でもジャンプできます |
| Jump buffer（ジャンプの先行入力） | 着地の少し前に押したジャンプも有効になります |
| Air jumps（空中ジャンプの回数）、Dash speed | ゼロにするとオフになります |
| Step height（登れる段差）、Max slope（登れる傾斜） | どこまで歩いて登れるか |
| Camera lag（追従の遅れ）、Yaw（左右の角度）、Pitch（上下の角度）、Distance（距離） | カメラの追い方 |
| View（視点）、Look speed（視点を動かす速さ） | `first_person` は目線の視点です。マウス、右スティック、ドラッグで向きを変えます。 |

はしご、動く足場、水、流れは、コードなしで動きます。3D のキャラクターは、深い水の中では泳ぎます。

## コードから読む、動かす

%%code 1%%

ゲームのルールで動かすキャラクターでは、**Control** を **Game code** にします。

## キー、コントローラー、タッチ

| | キーボード | コントローラー |
| --- | --- | --- |
| 移動 | W A S D、矢印 | 左スティック |
| 視点 | マウス | 右スティック |
| `Action::JUMP` | Space | 下のボタン |
| `Action::ATTACK` | J、マウスの左ボタン | 左のボタン |
| `Action::DODGE` | 左 Shift | 右のボタン |
| `Action::INTERACT` | E | 上のボタン |
| `Action::GUARD` | L | 左ショルダー |
| `Action::AIM` | Q、マウスの右ボタン | 右ショルダー |
| `Action::MENU` | Escape | Start |
| `Action::INVENTORY` | I | Select |

`Action::new(slot)` で、アクションを増やせます。`ActionMap` で、どのキーが何をするかを変えられます。

%%code 2%%

スマートフォン向けには、**Create → Add touch controls** を選びます。スティックとボタンは、画面上の普通の部品です。動かしたり、色を変えたり、スマートフォンの形で確かめたりできます。2 本の親指で同時に操作できます。

## 振動

`ctx.feel(Feel::Heavy)` は、スマートフォンを振動させます。コントローラーを使っていれば、それも振動します。`Select`、`Light`、`Medium`、`Heavy`、`Success` があります。ボタンごとの振動は **Vibration** で設定できます。

## 車

車の大きさのリジッドボディに **Vehicle** を追加します。`Wheel 1` から `Wheel 4` までの名前を付けた 4 つの子が、回転し、向きを変えます。**Drive**、**Top speed**、**Grip**、**Spring travel** で挙動が決まります。ジャンプキーはハンドブレーキです。

%%code 3%%
