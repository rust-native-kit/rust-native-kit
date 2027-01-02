//! Behavior, cutscene and figure of the selected object, each in one text.
//! The whole text is checked and applied as one undoable step.
use super::*;
use rnkit_studio::{CutBar, Script, ScriptKind, cut_bars, move_cut};
use rust_native::Node;

/// The text, the first mistake in it, and the buttons below.
pub(super) fn editor(
    ui: Ui,
    above: Option<fn(Ui, State<String>) -> Node>,
    saved: String,
    hint: &'static str,
    height: u16,
    check: impl Fn(&str) -> Result<(), String> + Clone + 'static,
    save: (&'static str, impl Fn(String) + Clone + 'static),
) -> impl View {
    let draft = state(|| saved.clone());
    let before = saved.clone();
    let changed = move || draft.with(|d| *d != before);
    let active = changed.clone();
    let looked = check.clone();
    let wrong = move || draft.with(|d| looked(d).err());
    let (note, tone) = (wrong.clone(), wrong.clone());
    let can = {
        let changed = changed.clone();
        move || changed() && wrong().is_none()
    };
    let (title, save) = save;
    col! {
        col!{}.children(above.map(|above| above(ui, draft))).fill_width(),
        text_area()
            .value(draft)
            .font_size(12)
            .foreground(INK)
            .background(WELL)
            .radius(4)
            .padding(6)
            .height(height)
            .bind_width(move||ui.panels.width(false).saturating_sub(24)),
        text(move||note().unwrap_or_else(||hint.into()))
            .font_size(11).lines(3).text_align(TextAlign::Start)
            .foreground(move||if tone().is_some(){DANGER}else{QUIET}).fill_width(),
        row!{
            spacer(),
            caption("Reset").width(52).height(23).enabled(changed)
                .on_press(move||draft.set(saved.clone())),
            caption(title).width(56).height(23)
                .background(move||if active(){ACTIVE}else{TILE}).enabled(can)
                .on_press(move||save(draft.get()))
        }.gap(5).fill_width()
    }
    .gap(7)
    .padding(12)
    .fill_width()
}

/// A bar for each step: cameras, movements, and the rest. Drag one to another
/// time. A click beside them shows that moment in the viewport.
fn time_line(ui: Ui, draft: State<String>) -> Node {
    const WIDE: f32 = 250.;
    const ROW: f32 = 19.;
    let end = move || {
        let bars = draft.with(|text| cut_bars(text));
        let last = bars.iter().map(|b| b.at + b.over).fold(0., f32::max);
        (last * 1.15).max(5.)
    };
    // The bar that is held, and how far the pointer is from its beginning.
    let held = state(|| None::<(CutBar, f32)>);
    let now = state(|| 0f32);
    canvas()
        .dimensions(WIDE as u16, 72)
        .alt("Steps of the cutscene over time")
        .draw(move |d| {
            d.fill_rect(0., 0., WIDE, 72., WELL);
            let scale = (WIDE - 10.) / end();
            let step = if end() > 30. { 5 } else { 1 };
            for second in (0..=end() as usize).step_by(step) {
                let x = 5. + second as f32 * scale;
                d.line((x, 0.), (x, 72.), FRAME, 1.);
            }
            let bars = draft.with(|text| cut_bars(text));
            for bar in bars {
                let moving = held.get().filter(|(old, _)| old.line == bar.line);
                let at = moving.map_or(bar.at, |(_, off)| (now.get() - off).max(0.));
                let color = [BLUE, MINT, AMBER][usize::from(bar.row)];
                let wide = (bar.over * scale).max(5.);
                let y = 8. + f32::from(bar.row) * ROW;
                d.fill_rect(5. + at * scale, y, wide, ROW - 6., color);
            }
        })
        .on_pointer(move |event| {
            let scale = (WIDE - 10.) / end();
            let time = ((event.x - 5.) / scale).max(0.);
            now.set(time);
            match event.phase {
                PointerPhase::Down => {
                    let row = ((event.y - 8.) / ROW).floor();
                    let bars = draft.with(|text| cut_bars(text));
                    let hit = bars.into_iter().rev().find(|bar| {
                        let (from, to) = (bar.at - 3. / scale, bar.at + bar.over.max(5. / scale));
                        f32::from(bar.row) == row && (from..=to + 3. / scale).contains(&time)
                    });
                    held.set(hit.map(|bar| (bar, time - bar.at)));
                }
                PointerPhase::Up => match held.get() {
                    Some((bar, off)) => {
                        held.set(None);
                        draft.update(|text| *text = move_cut(text, bar.line, time - off));
                    }
                    None => {
                        let rate = ui.snapshot.with(|s| s.rate) as f32;
                        ui.send(Command::Seek((time * rate) as u64));
                    }
                },
                PointerPhase::Cancel => held.set(None),
                _ => {}
            }
        })
        .into_node()
}

fn block(ui: Ui, script: Script) -> impl View {
    let Script { id, kind, text } = script;
    let above =
        (kind == ScriptKind::Cutscene).then_some(time_line as fn(Ui, State<String>) -> Node);
    let height = match kind {
        ScriptKind::Behavior => 168,
        ScriptKind::Cutscene | ScriptKind::Figure => 220,
    };
    col! {
        row!{
            glyph(Glyph::Route,15,QUIET),headline(kind.title()).grow(1),small("Text")
        }.gap(7).fill_width().height(30).padding_x(12).background(BAR),
        editor(ui, above, text, kind.hint(), height, move|text:&str|kind.check(text),
            ("Apply", move|text|ui.send(Command::Script(id, kind, text))))
    }
    .fill_width()
}
pub(super) fn panel(ui: Ui) -> impl View {
    switch_view(
        move || ui.snapshot.with(|s| s.scripts.clone()),
        move |all| {
            let all = all.into_iter().map(|script| block(ui, script));
            col! {}.children(all).fill_width()
        },
    )
    .fill_width()
}
