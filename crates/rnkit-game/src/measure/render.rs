//! Optional CPU markers enclosing Bevy render stages. These spans can
//! include scheduler delays. They never call device.poll or block the GPU.
use super::us;
use crate::inspect::{MAX_SAMPLES, RenderFrame};
use bevy::{
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        renderer::{RenderGraph, RenderGraphSystems, render_system},
        view::window::prepare_windows,
    },
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

#[derive(Default, Clone)]
pub(super) struct Buffer {
    frames: Arc<Mutex<Vec<RenderFrame>>>,
    enabled: Arc<AtomicBool>,
}
impl Buffer {
    pub(super) fn start(&self) {
        self.enabled.store(true, Ordering::Release);
    }
    pub(super) fn finish(&self) -> Vec<RenderFrame> {
        self.enabled.store(false, Ordering::Release);
        std::mem::take(&mut *self.frames.lock().unwrap_or_else(|e| e.into_inner()))
    }
}
#[derive(Resource)]
struct Timer {
    samples: Buffer,
    start: Instant,
    last: Instant,
    frame: RenderFrame,
    remaining: usize,
    active: bool,
}
pub(super) fn attach(app: &mut App, count: usize) -> Option<Buffer> {
    let render = app.get_sub_app_mut(RenderApp)?;
    let n = count.clamp(1, MAX_SAMPLES);
    let samples = Buffer {
        frames: Arc::new(Mutex::new(Vec::with_capacity(n))),
        ..Default::default()
    };
    let now = Instant::now();
    render
        .insert_resource(Timer {
            samples: samples.clone(),
            start: now,
            last: now,
            frame: RenderFrame::default(),
            remaining: n,
            active: false,
        })
        .add_systems(
            Render,
            (
                begin.before(RenderSystems::ExtractCommands),
                acquire
                    .in_set(RenderSystems::PrepareViews)
                    .before(prepare_windows),
                acquired
                    .in_set(RenderSystems::PrepareViews)
                    .after(prepare_windows),
                rendered.in_set(RenderSystems::Render).after(render_system),
            ),
        )
        .add_systems(
            RenderGraph,
            (
                graph.before(RenderGraphSystems::Begin),
                submit
                    .after(RenderGraphSystems::Render)
                    .before(RenderGraphSystems::Submit),
                submitted
                    .after(RenderGraphSystems::Submit)
                    .before(RenderGraphSystems::Finish),
            ),
        );
    Some(samples)
}
fn begin(mut t: ResMut<Timer>) {
    // An initial loading screen can itself render hundreds of frames. Keep
    // those outside both the measurement and its finite sample capacity.
    t.active = t.remaining > 0 && t.samples.enabled.load(Ordering::Acquire);
    if !t.active {
        return;
    }
    t.start = Instant::now();
    t.frame = RenderFrame::default();
}
fn acquire(mut t: ResMut<Timer>) {
    if t.active {
        t.last = Instant::now();
    }
}
fn acquired(mut t: ResMut<Timer>) {
    if t.active {
        t.frame.acquire = us(t.last.elapsed());
    }
}
fn graph(mut t: ResMut<Timer>) {
    if t.active {
        t.last = Instant::now();
    }
}
fn submit(mut t: ResMut<Timer>) {
    if !t.active {
        return;
    }
    let now = Instant::now();
    t.frame.graph = us(now.duration_since(t.last));
    t.last = now;
}
fn submitted(mut t: ResMut<Timer>) {
    if !t.active {
        return;
    }
    let now = Instant::now();
    t.frame.submit = us(now.duration_since(t.last));
    t.last = now;
}
fn rendered(mut t: ResMut<Timer>) {
    if !t.active {
        return;
    }
    let now = Instant::now();
    t.frame.present_tail = us(now.duration_since(t.last));
    t.frame.total = us(now.duration_since(t.start));
    t.remaining -= 1;
    let mut frames = t.samples.frames.lock().unwrap_or_else(|e| e.into_inner());
    // finish takes the allocation. An already in-flight render may return
    // after the main capture has ended.
    if frames.len() < frames.capacity() {
        frames.push(t.frame);
    }
}
