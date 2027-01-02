//! The game thread publishes only its most recent bounded snapshot. The UI
//! computes percentiles and paints the graph. Export runs outside both loops.
use super::*;
use rnkit_game::{
    GameScene, InputScript, LiveProfiler,
    inspect::{Summary, Trace},
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Default)]
pub(super) struct Feed {
    open: AtomicBool,
    latest: Mutex<Option<Trace>>,
}
impl Feed {
    pub fn publish<S: GameScene>(
        &self,
        live: &LiveProfiler,
        runner: &rnkit_game::SceneRunner<S>,
        name: &str,
        parked: bool,
    ) {
        if (parked || self.open.load(Ordering::Relaxed))
            && let Ok(mut slot) = self.latest.try_lock()
        {
            let mut trace = live.snapshot(name, 60);
            runner.scene.counters(&mut trace.counters);
            trace.input = runner.input_report().cloned();
            *slot = Some(trace);
        }
    }
}

fn export(root: &Path, trace: &Trace, script: Option<&InputScript>) -> Result<PathBuf> {
    ensure!(
        !trace.frames.is_empty(),
        "Wait for a game frame before exporting"
    );
    let dir = root.join("target/rnkit/profiles");
    std::fs::create_dir_all(&dir).with_context(|| format!("Create {}", dir.display()))?;
    let temp = tempfile::Builder::new().prefix("run-").tempdir_in(&dir)?;
    // --latest discovers frames.json last. A partial write cannot appear
    // as a recording without its original, validated replay input.
    ensure!(
        trace.input.is_some() == script.is_some(),
        "Wait for a matching input sample before exporting"
    );
    if let Some(input) = script {
        std::fs::write(
            temp.path().join("input-script.json"),
            serde_json::to_vec(input)?,
        )?;
    }
    trace.save(&temp.path().join("frames.json"))?;
    let saved = temp.keep().join("frames.json");
    Ok(saved.strip_prefix(root)?.to_path_buf())
}

#[derive(Clone, Copy)]
pub(super) struct Panel {
    root: State<PathBuf>,
    input: State<Option<InputScript>>,
    open: State<bool>,
    hz: State<u32>,
    details: State<bool>,
    feed: State<Arc<Feed>>,
    trace: State<Option<Trace>>,
    summary: State<Option<Summary>>,
    busy: State<bool>,
    message: State<String>,
}
impl Panel {
    pub fn new(
        root: State<PathBuf>,
        simulation_hz: u32,
        open: State<bool>,
        hz: State<u32>,
        input: Option<InputScript>,
    ) -> Self {
        if hz.get() == 0 {
            hz.set(if simulation_hz >= 120 { 120 } else { 60 });
        }
        let initial = Arc::new(Feed::default());
        initial.open.store(open.get(), Ordering::Relaxed);
        Self {
            root,
            open,
            input: state(|| input),
            details: state(|| false),
            hz,
            feed: state(|| initial),
            trace: state(|| None),
            summary: state(|| None),
            busy: state(|| false),
            message: state(String::new),
        }
    }
    pub fn feed(self) -> Arc<Feed> {
        self.feed.get()
    }
    pub fn receive(self) {
        let latest = self.feed().latest.lock().ok().and_then(|mut v| v.take());
        if let Some(mut trace) = latest {
            trace.profile.target_hz = self.hz.get();
            if self.open.get() {
                self.summary.set(Some(trace.summary()));
            }
            self.trace.set(Some(trace));
        }
    }
    fn set_budget(self, hz: u32) {
        self.hz.set_if_changed(hz);
        self.trace.update(|v| {
            if let Some(t) = v {
                t.profile.target_hz = hz;
            }
        });
        self.summary
            .set(self.trace.with(|v| v.as_ref().map(Trace::summary)));
    }
    fn toggle(self) {
        let open = !self.open.get();
        self.feed().open.store(open, Ordering::Relaxed);
        if open {
            self.set_budget(self.hz.get());
        }
        self.open.set(open);
    }
    fn save(self) {
        if self.busy.get() {
            return;
        }
        let Some(trace) = self.trace.get() else {
            return;
        };
        let root = self.root.get();
        let input = self.input.get();
        self.busy.set(true);
        self.message.set("Saving…".into());
        let notify = rust_native::callback(move |message: String| {
            if self.message.is_alive() {
                self.message.set(message);
                self.busy.set(false);
            }
        });
        if let Err(error) = std::thread::Builder::new()
            .name("studio-profile-save".into())
            .spawn(move || {
                let message = match export(&root, &trace, input.as_ref()) {
                    Ok(path) => format!("Saved {}", path.display()),
                    Err(e) => format!("Save failed • {e:#}"),
                };
                notify.call(message);
            })
        {
            self.busy.set(false);
            self.message
                .set(format!("Cannot start profile writer • {error}"));
        }
    }
    pub fn button(self) -> impl View {
        labeled("Profiler", Glyph::Clock, BLUE)
            .width(88)
            .height(23)
            .background(move || if self.open.get() { ACTIVE } else { BAR })
            .on_press(move || self.toggle())
    }
    fn chart(self) -> impl View {
        canvas().dimensions(244,58).alt("Update intervals in time order. Amber exceeds the selected budget by half. Red exceeds twice the budget.")
            .draw(move|d|{
                d.fill_rect(0.,0.,244.,58.,WELL);
                let budget=1_000_000.0 / self.hz.get() as f32;
                let bars=self.trace.with(|v|v.as_ref().map(Trace::interval_peaks::<60>).unwrap_or([0;60]));
                for (i,t) in bars.iter().copied().enumerate(){
                    if t==0 {continue}
                    let ratio=t as f32 / budget;
                    let height=(ratio*21.).clamp(1.,54.);
                    let color=if ratio>2. {DANGER}else if ratio>1.5{AMBER}else{MINT};
                    d.fill_rect(2.+i as f32*4.,56.-height,3.,height,color);
                }
                d.line((1.,35.),(243.,35.),BLUE,1.);
            })
    }
    fn metric(self, title: &'static str, read: fn(&Summary) -> String) -> impl View {
        col! {
            small(title).fill_width(),
            text(move||self.summary.with(|s|s.as_ref().map(read).unwrap_or_else(||"—".into())))
                .font_size(15).font_weight(FontWeight::Semibold).foreground(INK)
                .text_align(TextAlign::Start).fill_width()
        }
        .gap(5)
        .width(103)
    }
    fn target(self, hz: u32) -> impl View {
        let title = if hz == 60 { "60 Hz" } else { "120 Hz" };
        caption(title)
            .width(56)
            .height(23)
            .background(move || if self.hz.get() == hz { ACTIVE } else { WELL })
            .foreground(move || if self.hz.get() == hz { INK } else { QUIET })
            .on_press(move || self.set_budget(hz))
    }
    fn counter_table(self) -> impl View {
        // Rebuild rows only when their names change. Preserve the scroll
        // position and update just the text while counters advance.
        scroll_view(switch_view(move||self.summary.with(|s| s.as_ref().map(|s|
            s.counters.iter().map(|(key,_)|key.to_owned()).collect::<Vec<_>>()
        ).unwrap_or_default()), move|keys|{
            let empty=keys.is_empty();
            col!{}.children(keys.into_iter().map(move |name|{
                let label=name.clone();
                row!{
                    text(label).font_size(12).foreground(TEXT).lines(1).ellipsis().text_align(TextAlign::Start).grow(1),
                    text(move||self.summary.with(|s|s.as_ref().and_then(|s|s.counters.get(&name)).map(|n|n.to_string()).unwrap_or_default()))
                        .font_size(12).font_weight(FontWeight::Semibold).foreground(MINT).width(182)
                }.height(20).fill_width()
            })).children(empty.then(||small("Add a named value with GameScene::counters to see it here."))).gap(2).padding_x(12).fill_width()
        }).fill_width()).vertical().fill_width().height(60).background(WELL)
    }
    fn content(self) -> impl View {
        col!{
            row!{
                headline("Live profiler"),
                separator(),
                text(move||self.trace.with(|s| match s {
                    Some(t)=>format!("{} frames", t.frames.len()),
                    None=>"Waiting for frames".into(),
                })).font_size(12).foreground(TEXT),
                spacer(),
                platform::tip(caption("Counters").width(80).height(23)
                    .background(move||if self.details.get(){ACTIVE}else{WELL})
                    .on_press(move||self.details.update(|v|*v=!*v)), "Counters   Show project counters or return to frame timing"),
                small("Budget"),
                row!{self.target(60),self.target(120)}.gap(2),
                labeled("Save trace",Glyph::Save,BLUE).width(102).height(24)
                    .enabled(move||!self.busy.get() && self.trace.with(|v|v.as_ref().is_some_and(|t|t.frames.iter().any(|f|f.interval>0))))
                    .on_press(move||self.save()),
                icon("Close profiler",Glyph::Close).on_press(move||self.toggle())
            }.gap(9).height(28).fill_width(),
            switch_view(move||self.details.get(),move|show| if show {
                self.counter_table().into_node()
            } else {
                row!{
                self.chart(),
                spacer(),
                self.metric("Interval p95",|s|ms(s.interval.p95,s.interval.samples)),
                self.metric("Main CPU p95",|s|ms(s.main.p95,s.main.samples)),
                self.metric("Simulation p95",|s|ms(s.simulation.p95,s.simulation.samples)),
                self.metric("View prep p95",|s|ms(s.presentation.p95,s.presentation.samples)),
                self.metric("Over 1.5× / 2×",|s|format!("{}  /  {}",s.late,s.stalls))
            }.gap(10).height(60).fill_width().into_node()
            }).height(60).fill_width(),
            row!{
                text(move||{
                    let msg=self.message.get();
                    if !msg.is_empty(){return msg}
                    if self.details.get(){return "Project values at the latest sample • GameScene::counters".into()}
                    self.summary.with(|v|{
                        let Some(s)=v else {return String::new()};
                        if s.counters.is_empty(){return "CPU update intervals • Display and GPU timing are separate".to_string()}
                        s.counters.iter().map(|(k,v)|format!("{k}  {v}")).collect::<Vec<_>>().join("     ")
                    })
                }).font_size(11).foreground(TEXT).lines(1).ellipsis().text_align(TextAlign::Start).grow(1),
                when(move||!self.busy.get() && self.message.with(|s|!s.is_empty()),move||
                    caption("Dismiss").width(75).height(20).on_press(move||self.message.set(String::new()))
                ),
                text(move||self.summary.with(|v|v.as_ref().map(|s|format!("Discarded {:.2} ms",s.dropped_us as f64/1000.)).unwrap_or_default()))
                    .font_size(11).foreground(QUIET)
            }.gap(10).height(20).fill_width()
        }.padding_x(14).gap(4).height(126).fill_width().background(PANEL)
    }
    pub fn view(self) -> impl View {
        when(move || self.open.get(), move || self.content()).fill_width()
    }
}
fn ms(value: u64, samples: usize) -> String {
    if samples == 0 {
        "—".into()
    } else {
        format!("{:.2} ms", value as f64 / 1000.)
    }
}
