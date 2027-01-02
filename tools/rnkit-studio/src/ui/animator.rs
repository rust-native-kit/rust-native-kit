//! Animation rules of the selected object. Enter applies one line.
use super::*;
use rnkit_studio::{AnimatorEdit as A, AnimatorPanel, PartPanel, StateLine, TransitionLine};

fn send(ui: Ui, part: usize, edit: A) {
    if let Some(id) = ui.snapshot.with(|s| s.animator.as_ref().map(|p| p.id)) {
        ui.send(Command::Animator(id, part, edit));
    }
}
fn line(value: State<String>, hint: &'static str, commit: impl Fn() + 'static) -> TextField {
    platform::field_tip(entry(value).on_submit(move |_| commit()), hint)
}

/// Width left in a card after the fixed controls and gaps of a row.
fn rest(ui: Ui, taken: u16) -> impl Fn() -> u16 + Clone + 'static {
    move || ui.panels.width(false).saturating_sub(38 + taken).max(24)
}

fn state_card(ui: Ui, part: usize, i: usize, s: StateLine, sprite: bool) -> impl View {
    let name = state(|| s.name.clone());
    let plays = state(|| s.plays.clone());
    let speed = state(|| s.speed.clone());
    let events = state(|| s.events.clone());
    let once = s.once;
    let read = move |once: bool| StateLine {
        name: name.get(),
        plays: plays.get(),
        once,
        speed: speed.get(),
        events: events.get(),
    };
    let commit = move || send(ui, part, A::State(i, read(once)));
    let clips = if sprite {
        "Cells of the sheet, such as 4-7"
    } else {
        "A clip, or several mixed by a value, such as  speed: 0 Idle, 2 Walk, 6 Run.\nIn a body part,  -  follows the rest of the body."
    };
    col! {
        row!{
            line(name,"Name of the state",commit).width(84),
            line(plays,clips,commit).placeholder("Clip").bind_width(rest(ui,84+22+8)),
            icon("Remove state",Glyph::Close).width(22).on_press(move||send(ui,part,A::RemoveState(i)))
        }.gap(4).fill_width(),
        row!{
            small("Speed").width(34),
            line(speed,"1 is the original speed",commit).width(38),
            caption(if once {"Once"} else {"Loop"}).width(48).background(if once {ACTIVE} else {TILE})
                .on_press(move||send(ui,part,A::State(i,read(!once)))),
            line(events,"Moments for sounds and hits from 0 to 1, such as  0.4 hit, 0.9 step",commit)
                .placeholder("Events").bind_width(rest(ui,34+38+48+15))
        }.gap(5).fill_width()
    }
    .gap(4)
    .padding(7)
    .radius(5)
    .background(BAR)
    .fill_width()
}

fn transition_card(ui: Ui, part: usize, i: usize, t: TransitionLine) -> impl View {
    let from = state(|| t.from.clone());
    let to = state(|| t.to.clone());
    let when = state(|| t.when.clone());
    let fade = state(|| t.fade.clone());
    let commit = move || {
        let line = TransitionLine {
            from: from.get(),
            to: to.get(),
            when: when.get(),
            fade: fade.get(),
        };
        send(ui, part, A::Transition(i, line));
    };
    let both = rest(ui, 12 + 22 + 22 + 16);
    let half = move || both() / 2;
    col! {
        row!{
            line(from,"A state, or Any",commit).bind_width(half.clone()),
            glyph(Glyph::Next,12,QUIET),
            line(to,"The state to go to",commit).bind_width(half),
            icon("Check this one earlier",Glyph::Upload).width(22).enabled(move||i>0)
                .on_press(move||send(ui,part,A::RaiseTransition(i))),
            icon("Remove transition",Glyph::Close).width(22).on_press(move||send(ui,part,A::RemoveTransition(i)))
        }.gap(4).fill_width(),
        row!{
            small("When").width(32),
            line(when,"All of these, such as  speed > 0.3, grounded <= 0.5, attack, end.\nspeed, rise, grounded, climbing and swimming are always there. A single word is a trigger from game code.",commit).bind_width(rest(ui,32+26+38+15)),
            small("Fade").width(26),
            line(fade,"Seconds to cross over",commit).width(38)
        }.gap(5).fill_width()
    }
    .gap(4)
    .padding(7)
    .radius(5)
    .background(BAR)
    .fill_width()
}

/// Name and bone of a body part.
fn part_card(ui: Ui, part: usize, name: String, bone: String) -> impl View {
    let name = state(|| name);
    let bone = state(|| bone);
    let commit = move || send(ui, part, A::Part(name.get(), bone.get()));
    row! {
        glyph(Glyph::Link,13,MINT),
        line(name,"Name of the body part",commit).width(92),
        line(bone,"The bone where the part begins. Everything below it belongs to it.",commit)
            .placeholder("Bone").bind_width(rest(ui,13+92+22+12)),
        icon("Remove body part",Glyph::Close).width(22).on_press(move||send(ui,part,A::RemovePart))
    }
    .gap(4)
    .padding(7)
    .radius(5)
    .background(ACTIVE)
    .fill_width()
}

fn rules(ui: Ui, part: usize, p: PartPanel, sprite: bool) -> impl View {
    let enough = p.states.len() > 1;
    let header = (part > 0).then(|| part_card(ui, part, p.name, p.bone));
    col! {}
        .children(header)
        .child(
            row!{
                headline("States").grow(1),
                labeled("Add",Glyph::Plus,MINT).width(58).height(23).background(WELL)
                    .on_press(move||send(ui,part,A::AddState))
            }.fill_width(),
        )
        .children(p.states.into_iter().enumerate().map(move |(i, s)| state_card(ui, part, i, s, sprite)))
        .child(
            row!{
                headline("Transitions").grow(1),
                labeled("Add",Glyph::Plus,MINT).width(58).height(23).background(WELL).enabled(move||enough)
                    .on_press(move||send(ui,part,A::AddTransition))
            }.fill_width(),
        )
        .children(p.transitions.into_iter().enumerate().map(move |(i, t)| transition_card(ui, part, i, t)))
        .gap(7)
        .fill_width()
}

pub(super) fn panel(ui: Ui) -> impl View {
    let body = move |p: Option<AnimatorPanel>| {
        let p = p.unwrap_or_else(|| unreachable!("only shown with an animator"));
        let sprite = p.sprite;
        let hint = if p.parts[0].states.is_empty() {
            "Add a state for each animation.".to_owned()
        } else if sprite || p.clips.is_empty() {
            String::new()
        } else {
            format!("Clips   {}", p.clips.join(", "))
        };
        let next = p.parts.len();
        let bones = (!p.bones.is_empty() && !sprite).then(|| {
            col!{
                row!{
                    headline("Body parts").grow(1),
                    labeled("Add",Glyph::Plus,MINT).width(58).height(23).background(WELL).enabled(move||next<5)
                        .on_press(move||send(ui,0,A::AddPart))
                }.fill_width(),
                text(format!("Move apart from the rest, such as an attack while walking. A state that plays  -  lets go.\nBones   {}",p.bones.join(", ")))
                    .font_size(11).foreground(QUIET).lines(6).text_align(TextAlign::Start).fill_width()
            }.gap(5).fill_width()
        });
        col! {
            text(hint).font_size(11).foreground(QUIET).lines(3).text_align(TextAlign::Start).fill_width(),
        }
        .children(p.parts.into_iter().enumerate().map(move |(i, part)| rules(ui, i, part, sprite)))
        .children(bones)
        .gap(10)
        .padding(12)
        .fill_width()
    };
    col! {
        row!{
            glyph(Glyph::Motion,15,QUIET),headline("Animation").grow(1),small("Enter applies")
        }.gap(7).fill_width().height(30).padding_x(12).background(BAR),
        when(move||ui.snapshot.with(|s|s.animator.is_some()),move||
            switch_view(move||ui.snapshot.with(|s|s.animator.clone()),body).fill_width()
        ).fill_width()
    }
    .fill_width()
}
