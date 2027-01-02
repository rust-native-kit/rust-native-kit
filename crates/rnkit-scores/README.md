# rnkit-scores

Leaderboards and achievements for [Rust Native Kit](https://rnkit.dev/) apps
through Game Center and Google Play Games.
[Setup](https://rnkit.dev/guide/scores).

```rust,no_run
use rnkit_scores::{Id, ScoresError};

async fn finished(points: i64) -> Result<(), ScoresError> {
    let board = Id::new("com.example.jump.best").google("CgkI…");
    rnkit_scores::submit(board, points).await?;
    let first = Id::new("com.example.jump.first_win").google("CgkI…");
    rnkit_scores::achieve(first, 100).await
}
```

Call `sign_in` once when the game starts. Without a signed-in person every call
answers `ScoresError::SignedOut`, and the game goes on. Windows, Linux and the
web have no such service and answer `ScoresError::Unsupported`.

A score comes from the device of the person who plays, so it can be forged.
Check anything of value on your own server.
