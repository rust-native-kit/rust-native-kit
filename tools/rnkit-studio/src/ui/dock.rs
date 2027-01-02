//! Project browser, bounded message history, and reproducible tick preview.
use super::*;
use rnkit_game::scene::AssetId;

/// Component links use a focused picker. The Project toolbar accepts all
/// supported kinds from a single native dialog, including at compact widths.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Filter {
    Images,
    Models,
    Audio,
}
impl Filter {
    fn token(self) -> &'static str {
        match self {
            Self::Images => "type:image",
            Self::Models => "type:model",
            Self::Audio => "type:audio",
        }
    }
    fn parse(search: &str) -> (Option<Self>, &str) {
        for kind in [Self::Images, Self::Models, Self::Audio] {
            if let Some(rest) = search.strip_prefix(kind.token())
                && (rest.is_empty() || rest.starts_with(' '))
            {
                return (Some(kind), rest.trim());
            }
        }
        (None, search)
    }
    fn ids(self, snapshot: &Snapshot) -> &[String] {
        let library = &snapshot.library;
        match self {
            Self::Images => &library.images,
            Self::Models => &library.models,
            Self::Audio => &library.clips,
        }
    }
}

pub(super) fn show_visuals(ui: Ui, model: bool) {
    ui.maximized.set(false);
    ui.tab.set(Tab::Project);
    ui.dock.set(true);
    let filter = if model {
        Filter::Models
    } else {
        Filter::Images
    };
    ui.search.set(filter.token().into());
    let current = ui.snapshot.with(|s| {
        let p = s.form.as_ref()?;
        let id = if model {
            p.model_asset.as_ref()?
        } else {
            p.sprite_image.as_ref()?
        };
        filter
            .ids(s)
            .binary_search_by(|name| name.as_str().cmp(id.as_str()))
            .ok()
    });
    ui.asset.set(current.unwrap_or(0));
    if ui.snapshot.with(|s| filter.ids(s).is_empty()) {
        if !ui.snapshot.with(|s| s.importing) {
            choose_file(ui, Some(filter));
        }
    } else {
        let kind = if model { "a GLB" } else { "an image" };
        ui.report(format!(
            "Choose {kind} in Project, then Assign to this object."
        ));
    }
}

fn choose_file(ui: Ui, filter: Option<Filter>) {
    use rust_native::device::{self, Answer};
    let Some(handle) = ui.sender.with(|h| h.pinned()) else {
        return;
    };
    let files = device::files();
    let files = match filter {
        Some(Filter::Images) => files.types(["png", "jpg", "jpeg", "webp"]),
        Some(Filter::Models) => files.types(["glb"]),
        Some(Filter::Audio) => files.types(["wav", "ogg"]),
        None => files.types(["png", "jpg", "jpeg", "webp", "glb", "wav", "ogg"]),
    };
    files.copy(move |answer| {
        if handle.generation().is_none() {
            return;
        }
        match answer {
            Answer::Ok(file) => {
                let ext = std::path::Path::new(&file.name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let command = match ext.as_str() {
                    "glb" if file.size <= rnkit_game::assets::MAX_GLB_BYTES as u64 => {
                        Command::AddModel(file.name, file.path)
                    }
                    "glb" => {
                        return ui
                            .report("Choose a GLB with embedded textures up to 64 MiB.".into());
                    }
                    "wav" | "ogg"
                        if file.size
                            <= rnkit_game::assets::ClipBudget::default().max_file_bytes as u64 =>
                    {
                        Command::AddAudio(file.name, file.path)
                    }
                    "wav" | "ogg" => {
                        return ui.report(
                            "Choose a short clip up to 16 MiB. Stream longer files from the SDK."
                                .into(),
                        );
                    }
                    "png" | "jpg" | "jpeg" | "webp" if file.size <= (32 << 20) => {
                        Command::AddImage(file.name, file.path)
                    }
                    "png" | "jpg" | "jpeg" | "webp" => {
                        return ui.report("Choose a PNG, JPEG or WebP image up to 32 MiB.".into());
                    }
                    _ => {
                        return ui.report("Choose a GLB, PNG, JPEG, WebP, WAV or Ogg file.".into());
                    }
                };
                if handle.try_send(command).is_err() {
                    ui.report("Studio is busy. Add the file again.".into());
                }
            }
            Answer::Nothing => {}
            Answer::Denied => ui.report("Access to the selected file was denied.".into()),
            Answer::Unsupported => ui.report(
                "File picker unavailable. Add an entry to the asset list and refresh.".into(),
            ),
        }
    });
}

pub(super) fn panel(ui: Ui) -> impl View {
    let tab = ui.tab;
    let button_for = move |title, symbol, which| {
        let on = move || tab.get() == which && ui.dock.get();
        named(control(button(row!{
            dynamic(move||symbol,14,move||if on(){BLUE}else{QUIET}),
            text(title).font_size(12).font_weight(FontWeight::Medium).foreground(move||if on(){INK}else{QUIET})
        }.gap(6))),title)
        .height(25).width(93).background(move||if on(){TILE}else{BAR})
        .on_press(move||{tab.set(which);ui.dock.set(true);})
    };
    col!{
        row!{
            button_for("Project",Glyph::Project,Tab::Project),
            button_for("Console",Glyph::Console,Tab::Console),
            button_for("Timeline",Glyph::Clock,Tab::Timeline),
            spacer(),
            named(control(button(dynamic(move||if ui.dock.get(){Glyph::Down}else{Glyph::Next},14,||TEXT))),"Toggle dock")
                .width(24).height(23).background(BAR).on_press(move||ui.dock.update(|v|*v = !*v))
        }.gap(3).padding_x(7).height(33).fill_width().background(BAR),
        when(move||ui.dock.get(),move||{
            col!{
                when(move||tab.get()==Tab::Project,move||project(ui)).fill_width(),
                when(move||tab.get()==Tab::Console,move||console(ui)).fill_width(),
                when(move||tab.get()==Tab::Timeline,move||timeline(ui)).fill_width(),
            }.fill_width().height(96).background(PANEL)
        }).fill_width()
    }.fill_width()
}
fn project(ui: Ui) -> impl View {
    let s = ui.snapshot;
    let results = memo(move || {
        s.with(|v| {
            let q = ui.search.get().trim().to_lowercase();
            let (kind, q) = Filter::parse(&q);
            let filter = || {
                v.library.assets.iter().filter(|(id, path)| {
                    kind.is_none_or(|k| k.ids(v).binary_search(id).is_ok())
                        && (q.is_empty()
                            || id.to_lowercase().contains(q)
                            || path.to_lowercase().contains(q))
                })
            };
            let count = filter().count();
            let index = ui.asset.get() % count.max(1);
            (index, count, filter().nth(index).cloned())
        })
    });
    let asset = move |kind: Filter| {
        results.with(|r| {
            r.2.as_ref().and_then(|(id, _)| {
                s.with(|v| kind.ids(v).binary_search(id).ok().map(|_| id.clone()))
            })
        })
    };
    let clip = move || asset(Filter::Audio);
    let model = move || asset(Filter::Models);
    let visual = move || {
        model()
            .or_else(|| asset(Filter::Images))
            .and_then(|id| AssetId::new(id).ok())
    };
    let filter = move |name, glyph, kind: Filter| {
        let active = move || ui.search.with(|q| Filter::parse(q.trim()).0 == Some(kind));
        icon(name, glyph)
            .width(25)
            .background(move || if active() { ACTIVE } else { PANEL })
            .on_press(move || {
                let q = ui.search.get();
                let (_, text) = Filter::parse(q.trim());
                let query = if active() {
                    text.to_string()
                } else {
                    format!("{} {text}", kind.token()).trim_end().to_string()
                };
                ui.search.set(query);
                ui.asset.set(0);
            })
    };
    let tale = move || {
        let id = results.with(|v| v.2.as_ref().map(|v| v.0.clone()))?;
        s.with(|v| v.library.stories.iter().position(|file| file.id == id))
    };
    let available = move || ui.editing() && s.with(|v| !v.importing);
    let step = move |name, symbol, forward| {
        icon(name, symbol)
            .width(22)
            .height(23)
            .enabled(move || results.with(|v| v.1 > 1))
            .on_press(move || {
                let (i, n) = results.with(|v| (v.0, v.1.max(1)));
                ui.asset.set((if forward { i + 1 } else { i + n - 1 }) % n);
            })
    };
    row!{
        when(move||layout::workspace_width(ui)>=740.,move||col!{
            row!{glyph(Glyph::Folder,16,AMBER),headline("Project").grow(1)}.gap(7).fill_width(),
            row!{
                glyph(Glyph::Scene,14,BLUE),text(move||s.with(|v|v.source.clone())).font_size(11)
                    .text_align(TextAlign::Start).lines(1).ellipsis().foreground(TEXT).grow(1)
            }.gap(7).fill_width(),
            row!{
                glyph(Glyph::File,14,QUIET),
                text(move||s.with(|v|format!("{} asset{}",v.library.assets.len(),if v.library.assets.len()==1{""}else{"s"}))).font_size(11).foreground(QUIET),
                text(move||s.with(|v|format!("{} prefab{}",v.library.prefabs.len(),if v.library.prefabs.len()==1{""}else{"s"}))).font_size(11).foreground(QUIET),
                spacer()
            }.gap(7).fill_width()
        }.width(163).padding(11).gap(8).fill_height().background(WELL)).bind_width(move||if layout::workspace_width(ui)>=740.{163}else{0}),
        col!{
            row!{
                row!{glyph(Glyph::Search,14,QUIET),entry(ui.search).placeholder("Search assets").on_change(move|q|{ui.search.set(q);ui.asset.set(0);}).grow(1)}
                    .padding_x(7).gap(3).background(WELL).radius(4).grow(1),
                when(move||layout::workspace_width(ui)>=500.,move||row!{
                    filter("Show images",Glyph::Image,Filter::Images),
                    filter("Show models",Glyph::Cube,Filter::Models),
                    filter("Show audio",Glyph::Sound,Filter::Audio)
                }.gap(2)).bind_width(move||if layout::workspace_width(ui)>=500.{79}else{0}),
                actions::tooltip(icon("Refresh",Glyph::Sync),ui,"Refresh").background(BAR).on_press(move||ui.send(Command::Refresh)),
                platform::tip(labeled("Add asset",Glyph::Plus,MINT),"Add a GLB model, PNG, JPEG, WebP, WAV or Ogg file").width(94)
                    .enabled(available).on_press(move||choose_file(ui,None)),
                platform::tip(labeled("Import",Glyph::Download,TEXT),"Rebuild the asset bundle from the project files").width(77)
                    .enabled(move||ui.editing()&&s.with(|v|!v.importing&&!v.library.assets.is_empty())).on_press(move||ui.send(Command::Import))
            }.gap(6).fill_width(),
            row!{
                dynamic(move||if model().is_some(){Glyph::Cube}else if visual().is_some(){Glyph::Image}else if clip().is_some(){Glyph::Sound}else{Glyph::File},19,move||if clip().is_some()||visual().is_some(){MINT}else{QUIET}),
                col!{
                    text(move||results.with(|r|r.2.as_ref().map(|v|v.0.clone()).unwrap_or_else(||
                        if ui.search.with(|q|q.trim().is_empty()){"No assets in this project".into()}else{"No matching assets".into()})))
                        .font_size(12).foreground(TEXT).font_weight(FontWeight::Medium).text_align(TextAlign::Start).lines(1).ellipsis().fill_width(),
                    text(move||results.with(|r|r.2.as_ref().map(|(id,details)|if s.with(|v|v.referenced.contains(id.as_str())){format!("In scene  ·  {details}")}else{details.clone()}).unwrap_or_else(||
                        if ui.search.with(|q|q.trim().is_empty()){"Add a model, image or audio clip.".into()}else{"Try a different ID or path.".into()})))
                        .font_size(11).foreground(QUIET).text_align(TextAlign::Start).lines(1).ellipsis().fill_width()
                }.gap(3).grow(1),
                when(move||clip().is_some(),move||caption("Assign").width(60).enabled(move||ui.selected()).on_press(move||{
                    if let Some(id)=clip() {
                        layout::show(ui,false,false);
                        ui.form.sound.clip.set(id.clone());
                        ui.report(format!("Assigned {id} to the draft. Apply or save to keep it."));
                    }
                })),
                when(move||tale().is_some(),move||caption("Edit").width(60).on_press(move||{
                    if let Some(at)=tale() {
                        ui.story.set(at);
                        layout::show(ui,false,false);
                        ui.send(Command::ClearSelection);
                    }
                })),
                when(move||visual().is_some(),move||row!{
                    platform::tip(caption("Place"),"Place a model in 3D or a sprite in 2D at the view center".to_string())
                        .width(56).enabled(available).on_press(move||{
                            if let Some(id)=visual(){ui.send(Command::RequestVisual(id,None));}
                        }),
                    platform::tip(caption("Assign"),"Use this model or image on the selected object".to_string())
                        .width(60).enabled(move||available()&&ui.selected()).on_press(move||{
                            if let Some(id)=visual() && let Some(target)=s.with(|v|v.form.as_ref().map(|f|f.id)){
                                ui.send(Command::RequestVisual(id,Some(target)));
                            }
                        })
                }.gap(5)),
                step("Previous asset",Glyph::Previous,false),
                text(move||results.with(|(i,n,_)|format!("{} / {n}",(i+1).min(*n)))).font_size(11).foreground(QUIET),
                step("Next asset",Glyph::Next,true)
            }.gap(6).fill_width()
        }.padding(12).gap(11).grow(1)
    }.gap(1).height(96).fill_width()
}
fn console(ui: Ui) -> impl View {
    row!{
        scroll_view(switch_view(move||ui.log.get(),move|messages|{
            let blank=messages.is_empty();
            col!{}.children(messages.into_iter().rev().map(|v|{
                text(v).font_size(12).foreground(TEXT).text_align(TextAlign::Start).lines(3).ellipsis().fill_width()
            })).children(blank.then(||small("No messages"))).gap(5).fill_width()
        }).fill_width()).vertical().fill_height().grow(1),
        caption("Clear").width(55).on_press(move||ui.log.update(|v|v.clear()))
    }.gap(8).height(96).padding(12).fill_width()
}
fn timeline(ui: Ui) -> impl View {
    let rate = ui.snapshot.with(|s| s.rate) as u64;
    let limit = 5 * rate;
    let ruler = canvas()
        .dimensions(360, 29)
        .alt("Seek to a simulation tick in the first five seconds")
        .draw(move |d| {
            d.fill_rect(0., 0., 360., 29., WELL);
            for i in 0..=50 {
                let x = 5. + i as f32 * 7.;
                d.line(
                    (
                        x,
                        if i % 10 == 0 {
                            5.
                        } else if i % 5 == 0 {
                            12.
                        } else {
                            18.
                        },
                    ),
                    (x, 25.),
                    if i % 10 == 0 { TEXT } else { MUTED },
                    1.,
                );
            }
            let at = 5. + 350. * ui.tick.get().min(limit) as f32 / limit as f32;
            d.line((at, 0.), (at, 29.), AMBER, 1.8);
            d.fill_rect(at - 4., 1., 8., 5., AMBER);
        })
        .on_pointer(move |event| {
            if event.phase == PointerPhase::Up {
                ui.send(Command::Seek(
                    (((event.x - 5.) / 350.).clamp(0., 1.) * limit as f32).round() as u64,
                ));
            }
        });
    col!{
        row!{
            glyph(Glyph::Clock,14,BLUE),
            text(move||format!("Tick {}   /   {:.3} s",ui.tick.get(),ui.tick.get() as f64/rate as f64))
                .font_size(12).font_weight(FontWeight::Medium).foreground(INK),
            spacer(),small("Seek with neutral input"),
            icon("Rewind",Glyph::Previous).background(BAR).on_press(move||ui.send(Command::Seek(0))),
            icon("Advance one tick",Glyph::Step).background(BAR).on_press(move||ui.send(Command::Step))
        }.gap(7).fill_width(),
        row!{spacer(),small("0 s"),ruler,small("5 s"),spacer()}.gap(8).fill_width()
    }.gap(8).padding(12).height(96).fill_width()
}
