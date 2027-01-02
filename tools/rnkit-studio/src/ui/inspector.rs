//! Edit drafts belong to the selection and document revision. The viewport
//! validates and commits the whole form as one undoable operation.
use super::*;
use form::{hex, rgb};

pub(super) fn copy_rust(ui: Ui) {
    if ui.has_pending() {
        ui.report("Apply or reset inspector changes before copying.".into());
        return;
    }
    if ui.selected()
        && let Some((id, revision)) = ui
            .snapshot
            .with(|s| s.form.as_ref().map(|p| (p.id, p.revision)))
    {
        ui.send(Command::CopyRust(id, revision));
    }
}

pub(super) fn apply(ui: Ui) {
    if !ui.selected() {
        return;
    }
    match ui.pending() {
        Ok(Some(v)) => ui.send(Command::Apply(Box::new(v))),
        Ok(None) => ui.reset_form(),
        Err(e) => ui.report(format!("{e:#}")),
    }
}
fn field(ui: Ui, v: State<String>) -> TextField {
    entry(v).on_submit(move |_| apply(ui))
}
fn heading(title: &'static str, symbol: Glyph, note: &'static str) -> impl View {
    row! {
        glyph(symbol,15,QUIET),headline(title).grow(1),small(note)
    }
    .gap(7)
    .fill_width()
    .height(30)
    .padding_x(12)
    .background(BAR)
}
fn axis(ui: Ui, letter: &'static str, color: Color, value: State<String>, speed: f32) -> impl View {
    let mut start = None;
    let mark =
        row! {text(letter).font_size(11).font_weight(FontWeight::Semibold).foreground(color)}
            .height(24)
            .width(18)
            .background(WELL)
            .on_drag(move |g| {
                if !ui.selected() {
                    return;
                }
                if g.phase == GesturePhase::Start {
                    start = value
                        .get()
                        .trim()
                        .parse::<f32>()
                        .ok()
                        .filter(|x| x.is_finite());
                }
                if let Some(origin) = start {
                    let mut n = origin + g.translation.0 * speed;
                    if g.phase == GesturePhase::Cancel {
                        n = origin;
                    }
                    value.set_if_changed(((n * 1000.).round() / 1000.).to_string());
                }
                if matches!(g.phase, GesturePhase::End | GesturePhase::Cancel) {
                    start = None;
                }
            });
    let width = move || (ui.panels.width(false) - 92) / 3;
    row! {mark,field(ui,value).bind_width(move||width()-18)}
        .background(WELL)
        .radius(4)
        .height(25)
        .bind_width(width)
}
fn vector(ui: Ui, title: &'static str, vec: Triple, speed: f32) -> impl View {
    row! {
        label(title).width(56),
        axis(ui,"X",RED_X,vec[0],speed),
        axis(ui,"Y",GREEN_Y,vec[1],speed),
        axis(ui,"Z",BLUE_Z,vec[2],speed)
    }
    .gap(4)
    .height(25)
    .fill_width()
}
fn material_ball(f: Form) -> Canvas {
    canvas()
        .dimensions(64, 64)
        .alt("Material color and finish preview")
        .draw(move |d| {
            let Some(c) = rgb(&f.color.get()) else {
                d.line((15., 49.), (49., 15.), DANGER, 2.);
                return;
            };
            let unit = |v: State<String>| v.get().trim().parse::<u8>().unwrap_or(128) as f32 / 255.;
            let metal = unit(f.metallic);
            let rough = unit(f.roughness);
            // An inexpensive shaded swatch, with a broad diffuse light on the upper
            // left and a separate reflected softbox controlled by the two sliders.
            let tint = |k: f32, white: f32| {
                let [r, g, b] = c.map(|v| (v as f32 * k + white * 255.).clamp(0., 255.) as u8);
                Color::rgb(r, g, b)
            };
            d.fill_circle(32., 33., 28., FRAME);
            for i in 0..52 {
                let t = i as f32 / 52.;
                let base = 0.32 + 0.8 * (t * 1.45).min(1.).powf(0.65) - 0.15 * metal;
                d.fill_circle(
                    32. - 10. * t,
                    32. - 14. * t,
                    27. * (1. - t),
                    tint(base, 0.05 + 0.14 * (1. - t).powi(12) + 0.11 * t),
                );
            }
            for i in 0..22 {
                let t = (i + 1) as f32 / 22.;
                let k = t.powi(2) * (0.8 - rough * 0.65);
                d.fill_circle(
                    23.,
                    18.,
                    (5. + rough * 10.) * (1. - t),
                    tint(1.05 - k * (1. - metal * 0.6), 0.13 + k),
                );
            }
        })
}
fn material(ui: Ui) -> impl View {
    let f = ui.form;
    let swatch = move |i: usize| {
        let c = PALETTE[i];
        let [r, g, b] = c;
        button(dynamic(
            || Glyph::Check,
            13,
            move || {
                if rgb(&f.color.get()) == Some(c) {
                    FRAME
                } else {
                    Color::rgb(r, g, b)
                }
            },
        ))
        .label(format!("Color {}", hex(c)))
        .background(Color::rgb(r, g, b))
        .radius(4)
        .height(23)
        .enabled(move || ui.selected())
        .on_press(move || f.color.set(hex(c)))
    };
    col!{
        heading("Material",Glyph::Material,"Surface"),
        col!{
            row!{
                row!{material_ball(f)}.width(70).height(70).radius(6).background(WELL),
                col!{
                    row!{label("Base color").grow(1),field(ui,f.color).width(80)}.fill_width(),
                    row!{
                        small("Metal"),field(ui,f.metallic).width(35),
                        small("Rough"),field(ui,f.roughness).width(35)
                    }.gap(6).fill_width()
                }.gap(8).grow(1)
            }.gap(12).fill_width(),
            row!{}.children((0..PALETTE.len()).map(move|i|swatch(i).bind_width(move||(ui.panels.width(false)-59)/8))).fill_width().gap(5)
        }.gap(9).padding(12).fill_width()
    }.fill_width()
}
fn sound_toggle(title: &'static str, state: State<bool>) -> Button {
    caption(title)
        .background(move || if state.get() { ACTIVE } else { TILE })
        .foreground(move || if state.get() { BLUE } else { TEXT })
        .on_press(move || state.update(|v| *v = !*v))
}

fn sound(ui: Ui) -> impl View {
    use rnkit_game::scene::SoundBus;
    let s = ui.form.sound;
    let body = move || ui.panels.width(false) - 24;
    let distance = move || (body() - 68 - 34 - 22 - 20) / 2;
    let has_clip = move || !s.clip.get().trim().is_empty();
    let bus = move || {
        named(
            control(button(
                text(move || match s.bus.get() {
                    SoundBus::Music => "Music",
                    SoundBus::Effects => "Effects",
                    SoundBus::Voice => "Voice",
                    SoundBus::Ambience => "Ambience",
                    SoundBus::Ui => "UI",
                })
                .font_size(12),
            )),
            "Next audio bus",
        )
        .on_press(move || {
            s.bus.update(|v| {
                *v = match *v {
                    SoundBus::Effects => SoundBus::Voice,
                    SoundBus::Voice => SoundBus::Ambience,
                    SoundBus::Ambience => SoundBus::Music,
                    SoundBus::Music => SoundBus::Ui,
                    SoundBus::Ui => SoundBus::Effects,
                }
            })
        })
    };
    let next = icon("Next audio clip", Glyph::Next)
        .width(26)
        .enabled(move || ui.snapshot.with(|v| !v.library.clips.is_empty()))
        .on_press(move || {
            let current = s.clip.get();
            if let Some(value) = ui.snapshot.with(|v| {
                let choices = &v.library.clips;
                let i = choices
                    .iter()
                    .position(|id| id == &current)
                    .map_or(0, |i| i + 1);
                choices.get(i % choices.len().max(1)).cloned()
            }) {
                s.clip.set(value);
            }
        });
    col!{
        heading("Audio",Glyph::Sound,"Scene"),
        col!{
            row!{
                text(move||ui.snapshot.with(|v|match v.library.clips.len(){
                    0=>"No clips in library".to_owned(),1=>"1 project clip".to_owned(),n=>format!("{n} project clips")
                })).font_size(11).foreground(QUIET).grow(1),
                sound_toggle("Listener",s.listener).width(80)
            }.fill_width().gap(6),
            row!{
                field(ui,s.clip).placeholder("Audio asset ID").grow(1),
                next,icon("Remove audio clip",Glyph::Close).enabled(has_clip).width(26).on_press(move||s.clip.set(String::new()))
            }.gap(4).fill_width(),
            when(has_clip,move||col!{
                row!{label("Bus").width(48),bus().bind_width(move||body()-122),sound_toggle("Loop",s.looping).width(62)}.gap(6).bind_width(body),
                row!{label("Gain").width(48),field(ui,s.gain).bind_width(move||body()-164),small("Priority").width(48),field(ui,s.priority).width(50)}.gap(6).bind_width(body),
                row!{sound_toggle("Spatial",s.spatial).width(68),
                    small("Near").width(34),field(ui,s.near).bind_width(distance),small("Far").width(22),field(ui,s.far).bind_width(distance)
                }.gap(5).bind_width(body)
            }.gap(6).bind_width(body)).bind_width(body)
        }.gap(6).padding(12).fill_width()
    }.fill_width()
}
fn properties(ui: Ui) -> impl View {
    let s = ui.snapshot;
    let f = ui.form;
    let selected_icon = move || {
        s.with(|v| {
            if v.form
                .as_ref()
                .is_some_and(|p| p.component_attached(rnkit_game::scene::Waypoint::KEY))
            {
                Glyph::Waypoint
            } else if v.terrain.is_some() {
                Glyph::Material
            } else if v.tiles.is_some() {
                Glyph::Grid
            } else if v.route_selected {
                Glyph::Route
            } else if v.mode == ViewMode::Spatial
                && v.form.as_ref().is_some_and(|p| p.model_asset.is_some())
            {
                Glyph::Cube
            } else if v.form.as_ref().is_some_and(|p| {
                p.sprite_image.is_some() && (v.mode == ViewMode::Planar || p.primitive.is_none())
            }) {
                Glyph::Image
            } else {
                shape_icon(v.form.as_ref().and_then(|p| p.primitive.map(|m| m.shape)))
            }
        })
    };
    let name = field(ui, f.name).placeholder("Object name");
    let rename = name.handle();
    ui.keys.attach(actions::Field::Name, rename);
    col!{
        col!{
            row!{
                dynamic(selected_icon,20,move||if matches!(selected_icon(),Glyph::Waypoint|Glyph::Route|Glyph::Image|Glyph::Grid|Glyph::Material){MINT}else{AMBER}),
                name.grow(1),
                named(control(button(dynamic(
                    move||s.with(|v|if v.form.as_ref().is_some_and(|p|p.visible){Glyph::Eye}else{Glyph::Hidden}),16,||TEXT
                ))),"Visibility").background(BAR).width(27).on_press(move||ui.send(Command::Visibility))
            }.gap(7).fill_width(),
            row!{
                label("Parent").width(51),field(ui,f.parent).placeholder("Root").width(53),
                parent::button_for(ui).grow(1),
                icon("Move to root",Glyph::Unlink).width(22)
                    .enabled(move||s.with(|v|v.form.as_ref().is_some_and(|p|p.parent.is_some())))
                    .on_press(move||parent::detach(ui))
            }.gap(7).fill_width()
        }.padding(12).gap(7).fill_width(),
        when(move||s.with(|v|v.tiles.is_some()),move||tiles::panel(ui)).fill_width(),
        when(move||s.with(|v|v.terrain.is_some()),move||terrain::panel(ui)).fill_width(),
        when(move||s.with(|v|v.animator.is_some()),move||animator::panel(ui)).fill_width(),
        when(move||s.with(|v|!v.scripts.is_empty()),move||brain::panel(ui)).fill_width(),
        heading("Transform",Glyph::Move,"Local"),
        col!{
            vector(ui,"Position",f.position,0.01),
            vector(ui,"Rotation",f.rotation,0.5),
            vector(ui,"Scale",f.scale,0.01)
        }.padding(12).gap(6).fill_width(),
        col!{}.children(f.custom.map(move |c|components::panel(ui,c))).fill_width(),
        when(move||s.with(|v|v.form.as_ref().is_some_and(|p|v.tiles.is_none() && v.terrain.is_none() && !p.component_attached(rnkit_game::scene::Character::KEY))),move||col!{
            heading("Motion",Glyph::Motion,"Per second"),
            col!{
                vector(ui,"Velocity",f.linear,0.01),
                vector(ui,"Spin",f.spin,0.5)
            }.padding(12).gap(6).fill_width()
        }.fill_width()).fill_width(),
        when(move||s.with(|v|v.form.as_ref().is_some_and(|p|p.primitive.is_some())),move||material(ui)).fill_width(),
        sound(ui)
    }.fill_width()
}
// The selection can change during playback. Keep the inspector reactive
// without updating any edit fields or rebuilding them on every tick.
fn preview(ui: Ui) -> impl View {
    let s = ui.snapshot;
    let value = move |name: &'static str, get: fn(&Inspector) -> Vec3| {
        row! {
            small(name).width(62),
            text(move || s.with(|v| v.form.as_ref().map(|item| {
                live::vector(get(item))
            }).unwrap_or_default())).font_size(12).lines(1).ellipsis()
                .text_align(TextAlign::End).foreground(TEXT).grow(1)
        }
        .gap(6)
        .height(24)
        .fill_width()
    };
    col! {
        heading("Game preview", Glyph::Game, "Read only"),
        scroll_view(when(move || s.with(|v| v.form.is_some()), move || col! {
            row! {
                text(move || s.with(|v| v.form.as_ref().map(|p| p.name.clone()).unwrap_or_default()))
                    .font_size(14).font_weight(FontWeight::Semibold).foreground(INK)
                    .text_align(TextAlign::Start).lines(1).ellipsis().grow(1),
                text(move || s.with(|v| v.form.as_ref().map(|p|
                        if p.model_asset.is_some() && v.mode==ViewMode::Spatial{"3D model".to_string()}
                        else if p.sprite_image.is_some() && (v.mode==ViewMode::Planar || p.primitive.is_none()){"2D sprite".to_string()}
                        else{p.primitive.map(|p|format!("{:?}",p.shape)).unwrap_or_else(||"Group".into())}
                    ).unwrap_or_default()))
                    .font_size(11).foreground(QUIET)
            }.gap(6).height(30).fill_width(),
            live::values(ui),
            col! {
                row! {label("Scene values"), spacer(), small("X    Y    Z")}.fill_width(),
                value("Position", |v| v.position),
                value("Rotation °", |v| v.degrees),
                value("Scale", |v| v.scale)
            }.gap(4).padding(10).radius(4).background(WELL).fill_width(),
            labeled("Frame selection", Glyph::Frame, BLUE).height(30).fill_width()
                .on_press(move || ui.send(Command::Focus)),
            small("Stop playback to edit the scene.")
        }.gap(10).padding(12).fill_width())
            .otherwise(||small("Pick a row in the hierarchy.").height(52)).fill_width())
            .vertical().fill_width().grow(1)
    }.fill()
}

pub(super) fn panel(ui: Ui) -> impl View {
    let s = ui.snapshot;
    col!{
        row!{
            glyph(Glyph::Inspect,16,TEXT),headline("Inspector").grow(1),
            when(move||ui.selected()&&!ui.has_pending(),move||
                actions::tooltip(labeled("Copy Rust",Glyph::Copy,MINT),ui,"Copy Rust")
                    .width(88).height(24).background(WELL).on_press(move||copy_rust(ui))
            ).otherwise(move||text(move||match ui.pending(){Err(_)=>"Check input",Ok(Some(_))=>"Pending",_=>""})
                .font_size(11).height(24).foreground(move||if ui.pending().is_err(){DANGER}else{AMBER})).width(88).height(24),
            text(move||s.with(|v|v.form.as_ref().map(|p|format!("#{}",p.id.0)).unwrap_or_default())).font_size(11).foreground(QUIET)
        }.gap(7).padding_x(12).height(38).fill_width().background(BAR),
        when(move||ui.selected(),move||col!{
            scroll_view(properties(ui)).vertical().fill_width().grow(1),
            view().height(1).fill_width().background(FRAME),
            row!{
                caption("Reset").width(74).background(BAR).on_press(move||ui.reset_form()),
                actions::tooltip(labeled("Apply changes",Glyph::Check,BLUE),ui,"Apply changes")
                    .background(move||if ui.has_pending(){ACTIVE}else{TILE}).on_press(move||apply(ui)).grow(1)
            }.gap(6).padding(12).height(50).fill_width()
        }.fill_height().fill_width())
            .otherwise(move||when(move||!ui.editing(),move||preview(ui)).otherwise(move||col!{
                col!{
                    view().height(20),
                    glyph(Glyph::Cube,33,QUIET),
                    text("Select an object").font_size(14).font_weight(FontWeight::Medium).foreground(INK),
                    text("Pick in the viewport or hierarchy.").font_size(12).foreground(QUIET),
                    view().height(20)
                }.gap(10).fill_width(),
                story::panel(ui).grow(1)
            }.fill()).fill()).fill_width().grow(1)
    }.bind_width(move||ui.panels.width(false)).fill_height().background(PANEL)
}
