# Playing together

```sh
rnkit game init room --multiplayer --dimension 3d
cd room
rnkit game run --pair
```

This starts a server and two windows on your computer. Move in one and watch the other.

## Who decides

The server plays the real match. A client shows your own move at once, and corrects itself if the server says otherwise. Others are shown a little in the past, so they move smoothly.

| File | What is in it |
| --- | --- |
| `rules/src/lib.rs` | The rules. Server and clients run the same code. |
| `server/src/main.rs` | Who may join, what each player may see, what is saved |
| `src/multiplayer.rs` | The connection, and how others are shown |

Change `Position::apply` in the rules to change how people move. Leave out of `view` in the server what a player must not see, such as an opponent behind a wall. A client cannot show what it was never sent.

## Try a bad connection

```sh
rnkit game server --check --network unstable
rnkit game server --check --network outage
```

The first loses and delays packets, the second cuts the line for a moment. Both play two clients without a window and compare what they see.

## Over the Internet

```sh
rnkit game server --online
```

It prints a fingerprint and the command for the other computer. Connections use QUIC with TLS 1.3, so everything is encrypted. To be reached from outside, the server needs a public address or an open UDP port 7777. Players cannot connect to each other directly.

`server/data` holds the secret key and all saves. Keep a copy, and keep it out of a public repository. If the key is lost, released games no longer find their server.

| Who is it? | For | Use |
| --- | --- | --- |
| The device | Small games without an account | `Gate::devices()`, as in a new project |
| A ticket | Games with a login of their own | Your login server issues it with `TicketKey::issue` |
| An existing token | Services that have one | `Gate::default().check_with(..)` |

Never put the secret of a `TicketKey` into the game.

A player who loses the connection keeps the place for 20 seconds and comes back to it without doing anything. One connection that sends too much is cut, and one address cannot take all places in the line for signing in. Set `OnlineConfig::places` for an open server with device keys.

## How many

In a test over a home network, 256 people moved at 60 steps a second on a Mac mini with M4 for 20 seconds. Nobody was dropped. A step took 1.35 ms at the 99th percentile. The rules were only movement, so a real game needs its own measurement:

```sh
git clone https://github.com/rust-native-kit/rust-native-kit
cd rust-native-kit
cargo run --profile play -p rnkit-game-online --example crowd -- 256 10
```

It has not been tried yet over the open Internet with many people, and nobody outside the project has reviewed its security. Plan for both before a large launch.
