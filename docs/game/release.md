# Release a game

```sh
rnkit game build --target macos
rnkit game build --target windows
rnkit game build --target ios
rnkit game build --target android
```

Build for Windows on Windows, and for iPhone and Mac on a Mac. `--target ios-sim` is for the simulator. `rnkit game doctor --target android` tells you what is missing before you wait for a build.

## In game.json

```json
"icon": "icon.png", "release": "1.2.0", "build": 7, "orientation": "portrait"
```

- **icon** is a PNG of 1024 × 1024 without transparency.
- **build** has to grow with every upload to a store.
- **orientation** is `landscape`, `portrait` or `any`.
- **android** makes a package that can use purchases, leaderboards, controllers and vibration. New projects have it. The keys are the same as for [an app](/start/settings).

An iPhone build contains a privacy file that says no data is collected. If your game collects any, put your own `PrivacyInfo.xcprivacy` into the project.

## Purchases

List what you sell in a story file. The names are the product ids of the store.

```text
product com.example.cave.gems_100 "100 gems"
  give gem 100
product com.example.cave.no_ads "No ads"
  keep
```

[In-app purchases](/guide/store) describes the package that talks to the stores. For every purchase that arrives:

1. Wait if it is `pending`.
2. Call `progress.deliver(&book.story, &purchase.product, &purchase.id)`. It gives each purchase once, also when the store reports it twice.
3. Save. Only then tell the store with `finish`, or with `consume` for something that can be bought again.

Check expensive things on a server of your own.

## Leaderboards

[Leaderboards and achievements](/guide/scores) covers Game Center and Google Play Games.

## What has been tried

| | State |
| --- | --- |
| Mac (Apple silicon) | Games, Studio, packages |
| Windows with Direct3D 12 | Games, Studio, packages |
| iPhone 17 | Games alone and inside an app, 60 and 120 pictures a second |
| Android | In the emulator only. Not on a phone yet. |
| Linux | Servers and tools. No package for players. |
| Web | Not supported |

These are written and compile, and have not been tried for real: vibration of a controller, and purchases and leaderboards of a game in a store. There is no package for ads yet.

One problem is open: the iPhone restarted by itself once, during hours of tests in January 2027. The cause is not known, and it has not happened again.

The engine is young. Names in the Rust API may still change, and the [changelog](https://github.com/rust-native-kit/rust-native-kit/blob/main/CHANGELOG.md) tells you when.
