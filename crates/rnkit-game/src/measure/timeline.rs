//! Main thread, render thread, graphics processor and display on the clock of
//! the machine. The marks are single stores. Nothing waits for the graphics
//! processor, so recording does not change what is measured.
use super::Sampling;
use crate::inspect::{DisplayFrame, DisplayTrace, MAX_SAMPLES, TimelineFrame};
use bevy::{
    prelude::*,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderSystems,
        renderer::{RenderGraph, RenderGraphSystems, RenderQueue},
    },
};
#[cfg(target_os = "android")]
use rnkit_game_android::{host_time, observe_gpu};
#[cfg(any(target_os = "macos", target_os = "ios"))]
use rnkit_game_apple::{host_time, observe_gpu};
#[cfg(windows)]
use rnkit_game_windows::{host_time, observe_gpu};
use std::{
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed},
    },
    time::Instant,
};

#[derive(Default)]
struct Row {
    main: [AtomicU64; 2],
    render: [AtomicU64; 2],
    gpu: [AtomicU64; 2],
}
/// Nanoseconds of the host clock. Zero means missing.
#[derive(Clone, Resource)]
pub(super) struct Marks {
    rows: Arc<[Row]>,
    /// The frame whose commands are being submitted.
    current: Arc<AtomicUsize>,
    base: (Instant, u64),
    /// The renderer that is followed, or None if it reports no times.
    queue: Arc<OnceLock<Option<RenderQueue>>>,
}
const NONE: usize = usize::MAX;

#[derive(Resource, Default)]
struct Turn {
    frame: Option<usize>,
    last: Option<usize>,
}

pub(super) fn attach(app: &mut App, frames: usize) -> Option<Marks> {
    let render = app.get_sub_app_mut(RenderApp)?;
    let marks = Marks {
        rows: (0..frames.clamp(1, MAX_SAMPLES))
            .map(|_| Row::default())
            .collect(),
        current: Arc::new(AtomicUsize::new(NONE)),
        base: (Instant::now(), host_time()),
        queue: Arc::default(),
    };
    render
        .insert_resource(marks.clone())
        .init_resource::<Turn>()
        .add_systems(ExtractSchedule, extract)
        .add_systems(Render, begin.before(RenderSystems::ExtractCommands))
        .add_systems(
            RenderGraph,
            submitted
                .after(RenderGraphSystems::Submit)
                .before(RenderGraphSystems::Finish),
        );
    Some(marks)
}
fn extract(source: Extract<Res<Sampling>>, mut turn: ResMut<Turn>) {
    let frame = source
        .trace
        .frames
        .len()
        .checked_sub(1)
        .filter(|_| !source.finished);
    turn.frame = frame.filter(|_| frame != turn.last);
    turn.last = frame;
}
fn begin(marks: Res<Marks>, turn: Res<Turn>, queue: Res<RenderQueue>) {
    marks
        .queue
        .get_or_init(|| marks.follow(&queue).then(|| queue.clone()));
    marks.current.store(turn.frame.unwrap_or(NONE), Relaxed);
    if let Some(row) = turn.frame.and_then(|i| marks.rows.get(i)) {
        row.render[0].store(marks.at(Instant::now()), Relaxed);
    }
}
fn submitted(marks: Res<Marks>, turn: Res<Turn>) {
    // The display adds a command buffer of its own after this.
    marks.current.store(NONE, Relaxed);
    if let Some(row) = turn.frame.and_then(|i| marks.rows.get(i)) {
        row.render[1].store(marks.at(Instant::now()), Relaxed);
    }
}

impl Marks {
    /// The renderer exists only after the application has started.
    fn follow(&self, queue: &RenderQueue) -> bool {
        let (rows, current) = (self.rows.clone(), self.current.clone());
        observe_gpu(
            queue,
            Some((
                Arc::new(move || current.load(Relaxed) as u64),
                Arc::new(move |frame, start, end| {
                    if let Some(row) = rows
                        .get(frame as usize)
                        .filter(|_| start > 0 && end >= start)
                    {
                        let _ = row.gpu[0].fetch_update(Relaxed, Relaxed, |old| {
                            (old == 0 || start < old).then_some(start)
                        });
                        row.gpu[1].fetch_max(end, Relaxed);
                    }
                }),
            )),
        )
    }
    fn at(&self, time: Instant) -> u64 {
        let (instant, host) = self.base;
        match time.checked_duration_since(instant) {
            Some(later) => host + later.as_nanos() as u64,
            None => host.saturating_sub(instant.duration_since(time).as_nanos() as u64),
        }
    }
    pub(super) fn main(&self, frame: usize, start: Instant) {
        if let Some(row) = self.rows.get(frame) {
            row.main[0].store(self.at(start), Relaxed);
            row.main[1].store(self.at(Instant::now()), Relaxed);
        }
    }
    /// `first` is the host time of the earliest shown frame, which the display
    /// trace leaves out.
    pub(super) fn finish(
        &self,
        display: Option<&DisplayTrace>,
        first: Option<u64>,
    ) -> Vec<TimelineFrame> {
        let Some(Some(queue)) = self.queue.get() else {
            return Vec::new();
        };
        observe_gpu(queue, None);
        let read = |pair: &[AtomicU64; 2]| {
            let [a, b] = [0, 1].map(|i| pair[i].load(Relaxed));
            (a > 0 && b >= a).then_some([a, b])
        };
        let Some([origin, _]) = self.rows.first().and_then(|row| read(&row.main)) else {
            return Vec::new();
        };
        let us = |ns: u64| ns.saturating_sub(origin) / 1000;
        self.rows
            .iter()
            .enumerate()
            .map_while(|(i, row)| {
                let shown = display.and_then(|d| match d.frames.get(i)? {
                    DisplayFrame::Presented(after) => Some(us(first? + after)),
                    _ => None,
                });
                Some(TimelineFrame {
                    main: read(&row.main)?.map(us),
                    render: read(&row.render).map(|s| s.map(us)),
                    gpu: read(&row.gpu).map(|s| s.map(us)),
                    shown,
                })
            })
            .collect()
    }
}
