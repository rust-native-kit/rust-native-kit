# Leaderboards and achievements

The `rnkit-scores` package sends scores and achievements to Game Center on iOS and macOS, and to Google Play Games on Android. Windows, Linux and the web have no such service, and every call there answers `ScoresError::Unsupported`. So do calls before macOS 12.

## Set it up

```toml
[dependencies]
rnkit-scores = "0.4"

[package.metadata.rnkit.app]
id = "com.example.jump"

[package.metadata.rnkit.ios.entitlements]
"com.apple.developer.game-center" = true

[package.metadata.rnkit.android.meta_data]
# The number of the game in the Play Console, 123456 here. Write its first
# digit as \u003 and the digit, or Android reads a number and not a text.
"com.google.android.gms.games.APP_ID" = '\u003123456'
```

- **iOS, macOS**: Turn on Game Center for the identifier, and create the leaderboards and achievements in App Store Connect.
- **Android**: Create the game under Play Games Services in the Play Console, and name the signature of the build there. Make an achievement incremental with 100 steps if you report it in parts.

## Use it

```rust
use rnkit_scores::{Id, ScoresError};

async fn finished(points: i64) -> Result<(), ScoresError> {
    let board = Id::new("com.example.jump.best").google("CgkI…");
    rnkit_scores::submit(board.clone(), points).await?;
    let best = rnkit_scores::top(board, 10).await?;
    for line in best {
        println!("{} {} {}", line.rank, line.name, line.text);
    }
    Ok(())
}
```

Call `sign_in` once when the game starts. Without a signed-in person every other call answers `ScoresError::SignedOut`, and the game goes on. `show_board` and `show_achievements` open the pages that the system draws.

A score comes from the device of the person who plays, so it can be forged. Check anything of value on your own server.
