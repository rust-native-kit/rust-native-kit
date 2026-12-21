# rnkit-query

Share reads across Rust Native Kit screens. Enable `query` on
`rust-native-kit` to import the types from the prelude.
[Guide and complete model](https://rnkit.dev/guide/networking#queries).

```rust
use rnkit_query::{Query, QueryCache};

type Titles = QueryCache<u64, String, String>;

fn title(cache: Titles, id: u64) -> Query<u64, String, String> {
    cache.query(move || id, load)
}

async fn load(id: u64) -> Result<String, String> {
    Ok(format!("Book {id}"))
}
```

Create the cache once in an RNKit owner or use `#[model(handle)]` on a
model field. The default cache retains up to 64 entries for 30 seconds.
Use a key containing every relevant input, including the account.
Invalidate after changes and clear on logout. Equal keys share a pending
read. Keep only the changing content in a `switch_view` so a refresh
preserves the surrounding scroll view. See `pager` for cursor pagination
and `QueryCache::optimistic` for rollback on failure or cancellation.
