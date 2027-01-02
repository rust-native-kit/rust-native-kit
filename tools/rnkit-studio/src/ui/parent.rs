//! Choose from the full hierarchy without mounting a second tree. Keep
//! row indices only while a picker owns the current document revision.
use super::actions::{PAGE_SIZE, Popup};
use super::*;

fn owner(ui: Ui) -> Option<(NodeId, u64)> {
    ui.snapshot.with(|s| {
        let p = s.form.as_ref()?;
        (s.state == Playback::Editing).then_some((p.id, p.revision))
    })
}

fn filtered(tree: &[TreeRow], child: NodeId, query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    let id = q.strip_prefix('#').and_then(|n| n.parse::<u64>().ok());
    let mut skip = None;
    let mut rows = Vec::new();
    for (i, n) in tree.iter().enumerate() {
        if n.id == child {
            skip = Some(n.depth);
            continue;
        }
        if skip.is_some_and(|d| n.depth > d) {
            continue;
        }
        skip = None;
        if id.map_or_else(
            || q.is_empty() || n.name.to_lowercase().contains(&q),
            |id| n.id.0 == id,
        ) {
            rows.push(i);
        }
    }
    rows
}

fn search(ui: Ui, query: String) {
    let k = ui.keys;
    let Some(Popup::Parent(id, rev)) = k.popup.get() else {
        return;
    };
    if owner(ui) != Some((id, rev)) {
        return;
    }
    let rows = ui.snapshot.with(|s| filtered(&s.tree, id, &query));
    k.parents.set(rows);
    k.index.set(0);
    k.query.set(query);
}

fn show(ui: Ui) {
    let Some((id, rev)) = owner(ui) else { return };
    ui.keys.open(Popup::Parent(id, rev));
    search(ui, String::new());
}

pub(super) fn detach(ui: Ui) {
    if let Some((child, _)) = owner(ui) {
        ui.send(Command::Reparent(child, None));
    }
}

pub(super) fn button_for(ui: Ui) -> Button {
    let parent = ui.form.parent;
    let title = move || {
        let raw = parent.get();
        let raw = raw.trim().trim_start_matches('#');
        if raw.is_empty() {
            return "Choose…".to_owned();
        }
        let id = raw.parse().ok().map(NodeId);
        ui.snapshot.with(|s| {
            s.tree
                .iter()
                .find(|r| Some(r.id) == id)
                .map(|r| r.name.clone())
                .unwrap_or_else(|| "Missing".into())
        })
    };
    platform::tip(control(button(row!{
        text(title).font_size(12).foreground(TEXT).text_align(TextAlign::Start).lines(1).ellipsis().grow(1),
        glyph(Glyph::Down,14,QUIET)
    }.gap(5).padding_x(7).fill_width())).label("Choose parent").background(TILE)
        .on_press(move||show(ui)), "Choose parent   Keep world position, rotation and scale")
}

fn pick(ui: Ui, popup: Option<Popup>, id: NodeId) {
    let Some(Popup::Parent(child, rev)) = popup else {
        return;
    };
    if ui.keys.popup.get() != popup || owner(ui) != Some((child, rev)) {
        return;
    }
    ui.keys.popup.set(None);
    ui.send(Command::Reparent(child, Some(id)));
}

pub(super) fn accept(ui: Ui) {
    let k = ui.keys;
    let index = k.index.get();
    let Some(row) = k.parents.with(|rows| rows.get(index).copied()) else {
        return;
    };
    let id = ui.snapshot.with(|s| s.tree.get(row).map(|n| n.id));
    if let Some(id) = id {
        pick(ui, k.popup.get(), id);
    }
}

pub(super) fn dialog(ui: Ui) -> impl View {
    let k = ui.keys;
    let popup = k.popup.get();
    let input = entry(k.query)
        .placeholder("Find object or #ID")
        .on_change(move |value| {
            if k.popup.get() == popup {
                search(ui, value)
            }
        })
        .on_submit(move |_| {
            if k.popup.get() == popup {
                accept(ui)
            }
        });
    let handle = input.handle();
    on_appear(move || handle.focus());
    let results = switch_view(
        move || (k.query.get(), k.index.get() / PAGE_SIZE),
        move |(_, page)| {
            let start = page * PAGE_SIZE;
            let tree = ui.snapshot.with(|s| s.tree.clone());
            let rows = k.parents.with(|indices| {
                indices
                    .iter()
                    .skip(start)
                    .take(PAGE_SIZE)
                    .filter_map(|&i| tree.get(i).cloned())
                    .collect::<Vec<_>>()
            });
            let empty = rows.is_empty();
            col!{}.children(rows.into_iter().enumerate().map(move|(i,n)|{
            let id=n.id;
            let title=format!("Move under {} #{}",n.name,id.0);
            let glyph_id=if n.linked{Glyph::Link}else if n.waypoint{Glyph::Waypoint}else if n.route{Glyph::Route}else if n.sprite{Glyph::Image}else{shape_icon(n.shape)};
            let active=move||k.index.get()==start+i;
            platform::tip(control(button(row!{
                glyph(glyph_id,16,BLUE),
                text(n.name).font_size(13).foreground(INK).text_align(TextAlign::Start).lines(1).ellipsis().grow(1),
                text(format!("#{}",id.0)).font_size(11).foreground(QUIET)
            }.gap(9).padding_x(10).fill_width())).label(title.clone()).height(32).fill_width()
                 .background(move||if active(){ACTIVE}else{TILE})
                 .on_press(move||pick(ui,popup,id)),title)
        })).children(empty.then(||small("No matching parents outside this subtree.").height(36)))
            .gap(3).fill_width()
        },
    );
    let count = move || k.parents.with(Vec::len);
    col!{
        row!{glyph(Glyph::Tree,17,BLUE),headline("Choose parent").grow(1),
            icon("Close parent picker",Glyph::Close).on_press(move||k.popup.set(None))
        }.gap(7).fill_width(),
        text(move||ui.snapshot.with(|s|s.form.as_ref()
            .map(|p|format!("Keep the world transform of {}",p.name)).unwrap_or_default()))
            .font_size(12).foreground(TEXT).text_align(TextAlign::Start).lines(1).ellipsis().fill_width(),
        input.height(32).fill_width(),
        results.fill_width(),
        row!{
            small("↑ ↓   Navigate     ↩   Choose     Esc   Close").grow(1),
            icon("Previous parents",Glyph::Previous).width(28).height(24)
                .enabled(move||k.index.get()>=PAGE_SIZE).on_press(move||k.page(false)),
            text(move||if count()==0{"0".into()}else{format!("{} / {}",k.index.get()/PAGE_SIZE+1,count().div_ceil(PAGE_SIZE))})
                 .font_size(11).foreground(QUIET),
            icon("Next parents",Glyph::Next).width(28).height(24)
                .enabled(move||(k.index.get()/PAGE_SIZE+1)*PAGE_SIZE<count()).on_press(move||k.page(true))
        }.gap(5).fill_width()
    }.gap(9).padding(15).width(440).radius(11).background(PANEL)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_excludes_the_entire_selected_branch_and_distinguishes_duplicate_names() {
        let rows = [
            (1, 0, "Root"),
            (2, 1, "Rig"),
            (3, 2, "Arm"),
            (4, 3, "Hand"),
            (5, 1, "Rig"),
            (6, 0, "팀 / Blue"),
            (60, 1, "Team"),
        ]
        .map(|(id, depth, name)| TreeRow {
            id: NodeId(id),
            name: name.to_owned(),
            depth,
            parent: None,
            branch: false,
            shape: None,
            visible: false,
            local_visible: false,
            route: false,
            waypoint: false,
            sprite: false,
            tilemap: false,
            terrain: false,
            scenery: false,
            floor: false,
            model: false,
            light: false,
            body: false,
            linked: false,
        });
        assert_eq!(filtered(&rows, NodeId(2), ""), [0, 4, 5, 6]);
        assert_eq!(filtered(&rows, NodeId(2), " rig "), [4]);
        assert_eq!(filtered(&rows, NodeId(1), "팀 / BLUE"), [5]);
        assert_eq!(filtered(&rows, NodeId(1), "#6"), [5]);
        assert!(filtered(&rows, NodeId(2), "#3").is_empty());
        assert!(filtered(&rows, NodeId(6), "#60").is_empty());
    }
}
