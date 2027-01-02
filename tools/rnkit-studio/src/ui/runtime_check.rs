//! Only built into opt-in check hosts. No automation in normal companions.
use super::game;
use rnkit_game::{GameContext, GameScene, scene::SceneDocument};
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

static LOADS: AtomicU64 = AtomicU64::new(0);

pub(super) fn fixture() -> Option<game::Factory> {
    #[cfg(target_os = "macos")]
    let active = std::env::args_os().any(|s| s == "--runtime");
    #[cfg(windows)]
    let active = std::env::var_os("RNKIT_STUDIO_WINDOW_REPORT").is_some()
        && std::env::var("RNKIT_STUDIO_CHECK_RUNTIME").as_deref() == Ok("1");
    active.then(|| game::factory(load))
}

struct Check {
    id: u64,
    ticks: u64,
    jumps: u64,
    pointers: u64,
    #[cfg(target_os = "macos")]
    keys: u8,
}

fn load(document: &SceneDocument) -> Result<Check, &'static str> {
    if document.nodes().len() != 2 {
        return Err("Expected the unsaved second object");
    }
    let id = LOADS.fetch_add(1, SeqCst);
    if id == 0 {
        return Err("Expected load failure");
    }
    eprintln!("RNKIT_RUNTIME open={id} nodes=2");
    Ok(Check {
        id,
        ticks: 0,
        jumps: 0,
        pointers: 0,
        #[cfg(target_os = "macos")]
        keys: if std::env::args_os().any(|s| s == "--pointer-only") {
            2
        } else {
            0
        },
    })
}
impl Drop for Check {
    fn drop(&mut self) {
        eprintln!("RNKIT_RUNTIME closed={} ticks={}", self.id, self.ticks);
    }
}
impl GameScene for Check {
    type Command = ();
    type Event = u64;
    fn counters(&self, values: &mut rnkit_game::inspect::Counters) {
        values.set("Game ticks", self.ticks);
        if self.pointers > 0 {
            values.set("Replayed jumps", self.jumps);
            values.set("Replayed pointers", self.pointers);
        }
    }
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        self.ticks += 1;
        self.jumps += u64::from(ctx.input.direction.x > 0.9 && ctx.input.action);
        self.pointers += ctx.pointers.len() as u64;
        if self.id == 7 || self.id == 8 {
            use rnkit_game::input::Action;
            if ctx.actions.pressed(Action::JUMP) || ctx.actions.released(Action::JUMP) {
                eprintln!(
                    "RNKIT_TAKE run={} tick={} pressed={} released={} x={} action={}",
                    self.id,
                    self.ticks,
                    ctx.actions.pressed(Action::JUMP),
                    ctx.actions.released(Action::JUMP),
                    ctx.input.direction.x,
                    ctx.input.action
                );
            }
        }
        #[cfg(target_os = "macos")]
        if self.id == 1 && self.keys != 2 {
            use rnkit_game::input::Action;
            if ctx.input.direction.x > 0.9 && ctx.input.action && ctx.actions.pressed(Action::JUMP)
            {
                self.keys = 1;
            }
            if self.keys == 1 && ctx.input.direction.x == 0.0 && ctx.actions.released(Action::JUMP)
            {
                self.keys = 2;
                eprintln!("RNKIT_RUNTIME game keys pressed and released");
            }
            return;
        }
        if ctx.tick.is_multiple_of(6) {
            ctx.emit(self.ticks);
        }
    }
    fn draw(&self, draw: &mut rnkit_game::sprites::Draw2D) {
        use rnkit_game::bevy::prelude::{Color, vec2};
        let offset = vec2((self.ticks as f32 * 0.05).cos() * 60.0, 0.);
        draw.circle(draw.size() * 0.5 + offset, 50., Color::srgb(0.2, 0.85, 0.6));
    }
}
