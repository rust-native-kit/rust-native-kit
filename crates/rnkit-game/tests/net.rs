//! Two games in one scene each, and a server that only passes messages on. It
//! knows nothing of the engine, as a server in another language.
#![cfg(all(feature = "net", not(target_family = "wasm")))]
use futures_util::{SinkExt, StreamExt};
use rnkit_game::{
    net::{Event, Joined, Link, Packet, Peers, Predicted},
    prelude::*,
};
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};
use tokio::{net::TcpListener, sync::broadcast};
use tokio_tungstenite::tungstenite::Message;

const STEP: f32 = 1. / 60.;

fn relay() -> u16 {
    let (tell, port) = mpsc::channel();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async move {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            tell.send(listener.local_addr().unwrap().port()).unwrap();
            let (all, _) = broadcast::channel::<String>(256);
            while let Ok((stream, _)) = listener.accept().await {
                let (all, mut news) = (all.clone(), all.subscribe());
                tokio::spawn(async move {
                    let mut peer = tokio_tungstenite::accept_async(stream).await.unwrap();
                    loop {
                        tokio::select! {
                            said = peer.next() => match said {
                                Some(Ok(Message::Text(text))) => drop(all.send(text.to_string())),
                                Some(Ok(_)) => {}
                                _ => return,
                            },
                            Ok(text) = news.recv() => {
                                if peer.send(Message::text(text)).await.is_err() {
                                    return;
                                }
                            }
                        }
                    }
                });
            }
        });
    });
    port.recv().unwrap()
}

fn walk(at: &mut f32, step: &f32) {
    *at += step;
}

/// What a game on this engine would write.
struct Player {
    name: &'static str,
    link: Link<Packet, Event>,
    scene: ScenePlayer,
    me: Predicted<f32, f32>,
    others: Peers<String, f32>,
    objects: Vec<NodeId>,
    time: f64,
    joined: bool,
}
impl Player {
    fn new(name: &'static str, port: u16) -> SceneResult<Self> {
        let mut doc = SceneDocument::new("Room")?;
        let objects = doc.edit(|e| {
            (0..3)
                .map(|i| e.insert(format!("Guest {i}"), None))
                .collect::<SceneResult<Vec<_>>>()
        })?;
        let mut scene = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        for &object in &objects {
            scene.set_visible(object, false)?;
        }
        Ok(Self {
            name,
            link: Link::websocket(format!("ws://127.0.0.1:{port}")),
            scene,
            me: Predicted::new(0., walk),
            others: Peers::new(objects.len(), 0.1),
            objects,
            time: 0.,
            joined: false,
        })
    }
    fn step(&mut self, step: f32) -> SceneResult<()> {
        while let Some(event) = self.link.receive() {
            match event {
                Event::Open => self.joined = true,
                Event::Packet(packet) => {
                    let said: serde_json::Value = serde_json::from_slice(packet.bytes()).unwrap();
                    let (who, at) = (
                        said["who"].as_str().unwrap(),
                        said["at"].as_f64().unwrap() as f32,
                    );
                    if who == self.name {
                        self.me.confirm(said["number"].as_u64().unwrap(), at);
                    } else if let Joined::Now(place) =
                        self.others
                            .update(who.to_owned(), said["time"].as_f64().unwrap(), at)
                    {
                        self.scene.set_visible(self.objects[place], true)?;
                    }
                }
                other => panic!("{other:?}"),
            }
        }
        self.time += f64::from(STEP);
        if self.joined {
            let number = self.me.apply(step).expect("the server answers");
            let said = serde_json::json!({
                "who": self.name, "number": number, "at": self.me.state(), "time": self.time,
            });
            self.link.send(Packet::Text(said.to_string())).unwrap();
        }
        self.others.advance(STEP);
        for (place, _, values) in self.others.iter() {
            let at = values.sample(|a, b, t| a + (b - a) * t).unwrap();
            let local = LocalTransform::at(Vec3::new(at, 0., 0.));
            self.scene.queue_local(self.objects[place], local)?;
        }
        self.scene.step(Input::default());
        Ok(())
    }
    fn seen(&self) -> Vec<(bool, f32)> {
        let all = self.objects.iter().map(|&id| self.scene.node(id).unwrap());
        all.map(|node| (node.visible, node.world.w_axis.x))
            .collect()
    }
}

#[test]
fn players_see_each_other_walk_through_a_server_that_knows_nothing() -> SceneResult<()> {
    let port = relay();
    let mut all = [Player::new("mina", port)?, Player::new("jun", port)?];
    let start = Instant::now();
    let mut last = 0.;
    while start.elapsed() < Duration::from_secs(3) {
        // One goes right, the other goes left, two units in a second.
        all[0].step(2. * STEP)?;
        all[1].step(-2. * STEP)?;
        let (shown, at) = all[1].seen()[0];
        if shown {
            assert!(at >= last - 1e-3, "mina went back from {last} to {at}");
            last = at;
        }
        std::thread::sleep(Duration::from_secs_f32(STEP));
    }
    for (i, sign) in [(0, -1.), (1, 1.)] {
        let seen = all[i].seen();
        assert_eq!(
            seen.iter().filter(|(shown, _)| *shown).count(),
            1,
            "one guest each"
        );
        let real = *all[1 - i].me.state();
        assert!(seen[0].1 * sign > 2., "{seen:?}");
        assert!((seen[0].1 - real).abs() < 0.7, "{} is at {real}", seen[0].1);
        // Nothing waits much longer than the way there and back.
        assert!(all[i].me.waiting().len() < 20);
    }
    Ok(())
}
