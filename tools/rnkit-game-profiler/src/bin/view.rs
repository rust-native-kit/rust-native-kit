//! Measures the display driver and game ticks through the public GameView.
//! This is a scheduling probe. It does not benchmark a representative game.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("The native cadence probe currently uses an AppKit test window.");
    std::process::exit(2);
}

#[cfg(target_os = "macos")]
fn main() {
    rust_native::macos::run_with_window(
        "RNKit • View diagnostics",
        rust_native::WindowOptions {
            size: Some((660, 300)),
            ..Default::default()
        },
        mac::panel,
    )
    .unwrap();
}

#[cfg(target_os = "macos")]
mod mac {
    use native_game as rnkit_game;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEvent, NSEventType};
    use rnkit_game::prelude::*;
    use rust_native::prelude::*;
    use std::{
        sync::{
            Arc,
            atomic::{AtomicU64, Ordering::Relaxed},
        },
        time::{Duration, Instant},
    };

    struct Probe {
        ticks: Arc<AtomicU64>,
        messages: Arc<AtomicU64>,
    }
    impl GameScene for Probe {
        type Command = ();
        type Event = ();
        const TICK_RATE: TickRate = TickRate::HZ_120;
        fn update(&mut self, ctx: &mut GameContext<Self>) {
            self.ticks.fetch_add(1, Relaxed);
            self.messages
                .fetch_add(ctx.commands.by_ref().count() as u64, Relaxed);
        }
        fn present(&self, d: &mut Draw2D, frame: FrameTime) {
            let point = |i: f32| vec2(28. + i * (d.size().x - 56.) / 120., 96.);
            let from = point(0.);
            let to = point(120.);
            d.clear(Ink::srgb_u8(18, 23, 36));
            let muted = Ink::srgb_u8(61, 84, 107);
            d.line(from, to, 1., muted);
            for i in 0..=120 {
                let p = from.lerp(to, i as f32 / 120.);
                let v = Vec2::Y * if i % 10 == 0 { 20. } else { 6. };
                d.line(p - v, p + v, 1., muted);
            }
            let u = (frame.tick as f32 + frame.alpha) % 120. / 120.;
            let p = from.lerp(to, u);
            d.line(
                p - Vec2::Y * 36.,
                p + Vec2::Y * 36.,
                2.,
                Ink::srgb_u8(53, 219, 202),
            );
            d.circle(p, 6., Ink::srgb_u8(206, 255, 245));
        }
    }
    fn stop() {
        let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
        app.stop(None);
        let e=NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
            NSEventType::ApplicationDefined,Default::default(),objc2_app_kit::NSEventModifierFlags::empty(),0.,0,None,0,0,0).unwrap();
        app.postEvent_atStart(&e, false);
    }
    #[screen]
    pub fn panel() -> impl View {
        use RenderMode::{Continuous, Display, OnDemand, Paused};
        let series = [
            Display,
            Continuous { fps: 120 },
            Continuous { fps: 60 },
            Continuous { fps: 30 },
            OnDemand,
            Paused,
            Display,
        ];
        let ticks = Arc::new(AtomicU64::new(0));
        let messages = Arc::new(AtomicU64::new(0));
        let t = ticks.clone();
        let m = messages.clone();
        let target = game_view(move || Probe {
            ticks: t.clone(),
            messages: m.clone(),
        })
        .height(192)
        .fill_width();
        let handle = target.handle();
        let state_label = state(|| String::from("Preparing native display…"));
        let mut origin = None;
        let mut baseline = None;
        let mut index = 0;
        let mut sent = false;
        let mut count = 0;
        let mut received = 0;
        rnkit_game::native::frame_clock(move |now: Instant| {
            let Some(stats) = handle.frame_stats() else {
                stop();
                return false;
            };
            let elapsed = now.duration_since(*origin.get_or_insert(now));
            let mode = series[index];
            if elapsed < Duration::from_secs_f32(if index == 0 { 2. } else { 0.5 }) {
                return true;
            }
            if baseline.is_none() {
                baseline = Some((now, stats));
                count = ticks.load(Relaxed);
                received = messages.load(Relaxed);
                state_label.set(format!("120 Hz simulation    /    {mode:?}"));
                return true;
            }
            let (start, first) = baseline.unwrap();
            let seconds = now.duration_since(start).as_secs_f64();
            if mode == OnDemand && !sent && seconds >= 0.75 {
                handle.send(()).unwrap();
                sent = true;
            }
            if seconds < 2.5 {
                return true;
            }
            let steps = ticks.load(Relaxed) - count;
            let commands = messages.load(Relaxed) - received;
            let polls = stats.polls.saturating_sub(first.polls);
            let updates = stats.updates.saturating_sub(first.updates);
            println!(
                "{}",
                serde_json::json!({
                    "mode":format!("{mode:?}"), "requested_hz":stats.requested_fps,
                    "simulation_hz":120,"seconds":seconds,
                    "native_polls":polls,"updates":updates,"steps":steps,
                    "poll_hz":polls as f64/seconds,"update_hz":updates as f64/seconds,
                    "tick_hz":steps as f64/seconds,"commands":commands,
                })
            );
            if mode == Paused {
                assert_eq!((updates, steps), (0, 0));
            }
            if mode == OnDemand {
                assert_eq!((updates, steps, commands), (1, 1, 1));
            }
            index += 1;
            if index == series.len() {
                stop();
                return false;
            }
            handle.set_render_mode(series[index]);
            origin = None;
            baseline = None;
            true
        });
        col! {
            text("GAME VIEW     /     CADENCE").font_size(16),
            target,
            text(move||state_label.get()).font_size(16),
        }
        .gap(8)
        .padding(16)
        .fill_width()
    }
}
