//! Window chrome and viewport tools. Tint follows the command state, including
//! changes originating from the viewport instead of the button itself.
use super::*;

pub(super) fn header(ui: Ui) -> impl View {
    let s = ui.snapshot;
    let env = environment();
    let transport = move |name, symbol, command: Command, enabled: fn(Playback) -> bool, tint| {
        let ok = move || s.with(|v| enabled(v.state));
        actions::tooltip(
            named(
                control(button(dynamic(
                    move || symbol,
                    17,
                    move || if ok() { tint } else { MUTED },
                ))),
                name,
            ),
            ui,
            name,
        )
        .width(37)
        .height(28)
        .background(move || {
            if symbol == Glyph::Play && !ui.editing() {
                Color::rgb(41, 84, 73)
            } else {
                TILE
            }
        })
        .enabled(ok)
        .on_press(move || ui.send(command.clone()))
    };
    let history = move |name, symbol, command: Command, available: fn(&Snapshot) -> bool| {
        let ok = move || {
            ui.editing()
                && (if ui.has_pending() {
                    symbol == Glyph::Undo
                } else {
                    s.with(available)
                })
        };
        actions::tooltip(
            named(
                control(button(dynamic(
                    move || symbol,
                    16,
                    move || if ok() { TEXT } else { MUTED },
                ))),
                name,
            ),
            ui,
            name,
        )
        .background(PANEL)
        .width(28)
        .enabled(ok)
        .on_press(move || ui.send(command.clone()))
    };
    row!{
        row!{
            when(move||ui.panels.compact(),move||layout::switcher(ui)).otherwise(move||row!{
                glyph(Glyph::Logo,27,INK),
                text("RNKit Studio").font_size(15).font_weight(FontWeight::Semibold).foreground(INK),
                view().width(5),separator(),view().width(3),
                glyph(Glyph::Scene,16,QUIET)
            }.gap(8)),
            text(move||s.with(|v|v.title.clone())).font_size(13).font_weight(FontWeight::Medium)
                .text_align(TextAlign::Start).foreground(TEXT).lines(1).ellipsis().min_width(0).max_width(170),
            text(move||if ui.has_pending()||s.with(|v|v.dirty){"●"}else{""}).foreground(AMBER).font_size(10),
            spacer()
        }.gap(8).grow(1),
        row!{
            game::launch(ui),
            transport("Play",Glyph::Play,Command::Play,|v|v!=Playback::Playing,MINT),
            transport("Pause",Glyph::Pause,Command::Pause,|v|v==Playback::Playing,INK),
            transport("Step",Glyph::Step,Command::Step,|_|true,INK),
            transport("Stop",Glyph::Stop,Command::Stop,|v|v!=Playback::Editing,DANGER)
        }.gap(2).padding(2).background(WELL).radius(6),
        row!{
            spacer(),
            actions::selector(ui),separator(),
            history("Undo",Glyph::Undo,Command::Undo,|v|v.undo),
            history("Redo",Glyph::Redo,Command::Redo,|v|v.redo),
            separator(),
            icon("Restore draft",Glyph::Restore).enabled(move||ui.editing()&&s.with(|v|v.has_draft))
                .on_press(move||ui.send(Command::Recover)),
            when(move||env.width()>=1240.,move||actions::tooltip(labeled("Save copy",Glyph::Copy,TEXT),ui,"Save copy").width(96).background(BAR).enabled(move||ui.editing()).on_press(move||ui.send(Command::Copy)))
                .otherwise(move||actions::tooltip(icon("Save copy",Glyph::Copy),ui,"Save copy").enabled(move||ui.editing()).on_press(move||ui.send(Command::Copy))),
            when(move||ui.panels.compact(),move||actions::tooltip(icon("Save",Glyph::Save),ui,"Save")
                .background(ACTIVE).enabled(move||ui.editing()).on_press(move||ui.send(Command::Save)))
                .otherwise(move||actions::tooltip(labeled("Save",Glyph::Save,BLUE),ui,"Save").width(74).background(ACTIVE).enabled(move||ui.editing()).on_press(move||ui.send(Command::Save)))
        }.gap(5).grow(1)
    }.padding_x(14).height(46).fill_width().background(PANEL)
}
pub(super) fn tools(ui: Ui) -> impl View {
    let s = ui.snapshot;
    let mode = move |name, mode| {
        let active = move || s.with(|v| v.mode == mode);
        caption(name)
            .width(33)
            .height(24)
            .foreground(move || if active() { INK } else { QUIET })
            .background(move || if active() { ACTIVE } else { WELL })
            .on_press(move || ui.send(Command::Mode(mode)))
    };
    let toggle = move |name, symbol, command: Command, active: fn(&Snapshot) -> bool| {
        let on = move || s.with(active);
        actions::tooltip(
            named(
                control(button(dynamic(
                    move || symbol,
                    17,
                    move || if on() { AMBER } else { TEXT },
                ))),
                name,
            ),
            ui,
            name,
        )
        .height(27)
        .width(29)
        .background(move || if on() { WARM } else { BAR })
        .on_press(move || ui.send(command.clone()))
    };
    let max = ui.maximized;
    let env = environment();
    let aux = move |name, symbol, command: Command| {
        actions::tooltip(icon(name, symbol), ui, name)
            .background(BAR)
            .on_press(move || ui.send(command.clone()))
    };
    row!{
        row!{mode("2D",ViewMode::Planar),mode("3D",ViewMode::Spatial)}.gap(1).padding(2).background(WELL).radius(6),
        view().width(4),separator(),view().width(2),
        toggle("Move",Glyph::Move,Command::Tool(Tool::Move),|s|s.tool==Tool::Move && s.tiles.as_ref().is_none_or(|p|p.brush.is_none())).enabled(move||ui.editing()),
        toggle("Rotate",Glyph::Rotate,Command::Tool(Tool::Rotate),|s|s.tool==Tool::Rotate).enabled(move||ui.editing()),
        toggle("Scale",Glyph::Scale,Command::Tool(Tool::Scale),|s|s.tool==Tool::Scale).enabled(move||ui.editing()),
        toggle("Rect tool",Glyph::Bounds,Command::Tool(Tool::Rect),|s|s.tool==Tool::Rect).enabled(move||ui.editing()),
        toggle("Transform tool",Glyph::Combined,Command::Tool(Tool::Transform),|s|s.tool==Tool::Transform).enabled(move||ui.editing()),
        toggle("Pan",Glyph::Pan,Command::Tool(Tool::Pan),|s|s.tool==Tool::Pan),
        toggle("Orbit",Glyph::Orbit,Command::Tool(Tool::Orbit),|s|s.tool==Tool::Orbit)
          .enabled(move||s.with(|v|v.mode==ViewMode::Spatial)),
        view().width(2),separator(),view().width(2),
        toggle("Snap",Glyph::Magnet,Command::Snap,|s|s.snap).enabled(move||ui.editing()),
        toggle("Grid",Glyph::Grid,Command::Grid,|s|s.grid).enabled(move||ui.editing()),
        spacer(),
        when(move||env.width()>1210.||max.get(),move||row!{aux("Zoom out",Glyph::ZoomOut,Command::Zoom(0.8)),aux("Zoom in",Glyph::ZoomIn,Command::Zoom(1.25))}.gap(3)),
        aux("Focus selection",Glyph::Frame,Command::Focus),
        aux("Home",Glyph::Home,Command::Home),
        separator(),
        actions::tooltip(named(control(button(dynamic(move||if max.get(){Glyph::Restore}else{Glyph::Maximize},16,move||if max.get(){AMBER}else{TEXT}))),"Expand viewport"),ui,"Expand viewport")
            .width(28).background(BAR).on_press(move||max.update(|v|*v = !*v))
    }.gap(3).padding_x(9).height(38).fill_width().background(BAR)
}
fn screen_picker(ui: Ui) -> impl View {
    let s = ui.snapshot;
    let active = move || s.with(|v| v.screen.preset != ScreenPreset::Free);
    let turn = move || s.with(|v| v.screen.preset.can_rotate());
    let guides = move || s.with(|v| v.screen.guides && v.screen.preset != ScreenPreset::Free);
    let chooser = named(
        control(button(row! {
            dynamic(move||s.with(|v| match v.screen.preset {
                ScreenPreset::Phone if !v.screen.rotated => Glyph::Phone,
                _ => Glyph::Display,
            }), 14, move||if active() { BLUE } else { QUIET }),
            text(move||s.with(|v| v.screen.label())).font_size(11).font_weight(FontWeight::Medium),
            glyph(Glyph::Down,11,QUIET)
        }.gap(5))),
        "Reference screen",
    )
    .height(22).width(123).foreground(TEXT).background(WELL)
    .on_press(move || {
        ui.keys.open(actions::Popup::Screens);
        ui.keys.index.set(s.with(|v| v.screen.preset as usize));
    });
    row! {
        chooser,
        when(active, move||row!{
            named(control(button(dynamic(||Glyph::RotateScreen,15,move||if turn(){TEXT}else{MUTED}))), "Rotate reference screen")
                .width(24).height(22).background(BAR).enabled(turn)
                .on_press(move||ui.send(Command::RotateScreen)),
            named(control(button(dynamic(||Glyph::Guides,15,move||if guides(){MINT}else{TEXT}))), "Toggle safe area and thirds")
                .width(24).height(22).background(move||if guides(){Color::rgb(32,69,64)}else{BAR})
                .on_press(move||ui.send(Command::ScreenGuides))
        }.gap(2))
    }.gap(3)
}

pub(super) fn footer(ui: Ui) -> impl View {
    let s = ui.snapshot;
    row!{
        dynamic(move||if ui.editing(){Glyph::Scene}else{Glyph::Game},14,move||if ui.editing(){BLUE}else{MINT}),
        text(move||s.with(|v|match v.state{
            Playback::Editing if v.mode==ViewMode::Spatial=>"Perspective",
            Playback::Editing=>"Orthographic",
            Playback::Playing=>"Game preview",
            Playback::Paused=>"Paused",
        })).font_size(11).font_weight(FontWeight::Medium).foreground(TEXT),
        separator(),
        text(move||s.with(|v|if v.state==Playback::Playing&&v.pilot.is_some(){
            match v.pilot_mode{
                Some(rnkit_game::scene::CharacterMode::Platformer)=>"A / D  Move   ·   Space  Jump   ·   J  Dash   ·   Esc  Stop",
                Some(rnkit_game::scene::CharacterMode::TopDown)=>"WASD  Move   ·   Esc  Stop",
                _=>"WASD  Move   ·   Space  Jump   ·   Esc  Stop",
            }.to_string()
        }else{v.form.as_ref().map(|p|p.name.clone()).unwrap_or_else(||"No selection".into())}))
            .foreground(QUIET).font_size(11).text_align(TextAlign::Start).lines(1).ellipsis().grow(1),
        screen_picker(ui),
        actions::tooltip(caption("Frame all"),ui,"Frame all").width(70).height(21).background(BAR).foreground(TEXT)
            .on_press(move||ui.send(Command::FrameAll)),
        separator(),
        text(move||s.with(|v|if v.tree.len()==1{"1 object".into()}else{format!("{} objects",v.tree.len())})).font_size(11).foreground(QUIET)
    }.height(27).padding_x(10).gap(9).background(PANEL).fill_width()
}
pub(super) fn status(ui: Ui) -> impl View {
    let s = ui.snapshot;
    row!{
        glyph(Glyph::Console,14,QUIET),
        text(move||ui.keys.prompt.get().map(|v|format!("{v}    •    X Y Z    Enter  Confirm    Esc  Cancel")).unwrap_or_else(||ui.pending().err().map(|e|format!("{e:#}")).unwrap_or_else(||ui.notice.get()))).foreground(move||if ui.keys.prompt.with(Option::is_some){AMBER}else if ui.pending().is_err(){DANGER}else{TEXT}).font_size(11).text_align(TextAlign::Start).lines(1).ellipsis().grow(1),
        dynamic(||Glyph::Clock,13,move||if ui.editing(){QUIET}else{MINT}),
        text(move||{
            let status=ui.status.get();
            if s.with(|v|v.state==Playback::Playing) {
                format!("{status}   /   tick {}",ui.tick.get())
            }else{status}
        }).foreground(TEXT).font_size(11).lines(1).ellipsis(),
        separator(),
        text(move||if ui.has_pending(){"Pending edits"}else if s.with(|v|v.dirty){"Modified"}else{"Saved"}).font_size(11).foreground(move||if ui.has_pending()||s.with(|v|v.dirty){AMBER}else{QUIET})
    }.height(25).padding_x(12).gap(9).fill_width().background(BAR)
}
