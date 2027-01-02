//! A separate RNKit state updates the visible values without replacing
//! native edit controls or silently overwriting uncommitted text.
use super::*;
use rnkit_game::scene::{BodyKind, BodySpace, FloorPathState, TilePathState};
use rnkit_game::{ai::Behavior, bevy::math::EulerRot, prelude::PatrolDrive};
use rnkit_studio::{LiveBody, LiveInspection, LivePatrol};

fn field(
    ui: Ui,
    title: &'static str,
    read: impl Fn(LiveInspection) -> String + 'static,
) -> impl View {
    row! {
        small(title).width(62),
        text(move||ui.live.get().map(&read).unwrap_or_default())
            .foreground(INK).font_size(12).text_align(TextAlign::End).lines(1).ellipsis().grow(1)
    }
    .gap(6)
    .height(21)
    .fill_width()
}
pub(super) fn vector(v: Vec3) -> String {
    let v = v.map(|n| if n.abs() < 0.005 { 0. } else { n });
    format!("{:.2}   {:.2}   {:.2}", v.x, v.y, v.z)
}

fn activity(p: LivePatrol) -> String {
    let i = p.intent;
    if !p.enabled {
        return "Disabled".into();
    }
    match (p.path_state, p.floor_state) {
        (TilePathState::Queued, _) | (_, FloorPathState::Queued) => {
            return "Waiting for path".into();
        }
        (TilePathState::Blocked(_), _) | (_, FloorPathState::Blocked(_)) => {
            return "Path blocked".into();
        }
        (TilePathState::Following, _) | (_, FloorPathState::Following)
            if i.behavior == Behavior::Idle =>
        {
            return if p.drive == PatrolDrive::Intent {
                "Steer · Game code"
            } else {
                "Following path"
            }
            .into();
        }
        _ => {}
    }
    if i.budget_exhausted {
        return "Too many arrivals".into();
    }
    match i.behavior {
        Behavior::Idle if i.waiting_seconds > 0. => format!("Waiting  {:.2} s", i.waiting_seconds),
        Behavior::Idle if i.finished => "Finished".into(),
        Behavior::Idle if i.waypoint.is_some() && p.drive == PatrolDrive::Intent => {
            "Game code".into()
        }
        Behavior::Idle if i.waypoint.is_some() => "Following route".into(),
        Behavior::Idle => "Idle".into(),
        Behavior::Pursue => "Pursuing".into(),
        Behavior::Return => "Returning".into(),
        Behavior::Windup => "Winding up".into(),
        Behavior::Strike => "Attacking".into(),
        Behavior::Recover => "Recovering".into(),
        Behavior::Stagger => "Staggered".into(),
        Behavior::Defeated => "Defeated".into(),
    }
}

fn node(ui: Ui, id: Option<NodeId>) -> String {
    let Some(id) = id else { return "—".into() };
    ui.snapshot
        .with(|s| references::name(&s.tree, &format!("#{}", id.0)))
}
fn body_label(b: LiveBody) -> String {
    if b.invalid {
        return "Paused · check transform".to_owned();
    }
    let space = if b.space == BodySpace::Planar {
        "2D"
    } else {
        "3D"
    };
    let motion = match b.kind {
        BodyKind::Dynamic if b.sleeping => "Asleep",
        BodyKind::Dynamic => "Dynamic",
        BodyKind::Kinematic => "Kinematic",
        BodyKind::Fixed => "Fixed",
    };
    let kind = if b.sensor { " sensor" } else { "" };
    format!("{space} · {motion}{kind}")
}

fn contact(ui: Ui, s: LiveInspection) -> String {
    let Some((tick, event)) = s.body.and_then(|b| b.last) else {
        return "—".into();
    };
    let label = match (event.sensor, event.started) {
        (true, true) => "Enter",
        (true, false) => "Exit",
        (false, true) => "Hit",
        (false, false) => "End",
    };
    let name = node(ui, event.other(s.id));
    format!("{label} · t{tick} · {name}")
}

pub(super) fn values(ui: Ui) -> impl View {
    when(
        move || ui.live.get().is_some(),
        move || {
            col! {
                row!{
                    glyph(Glyph::Clock,14,MINT),
                    text("Live values").font_size(12).foreground(MINT),
                    spacer(),
                    text(move||ui.live.get().map(|s|format!("Tick {}",s.tick)).unwrap_or_default())
                        .font_size(11).foreground(TEXT)
                }.fill_width().gap(6),
                field(ui,"Position",|s|vector(s.local.translation)),
                field(ui,"Rotation °",|s| {
                    let (x,y,z)=s.local.rotation.to_euler(EulerRot::XYZ);
                    vector(Vec3::new(x.to_degrees(),y.to_degrees(),z.to_degrees()))
                }),
                field(ui,"Scale",|s|vector(s.local.scale)),
                when(move||ui.live.get().is_some_and(|s|s.model.is_some()),move||col!{
                    field(ui,"Clip",move|s| {
                        let Some(model)=s.model else{return String::new()};
                        let Some(clip)=model.clip else{return "Still".to_owned()};
                        ui.snapshot.with(|v|v.form.as_ref()?.model_info()?.clips.get(clip as usize)?.name.clone())
                            .filter(|n|!n.trim().is_empty()).map(|name|format!("{name}   #{clip}")).unwrap_or_else(||format!("#{clip}"))
                    }),
                    field(ui,"Time",|s|match s.model.and_then(|m|m.time.zip(m.duration)){
                        Some((at,len))=>format!("{at:.3} / {len:.3} s"),
                        None if s.model.is_some_and(|m|m.clip.is_some())=>"Waiting for model".to_owned(),
                        None=>"Rest pose".to_owned(),
                    })
                }.gap(3).fill_width()),
                when(move||ui.live.get().is_some_and(|s|s.sprite_frame.is_some()),move||field(ui,"Sprite cell",|s|s.sprite_frame.map(|v|v.to_string()).unwrap_or_default())),
                when(move||ui.live.get().is_some_and(|s|s.character.is_some()),move||col!{
                    view().height(1).background(TILE).fill_width(),
                    field(ui,"Character",|s|{
                        let Some((c,v))=s.character else{return String::new()};
                        if v.crushed{"Crushed"}else if v.wall{"At wall"}else if c.mode==rnkit_game::scene::CharacterMode::TopDown{"Top-down"}else if v.sliding{"Sliding"}else if v.grounded{"Grounded"}else if s.tick==0{"Ready"}else{"In air"}.to_owned()
                    }),
                    when(move||ui.live.get().is_some_and(|s|s.character.is_some_and(|(c,_)|c.mode!=rnkit_game::scene::CharacterMode::TopDown)),move||col!{
                        field(ui,"Last jump",|s|s.character.and_then(|(_,v)|v.last_jump).map_or_else(||"—".into(),|n|format!("Tick {n}"))),
                        field(ui,"Landed",|s|s.character.and_then(|(_,v)|v.last_land).map_or_else(||"—".into(),|n|format!("Tick {n}"))),
                    }.gap(4).fill_width()).fill_width()
                }.gap(4).fill_width()).fill_width(),
                when(move||ui.live.get().is_some_and(|s|s.body.is_some()),move||col!{
                    view().height(1).background(TILE).fill_width(),
                    field(ui,"Body",|s|s.body.map(body_label).unwrap_or_default()),
                    field(ui,"m/s",|s|s.body.map(|b|vector(b.velocity.linear)).unwrap_or_default()),
                    field(ui,"Last",move|s|contact(ui,s)),
                }.gap(4).fill_width()).fill_width(),
                when(move||ui.live.get().is_some_and(|s|s.patrol.is_some()),move||col!{
                    view().height(1).background(TILE).fill_width(),
                    field(ui,"Patrol",|s|s.patrol.map(activity).unwrap_or_default()),
                    when(move||ui.live.get().and_then(|s|s.patrol).is_some_and(|p|matches!(p.path_state,TilePathState::Blocked(_))||matches!(p.floor_state,FloorPathState::Blocked(_))),move||{
                        text(move||match ui.live.get().and_then(|s|s.patrol).map(|p|(p.path_state,p.floor_state)){
                            Some((TilePathState::Blocked(e),_))=>e.to_string(),
                            Some((_,FloorPathState::Blocked(e)))=>e.to_string(),
                            _=>String::new(),
                        }).lines(4).font_size(11).foreground(AMBER).text_align(TextAlign::Start).fill_width()
                    }).fill_width(),
                    field(ui,"Next stop",move|s|node(ui,s.patrol.and_then(|p|p.intent.waypoint))),
                    field(ui,"Target",move|s|node(ui,s.patrol.and_then(|p|p.target))),
                }.gap(4).fill_width()).fill_width()
            }
            .gap(4)
            .padding(10)
            .radius(4)
            .background(WELL)
            .fill_width()
        },
    )
    .otherwise(|| small("No live object at this tick.").height(24))
    .fill_width()
}
