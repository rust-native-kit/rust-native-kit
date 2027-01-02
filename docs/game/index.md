---
layout: page
sidebar: false
title: RNKit Game
titleTemplate: A 2D and 3D game engine in Rust
description: An engine for 2D and 3D games in Rust, with a visual editor. One project runs on Mac, Windows, iPhone and Android.
---

<GameHome>
<template #code>

```rust
use rnkit_game::prelude::*;

pub struct Cave {
    player: ScenePlayer,
    hero: NodeId,
    gems: u32,
}

impl GameScene for Cave {
    type Command = ();
    type Event = ();

    fn update(&mut self, ctx: &mut GameContext<Self>) {
        self.player.step_context(ctx);
        for hit in self.player.collisions() {
            let hero = hit.other(self.hero).is_some();
            if hero && hit.sensor && hit.started {
                self.gems += 1;
                ctx.feel(Feel::Light);
            }
        }
    }
}
```

</template>
<template #app>

```rust
use rnkit_game::prelude::*;
use rust_native::prelude::*;

#[screen]
fn island() -> impl View {
    let raised = state(|| 0_u32);
    let game = game_view(Island::new).on_event(move |n| raised.set(n));
    let send = game.handle();
    col! {
        text(move || format!("Blocks raised: {}", raised.get())),
        game.fill_width().height(280),
        button("Raise the hill").on_press(move || {
            let _ = send.try_send(Order::Raise);
        }),
    }
}
```

</template>
<template #start>

```sh
rnkit game init walk --dimension 3d --player --touch
rnkit game run --project walk
```

</template>
</GameHome>
