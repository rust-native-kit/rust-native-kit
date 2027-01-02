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
| `Link::quic` | Fast and encrypted. Some get lost or come in another order. | Yes |
| `Link::open` | As you write it, with gRPC or any other library on Tokio | As you write it |

`Link::quic(Quic::new("play.example.com:7000"))` needs `rnkit game add --quic` and a server with a certificate, like a website. Each message is a QUIC datagram, and libraries for it exist in most languages. The server has to name the same protocol, which is `rnkit-game` unless you choose one with `.protocol(...)`. For a server on your own computer pass its certificate to `.trust(...)`.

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

## Let everybody compute the same game

For a fight, a race or a ball game with few players, send only the inputs. `Together` plays the whole game on every device. Until the input of somebody else arrives it goes on with the last one. If something else was pressed, it goes back to that tick and plays again from there, before the next picture. Nobody waits for a server, and everybody ends with the same state.

```rust
use rnkit_game::net::Together;

/// The whole game for one tick. Everybody gets the same result from it.
fn fight(places: &mut [i32; 2], pressed: &[i32]) {
    for (place, step) in places.iter_mut().zip(pressed) {
        *place = (*place + step * 4).clamp(-400, 400);
    }
}

/// Once for each tick. `heard` are the inputs that arrived.
fn tick(
    game: &mut Together<i32, [i32; 2]>,
    pressed: i32,
    heard: Vec<(usize, u64, i32)>,
) -> [i32; 2] {
    for (player, tick, input) in heard {
        game.hear(player, tick, input);
    }
    // None means that somebody was silent for too long. The next frame tries again.
    let _ = game.step(pressed);
    // Send all of these each time. A lost message then does no harm.
    for (tick, input) in game.mine() {
        println!("send {tick} {input}");
    }
    *game.state()
}
```

`Together::new(me, 2, [0, 0], fight).delay(2)` starts it. The server passes the messages on and needs no rules of its own.

- `settled` is the last state that can no longer change. Decide there who won, and play the sounds that must be right.
- The same state and inputs must give the same result on every device. Use no clock and no random numbers from outside the state. Decimal numbers can differ between kinds of computers, so count in whole numbers when a phone plays against a PC.
- The state is copied for each tick, so keep it small. With many players or a large world send positions instead.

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
