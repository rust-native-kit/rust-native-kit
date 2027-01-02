//! A bounded set of real controls over a depth-first projection of the scene.
use super::*;

fn visible<'a>(tree: &'a [TreeRow], folded: &BTreeSet<NodeId>, query: &str) -> Vec<&'a TreeRow> {
    let q = query.trim().to_lowercase();
    let mut hidden = None;
    tree.iter()
        .filter(|n| {
            if !q.is_empty() {
                return matches_query(n, &q);
            }
            if hidden.is_some_and(|depth| n.depth > depth) {
                return false;
            }
            hidden = (n.branch && folded.contains(&n.id)).then_some(n.depth);
            true
        })
        .collect()
}
use std::sync::Arc;

/// The native list owns just the visible row controls. IDs in this projection
/// are stable across scrolling, filtering, renames and hierarchy changes.
#[derive(Clone, Copy)]
pub(super) struct Outliner {
    handle: State<Option<ListHandle<TreeRow>>>,
    rows: State<Arc<[TreeRow]>>,
    clicked: State<Option<NodeId>>,
}
impl Outliner {
    pub fn new() -> Self {
        Self {
            handle: state(|| None),
            rows: state(|| Arc::from([])),
            clicked: state(|| None),
        }
    }
    fn jump(self, id: NodeId) {
        let Some(handle) = self.handle.get() else {
            return;
        };
        let rows = self.rows.get();
        if let Some(i) = rows.iter().position(|r| r.id == id) {
            let _ = handle.scroll_to_key(rows[i.saturating_sub(3)].id.0);
        }
    }
}
fn project(ui: Ui) -> Arc<[TreeRow]> {
    let tree = ui.snapshot.with(|v| v.tree.clone());
    ui.collapsed.with(|folded| {
        ui.filter.with(|q| {
            if folded.is_empty() && q.trim().is_empty() {
                return tree;
            }
            visible(&tree, folded, q).into_iter().cloned().collect()
        })
    })
}
fn reconcile(
    h: &ListHandle<TreeRow>,
    old: &[TreeRow],
    rows: &[TreeRow],
) -> Result<bool, ListError> {
    // Most edits are a rename or a visibility change. Keep the current
    // position and cell bindings in that case.
    if old.len() == rows.len() && old.iter().zip(rows).all(|(a, b)| a.id == b.id) {
        for (a, b) in old.iter().zip(rows).filter(|(a, b)| a != b) {
            h.replace(a.id.0, b.clone())?;
        }
        return Ok(false);
    }
    let start = old.iter().zip(rows).take_while(|(a, b)| a == b).count();
    let (a, b) = (&old[start..], &rows[start..]);
    if b.len() > a.len() && b.ends_with(a) {
        let added = b[..b.len() - a.len()].iter().cloned();
        if let Some(next) = a.first() {
            h.insert_before(next.id.0, added)?;
        } else {
            h.append(added)?;
        }
        return Ok(false);
    }
    if a.len() > b.len() && a.len() - b.len() < 8 && a.ends_with(b) {
        for row in &a[..a.len() - b.len()] {
            h.remove(row.id.0)?;
        }
        return Ok(false);
    }
    h.clear()?;
    h.append(rows.iter().cloned())?;
    Ok(true)
}
fn refresh(ui: Ui, anchor: Option<NodeId>) {
    let tree = ui.outliner;
    let next = project(ui);
    if let Some(h) = tree.handle.get() {
        let reset = reconcile(&h, &tree.rows.get(), &next);
        tree.rows.set(next);
        match reset {
            Ok(true) => {
                if let Some(id) = anchor {
                    tree.jump(id);
                }
            }
            Err(ListError::Detached) | Ok(false) => {}
            Err(e) => ui.report(format!("Can't refresh hierarchy • {e:?}")),
        }
    }
}
fn filter(ui: Ui, query: String) {
    ui.filter.set(query);
    refresh(ui, None);
    if let Some(h) = ui.outliner.handle.get() {
        h.scroll_to_start();
    }
}
fn toggle(ui: Ui, id: NodeId) {
    ui.collapsed.update(|v| {
        if !v.remove(&id) {
            v.insert(id);
        }
    });
    refresh(ui, Some(id));
}
pub(super) fn sync(ui: Ui, selected: bool, mut rebuild: bool) {
    let target = ui.snapshot.with(|s| s.form.as_ref().map(|n| n.id));
    let local = selected && ui.outliner.clicked.get() == target;
    if selected {
        ui.outliner.clicked.set(None);
    }
    if selected && let Some(id) = target {
        let tree = ui.snapshot.with(|v| v.tree.clone());
        if let Some(pos) = tree.iter().position(|r| r.id == id) {
            let mut parent = tree[pos].parent;
            let mut folded = ui.collapsed.get();
            for row in tree[..pos].iter().rev() {
                if parent.is_none() {
                    break;
                }
                if Some(row.id) == parent {
                    rebuild |= folded.remove(&row.id);
                    parent = row.parent;
                }
            }
            ui.collapsed.set_if_changed(folded);
            if !ui
                .filter
                .with(|q| matches_query(&tree[pos], &q.trim().to_lowercase()))
            {
                ui.filter.set(String::new());
                rebuild = true;
            }
        }
    }
    if rebuild {
        refresh(ui, target);
    }
    if selected
        && !local
        && let Some(id) = target
    {
        ui.outliner.jump(id);
    }
}
fn matches_query(n: &TreeRow, q: &str) -> bool {
    if let Some(id) = q.strip_prefix('#') {
        return id.parse::<u64>() == Ok(n.id.0);
    }
    q.is_empty() || n.name.to_lowercase().contains(q) || q.parse::<u64>() == Ok(n.id.0)
}
fn select(ui: Ui, id: NodeId) {
    if ui
        .snapshot
        .with(|s| s.form.as_ref().is_some_and(|p| p.id == id))
    {
        return;
    }
    ui.outliner.clicked.set(Some(id));
    ui.send(Command::Select(id));
}
pub(super) fn navigate(ui: Ui, key: &str) -> bool {
    if !layout::visible(ui, true) {
        return false;
    }
    let rows = ui.outliner.rows.get();
    if rows.is_empty() {
        return false;
    }
    let id = ui.snapshot.with(|s| s.form.as_ref().map(|v| v.id));
    let index = rows.iter().position(|n| Some(n.id) == id);
    let empty = ui.filter.with(|q| q.trim().is_empty());
    let target = match (key, index) {
        ("Down", Some(i)) => rows.get(i + 1),
        ("Up", Some(i)) => rows.get(i.saturating_sub(1)),
        ("Down", None) => rows.first(),
        ("Up", None) => rows.last(),
        ("Left" | "Right", Some(i)) if empty => {
            let row = &rows[i];
            let fold = key == "Left";
            if row.branch && ui.collapsed.with(|v| v.contains(&row.id)) != fold {
                toggle(ui, row.id);
                return true;
            }
            if fold {
                rows.iter().find(|r| Some(r.id) == row.parent)
            } else if row.branch {
                rows.get(i + 1)
            } else {
                None
            }
        }
        _ => return false,
    };
    if let Some(row) = target
        && Some(row.id) != id
    {
        ui.send(Command::Select(row.id));
    }
    true
}

fn branch(ui: Ui, n: TreeRow) -> impl View {
    let id = n.id;
    let selected = move || {
        ui.snapshot
            .with(|s| s.form.as_ref().is_some_and(|p| p.id == id))
    };
    let folded = move || ui.collapsed.with(|v| v.contains(&id));
    let tint = if !n.visible {
        MUTED
    } else if n.linked {
        BLUE
    } else if n.route
        || n.waypoint
        || n.sprite
        || n.model
        || n.light
        || n.tilemap
        || n.terrain
        || n.scenery
    {
        MINT
    } else if n.shape.is_some() {
        AMBER
    } else {
        TEXT
    };
    let icon = if n.linked {
        Glyph::Link
    } else if n.waypoint {
        Glyph::Waypoint
    } else if n.route {
        Glyph::Route
    } else if n.terrain {
        Glyph::Material
    } else if n.scenery {
        Glyph::Image
    } else if n.tilemap {
        Glyph::Grid
    } else if n.light {
        Glyph::Light
    } else if n.model {
        Glyph::Cube
    } else if n.sprite {
        Glyph::Image
    } else {
        shape_icon(n.shape)
    };
    let bg = move || if selected() { ACTIVE } else { PANEL };
    let name = n.name.clone();
    let tooltip = format!("{}   #{}", n.name, id.0);
    let row_button = platform::tip(
        control(button(
            row! {
                glyph(icon,15,tint),
                text(name).font_size(12).text_align(TextAlign::Start).lines(1).ellipsis()
                    .foreground(move||if !n.visible{QUIET}else if selected(){INK}else{TEXT}).grow(1)
            }
            .gap(5)
            .fill_width(),
        ))
        .label(n.name),
        tooltip,
    )
    .background(bg)
    .height(24)
    .on_press(move || select(ui, id));
    row!{
        view().width((n.depth.min(6)*10+1) as u16),
        when(move||n.branch,move||{
            named(control(button(dynamic(move||if folded(){Glyph::Next}else{Glyph::Down},13,||TEXT))),"Toggle branch")
                .width(15).height(23).background(bg).enabled(move||ui.filter.with(|v|v.trim().is_empty()))
                .on_press(move||toggle(ui,id))
        }).otherwise(||view().width(15)),
        row_button.grow(1),
        named(control(button(glyph(if n.local_visible{Glyph::Eye}else{Glyph::Hidden},14,if n.visible{QUIET}else{MUTED}))),"Toggle visibility")
            .background(bg).height(23).width(23).enabled(move||ui.editing()).on_press(move||ui.send(Command::Visible(id)))
    }.gap(2).padding_x(3).background(bg).radius(4).fill_width().height(25)
}
pub(super) fn hierarchy(ui: Ui) -> impl View {
    let search = entry(ui.filter)
        .placeholder("Find object or #ID")
        .on_change(move |text| filter(ui, text))
        .on_submit(move |_| {
            if let Some(id) = ui.outliner.rows.with(|v| v.first().map(|r| r.id)) {
                if let Some(h) = ui.keys.filter.get() {
                    h.blur();
                }
                select(ui, id);
                ui.outliner.jump(id);
            }
        });
    ui.keys.attach(actions::Field::Filter, search.handle());
    let s = ui.snapshot;
    let rows = project(ui);
    let items = list(rows.iter().cloned())
        .key(|r| r.id.0)
        .row_height(26)
        .render(move |row| branch(ui, row.clone()))
        .min_height(0)
        .min_width(0);
    ui.outliner.rows.set(rows);
    ui.outliner.handle.set(Some(items.handle()));
    let empty = move || ui.outliner.rows.with(|v| v.is_empty());
    let folded = move || !ui.collapsed.with(BTreeSet::is_empty);
    col!{
        row!{
            glyph(Glyph::Tree,16,TEXT),headline("Hierarchy").grow(1),
            actions::tooltip(icon("Duplicate",Glyph::Copy),ui,"Duplicate").background(BAR).width(23).enabled(move||ui.selected()).on_press(move||ui.send(Command::Duplicate)),
            actions::tooltip(icon("Delete",Glyph::Trash),ui,"Delete").background(BAR).width(23).enabled(move||ui.selected()).on_press(move||ui.send(Command::Delete))
        }.gap(7).padding_x(11).height(38).background(BAR).fill_width(),
        col!{
            row!{
                glyph(Glyph::Search,14,QUIET),
                search.grow(1),
                icon("Clear search",Glyph::Close).background(WELL).width(19).height(22).on_press(move||filter(ui,String::new()))
            }.gap(2).padding_x(6).height(26).radius(5).background(WELL).fill_width(),
            row!{
                named(control(button(dynamic(move||if folded(){Glyph::Next}else{Glyph::Down},13,||BLUE))),"Collapse / expand all groups")
                    .width(15).height(20).background(PANEL)
                    .enabled(move||ui.filter.with(|q|q.trim().is_empty())&&s.with(|v|v.tree.iter().any(|n|n.branch)))
                    .on_press(move||{
                        let next=if folded(){BTreeSet::new()}else{s.with(|v|v.tree.iter().filter(|r|r.branch).map(|r|r.id).collect())};
                        ui.collapsed.set(next);
                        refresh(ui,None);
                        if let Some(h)=ui.outliner.handle.get(){h.scroll_to_start();}
                    }),
                text(move||s.with(|v|v.title.clone())).font_size(12).font_weight(FontWeight::Semibold).foreground(INK)
                    .lines(1).ellipsis().text_align(TextAlign::Start).grow(1),
                text(move||if ui.filter.with(|v|v.trim().is_empty()){s.with(|v|v.tree.len().to_string())}else{format!("{}/{}",ui.outliner.rows.with(|v|v.len()),s.with(|v|v.tree.len()))}).foreground(QUIET).font_size(11),
                icon("Clear selection",Glyph::Close).width(19).height(22)
                    .enabled(move||s.with(|v|v.form.is_some())).on_press(move||ui.send(Command::ClearSelection))
            }.padding_x(6).height(24).gap(7).fill_width(),
            when(empty,move||text(move||if ui.filter.with(|v|v.trim().is_empty()){"Add a shape or group below"}else{"No matching objects"})
                .font_size(12).foreground(QUIET).height(38).fill_width()).fill_width(),
            items.fill_width().grow(1)
        }.padding(8).gap(5).fill_width().grow(1),
        line(),
        when(move||ui.editing(),move||col!{create(ui),line(),prefabs(ui)}.fill_width())
            .otherwise(move||col!{
                row!{
                    glyph(Glyph::Game,15,MINT),
                    text(move||s.with(|v|if v.state==Playback::Playing{"Playing"}else{"Paused"}))
                        .font_size(12).foreground(MINT).text_align(TextAlign::Start).grow(1),
                    small("Read only")
                }.gap(6).fill_width(),
                small("Select a row to inspect it."),
                labeled("Stop preview",Glyph::Stop,DANGER).fill_width().height(30)
                    .on_press(move||ui.send(Command::Stop))
            }.gap(9).padding(12).fill_width()).fill_width()
    }.bind_width(move||ui.panels.width(true)).fill_height().background(PANEL)
}
fn create(ui: Ui) -> impl View {
    let shape = move |label, kind| {
        let color = match kind {
            Some(Shape::Rectangle | Shape::Disc) => BLUE,
            Some(_) => AMBER,
            None => TEXT,
        };
        named(
            control(button(
                col! {
                    glyph(shape_icon(kind),19,color),text(label).font_size(11).foreground(TEXT)
                }
                .gap(3),
            )),
            label,
        )
        .height(45)
        .background(BAR)
        .enabled(move || ui.editing())
        .on_press(move || ui.send(Command::Add(kind, false)))
    };
    col!{
        row!{platform::tip(labeled("Create",Glyph::Down,BLUE).height(23)
                .enabled(move||ui.editing()).on_press(move||ui.keys.open(actions::Popup::Create)),
                "Add a shape, HUD widget or particle emitter".to_string()).grow(1),
            labeled("Child",Glyph::Folder,TEXT).background(PANEL).width(64).height(22)
                .enabled(move||ui.selected()).on_press(move||ui.send(Command::Add(None,true)))
        }.gap(6).fill_width(),
        row!{shape("Box",Some(Shape::Box)).grow(1),shape("Ball",Some(Shape::Sphere)).grow(1),shape("Cylinder",Some(Shape::Cylinder)).grow(1)}.gap(4).fill_width(),
        row!{shape("Rect",Some(Shape::Rectangle)).grow(1),shape("Disc",Some(Shape::Disc)).grow(1),shape("Group",None).grow(1)}.gap(4).fill_width()
    }.padding(10).gap(5).fill_width()
}
fn prefabs(ui: Ui) -> impl View {
    let chosen = move || {
        ui.snapshot.with(|s| {
            let v = &s.library.prefabs;
            v.get(ui.prefab.get() % v.len().max(1)).cloned()
        })
    };
    let multiple = move || ui.snapshot.with(|s| s.library.prefabs.len() > 1);
    let available = move || ui.snapshot.with(|s| !s.library.prefabs.is_empty());
    let linked = move || ui.selected() && ui.snapshot.with(|s| s.linked);
    let filename = move || {
        chosen()
            .and_then(|p| p.file_stem().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_default()
    };
    col!{
        row!{glyph(Glyph::Link,15,BLUE),headline("Prefabs").grow(1),
            labeled("Export",Glyph::Upload,TEXT).width(70).height(24).background(PANEL)
                .enabled(move||ui.selected()).on_press(move||ui.send(Command::Export))
        }.gap(6).fill_width(),
        when(available,move||col!{
            row!{
                when(multiple,move||named(control(button(row!{
                    text(filename).font_size(12).lines(1).ellipsis().text_align(TextAlign::Start).grow(1),
                    glyph(Glyph::Next,13,QUIET)
                }.padding_x(6).fill_width())),"Next prefab").background(WELL).fill_width()
                    .on_press(move||ui.prefab.update(|i|*i=i.wrapping_add(1))))
                  .otherwise(move||text(filename).font_size(12).lines(1).ellipsis()
                    .text_align(TextAlign::Start).foreground(TEXT).fill_width()).grow(1),
                caption("Insert").width(51)
                    .on_press(move||if let Some(p)=chosen(){ui.send(Command::Insert(p))}),
                when(move||ui.snapshot.with(|s|s.can_link),move||caption("Link").width(44)
                    .on_press(move||if let Some(p)=chosen(){ui.send(Command::Link(p))}))
            }.gap(4).height(26).fill_width(),
            when(linked,move||row!{
                caption("Sync").on_press(move||ui.send(Command::Sync)).grow(1),
                caption("Unlink").on_press(move||ui.send(Command::Unlink)).grow(1)
            }.gap(5).fill_width())
                .otherwise(move||text(move||if ui.snapshot.with(|s|s.can_link){"Link to sync future changes."}else{"Open a scene to link a prefab."}).font_size(11).foreground(QUIET).text_align(TextAlign::Start)).fill_width()
        }.gap(6).fill_width())
        .otherwise(move||col!{
            label("No prefabs yet"),
            text(move||if ui.selected(){"Export this selection to reuse it."}else{"Select an object to export it."})
                .font_size(11).foreground(QUIET).lines(2).text_align(TextAlign::Start).fill_width()
        }.gap(4).padding(8).radius(4).background(WELL).fill_width())
        .fill_width()
    }.gap(6).padding(10).fill_width()
}
