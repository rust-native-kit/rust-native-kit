# Playing together

Write the server in any language. The engine has the parts for the game: talking to the server, showing the others, and showing your own moves without waiting. Each one works alone, and none of them knows your messages.

```sh
rnkit game add --net
```

## Connect

```rust
use rnkit_game::net::{Event, Link, Packet};

struct Online {
    server: Link<Packet, Event>,
}

impl Online {
    fn new() -> Self {
        Self { server: Link::websocket("wss://play.example.com") }
    }

    /// Call it in every update. It never waits.
    fn step(&mut self) {
        while let Some(event) = self.server.receive() {
            match event {
                Event::Open => {
                    let hello = Packet::Text("join".into());
                    let _ = self.server.send(hello);
                }
                Event::Packet(packet) => println!("{packet:?}"),
                Event::Ended(reason) => eprintln!("{reason}"),
                _ => {}
            }
        }
    }
}
```

| | Arrives | Encrypted |
| --- | --- | --- |
| `Link::websocket` | All, in order | Yes |
| `Link::udp` | Fast. Some get lost or come in another order. | No |
| `Link::open` | As you write it, with gRPC or any other library on Tokio | As you write it |

A broken connection is made again. `Open` comes each time, so say there who you are. What you send before `Open` is gone.

## Show the others

`Peers` knows who is here and gives everybody a place. Put one object for each place into the scene. Updates may come 20 times in a second: the values in between are filled in, a tenth of a second in the past.

```rust
use rnkit_game::net::{Joined, Peers};

struct Others {
    peers: Peers<String, Vec3>,
    objects: Vec<NodeId>,
}

impl Others {
    fn new(objects: Vec<NodeId>) -> Self {
        Self { peers: Peers::new(objects.len(), 0.1), objects }
    }

    /// The server told where somebody is, and when.
    fn heard(
        &mut self,
        player: &mut ScenePlayer,
        (who, time, at): (String, f64, Vec3),
    ) -> SceneResult<()> {
        if let Joined::Now(place) = self.peers.update(who, time, at) {
            player.set_visible(self.objects[place], true)?;
        }
        Ok(())
    }

    fn step(
        &mut self,
        player: &mut ScenePlayer,
        delta: f32,
    ) -> SceneResult<()> {
        let gone = self.peers.keep(|_, values| values.silent() < 5.0);
        for place in gone {
            player.set_visible(self.objects[place], false)?;
        }
        self.peers.advance(delta);
        for (place, _, values) in self.peers.iter() {
            if let Some(at) = values.sample(|a, b, t| a.lerp(*b, t)) {
                let mut local = player.local(self.objects[place])?;
                local.translation = at;
                player.queue_local(self.objects[place], local)?;
            }
        }
        Ok(())
    }
}
```

`Vec3` is only an example. Keep whatever your server sends, and say how two of them mix.

## Show your own moves at once

`Predicted` applies an input now and gives it a number. Send both. The server answers with its state and the number of the last input in it. What it has not seen yet is applied again on top, so a correction loses nothing.

```rust
use rnkit_game::net::Predicted;

/// The same rule as on the server.
fn walk(at: &mut Vec2, direction: &Vec2) {
    *at += *direction * 4.0 / 60.0;
}

fn play(
    me: &mut Predicted<Vec2, Vec2>,
    direction: Vec2,
    answer: Option<(u64, Vec2)>,
) -> Vec2 {
    if let Some((number, at)) = answer {
        me.confirm(number, at);
    }
    if let Some(number) = me.apply(direction) {
        println!("send {number} {direction}");
    }
    *me.state()
}
```

`Predicted::new(Vec2::ZERO, walk)` starts it. Leave it out when everybody decides about their own position: send yours, and show the others.

## What must arrive

Over UDP, and across a broken connection, `Sent` keeps each message until the other side has it. `Received` gives every message once and in order. The server needs only the numbers.

```rust
use rnkit_game::net::{Received, Sent};

fn exchange(
    mine: &mut Sent<String>,
    theirs: &mut Received<String>,
    reached: u64,
) {
    mine.arrived(reached);
    for (number, message) in mine.waiting() {
        println!("send {number} {message}");
    }
    while let Some(message) = theirs.next() {
        println!("{message}");
    }
    println!("tell the server: {} arrived", theirs.reached());
}
```

`Newest` is for the opposite case: it skips what was overtaken by something newer.

## Keep in mind

- Check on the server what a player may do. A changed game can send anything.
- A single question with one answer needs no connection. [`Later`](./code.md) asks a server over HTTP or gRPC while the game goes on.
- Use `wss://` for everything with names or passwords.
