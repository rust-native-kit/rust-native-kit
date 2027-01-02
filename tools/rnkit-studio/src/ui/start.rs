//! The first window: go on with a project, or begin a new one.
use super::*;
use rnkit_studio::start::{self, Kind, Recent, Recents};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};

/// Makes the editor for a project that was chosen here.
pub type Open = fn(&Path) -> Result<Editor>;

#[derive(Clone, Copy)]
struct Start {
    recent: State<Vec<Recent>>,
    filter: State<String>,
    kind: State<Kind>,
    name: State<String>,
    touch: State<bool>,
    busy: State<bool>,
    error: State<String>,
    /// Counts the projects that were opened. Zero is this window.
    opened: State<u32>,
}
type Ready = Rc<RefCell<Option<(Editor, Snapshot)>>>;

impl Start {
    fn open(self, ready: &Ready, load: Open, dir: &Path) {
        let result = start::existing(dir).and_then(|dir| {
            let editor = load(&dir)?;
            let initial = Snapshot::initial(&editor)?;
            Ok((editor, initial))
        });
        match result {
            Ok(made) => {
                // A list that cannot be written is no reason to stay here.
                let noted = start::home()
                    .and_then(|home| Recents::load(&home).opened(&made.0.project.root));
                if let Err(error) = noted {
                    eprintln!("Cannot remember the project ({error:#})");
                }
                platform::grow_window(EDITOR);
                ready.replace(Some(made));
                self.opened.update(|n| *n += 1);
            }
            Err(error) => self.error.set(format!("{error:#}")),
        }
    }
    fn create(self, ready: Ready, load: Open) {
        if self.busy.get() || self.name.with(|n| n.trim().is_empty()) {
            return;
        }
        self.busy.set(true);
        self.error.set(String::new());
        let (name, kind, touch) = (self.name.get(), self.kind.get(), self.touch.get());
        task(async move {
            let made = compute(
                move |()| {
                    let home = start::home()?;
                    start::create(&start::cli(&home), &start::games()?, &name, kind, touch)
                },
                (),
            )
            .await;
            self.busy.set(false);
            match made {
                Ok(Ok(dir)) => self.open(&ready, load, &dir),
                Ok(Err(error)) => self.error.set(format!("{error:#}")),
                Err(error) => self.error.set(error.to_string()),
            }
        });
    }
}

/// Studio without a project. The editor takes the place of these views in the
/// same window.
#[screen]
pub(super) fn window(load: Open) -> impl View {
    let recent = start::home().map_or_else(|_| Vec::new(), |h| Recents::load(&h).present());
    let s = Start {
        recent: state(|| recent),
        filter: state(String::new),
        kind: state(|| Kind::Character),
        name: state(|| "My Game".to_owned()),
        touch: state(|| true),
        busy: state(|| false),
        error: state(String::new),
        opened: state(|| 0),
    };
    let ready = Ready::default();
    switch_view(
        move || s.opened.get(),
        move |_| match ready.borrow_mut().take() {
            Some((editor, initial)) => workspace(editor, initial, None, None, false).into_node(),
            None => home(s, ready.clone(), load).into_node(),
        },
    )
    .fill()
}

/// The size that this page is made for. The editor asks for more.
pub(super) const SIZE: (u16, u16) = (960, 620);
const EDITOR: (u16, u16) = (1420, 864);
/// The right half has a fixed width, so names and paths get what is left.
const MAKE: u16 = 462;
const PAD: u16 = 22;

fn home(s: Start, ready: Ready, load: Open) -> impl View {
    row! {
        projects(s, ready.clone(), load).grow(1),
        create(s, ready, load),
    }
    .fill()
    .background(PANEL)
}

fn projects(s: Start, ready: Ready, load: Open) -> impl View {
    let pick = ready.clone();
    let found = move || {
        let wanted = s.filter.get().trim().to_lowercase();
        let mut all = s.recent.get();
        all.retain(|r| {
            r.name.to_lowercase().contains(&wanted)
                || r.path.to_string_lossy().to_lowercase().contains(&wanted)
        });
        all
    };
    let some = move || s.recent.with(|all| !all.is_empty());
    col! {
        row! {
            glyph(Glyph::Logo, 26, AMBER),
            text("RNKit Studio")
                .font_size(16)
                .font_weight(FontWeight::Semibold)
                .foreground(INK),
            spacer(),
        }
        .gap(10)
        .fill_width(),
        when(some, move || {
            let ready = ready.clone();
            col! {
                row! {
                    glyph(Glyph::Search, 15, QUIET),
                    field(s.filter, "Find a project").background(PANEL).grow(1),
                }
                .gap(4)
                .padding_x(9)
                .height(32)
                .radius(6)
                .background(PANEL)
                .fill_width(),
                scroll_view(
                    switch_view(found, move |all| {
                        let now = start::now();
                        let mut rows: Vec<_> = all
                            .into_iter()
                            .map(|r| project(s, r, now, ready.clone(), load).into_node())
                            .collect();
                        if rows.is_empty() {
                            rows.push(small("No project has this name").into_node());
                        }
                        col! {}.children(rows).gap(2).align(Align::Start).fill_width()
                    })
                    .fill_width(),
                )
                .min_width(0)
                .fill_width()
                .grow(1),
            }
            .gap(12)
            .min_width(0)
            .fill()
        })
        .otherwise(welcome)
        .fill()
        .grow(1),
        row! {
            platform::folder_button(caption("Open folder…").width(116).height(32), move |dir| {
                s.open(&pick, load, &dir);
            }),
            spacer(),
        }
        .fill_width(),
    }
    .gap(16)
    .padding(PAD)
    .min_width(0)
    .fill()
    .background(WELL)
}

/// The hint of the system is nearly as bright as what somebody writes.
const HINT: f32 = 0.6;

/// An entry that is as high as the buttons beside it.
fn field(value: State<String>, label: &'static str) -> TextField {
    entry(value)
        .placeholder(label)
        .accessibility_label(label)
        .padding(8)
        .font_size(13)
        .height(32)
        .radius(6)
        .opacity(move || {
            if value.with(String::is_empty) {
                HINT
            } else {
                1.
            }
        })
        .fill_width()
}

fn welcome() -> impl View {
    col! {
        spacer(),
        text("Make your first game")
            .font_size(20).font_weight(FontWeight::Semibold).foreground(INK),
        text("Choose what to start from and press Create. The character already walks and jumps.")
            .font_size(13).foreground(QUIET).text_align(TextAlign::Start).lines(3).max_width(320),
        spacer(),
    }
    .gap(10)
    .align(Align::Start)
    .fill()
}

fn project(s: Start, r: Recent, now: u64, ready: Ready, load: Open) -> impl View {
    let kind = start::kind_of(&r.path, &r.dimension);
    let line = |value: String, size, color| {
        text(value)
            .font_size(size)
            .foreground(color)
            .text_align(TextAlign::Start)
            .lines(1)
            .ellipsis()
            .min_width(0)
            .fill_width()
    };
    let title = format!("Open {}", r.name);
    let path = r.path.clone();
    button(
        row! {
                    picture(kind, 58, 38),
                    col! {
                        line(r.name, 13, INK).font_weight(FontWeight::Semibold),
                        line(tidy(&r.path), 11, QUIET),
                    }
                    .gap(2)
                    .align(Align::Start)
                    .min_width(0)
                    .fill_width()
                    .grow(1),
                    text(start::when(r.opened, now))
                        .font_size(11)
                        .foreground(MUTED)
                        .text_align(TextAlign::End)
                        .lines(1)
        .ellipsis()
                        .width(84),
                }
        .gap(12)
        .fill_width(),
    )
    .label(title)
    .padding(8)
    .height(56)
    .radius(7)
    .background(WELL)
    .hovered(|b| b.background(BAR))
    .pressed(|b| b.background(ACTIVE))
    .fill_width()
    .on_press(move || s.open(&ready, load, &path))
}

/// `~` for the folder of the person, as in a terminal.
fn tidy(path: &Path) -> String {
    let home = std::env::home_dir();
    match home
        .as_deref()
        .and_then(|home| path.strip_prefix(home).ok())
    {
        Some(rest) => Path::new("~").join(rest).display().to_string(),
        None => path.display().to_string(),
    }
}

fn create(s: Start, ready: Ready, load: Open) -> impl View {
    const GAP: u16 = 8;
    const CHOICE: u16 = (MAKE - 2 * PAD - GAP) / 2;
    let choice = move |kind: Kind| {
        let chosen = move || s.kind.get() == kind;
        platform::tip(
            button(
                row! {
                    picture(kind, 58, 40),
                    headline(kind.title()).font_size(13),
                    spacer(),
                }
                .gap(11)
                .fill_width(),
            )
            .label(kind.title()),
            kind.detail(),
        )
        .padding(7)
        .width(CHOICE)
        .height(56)
        .radius(7)
        .background(move || if chosen() { ACTIVE } else { BAR })
        .hovered(|b| b.background(TILE))
        .on_press(move || s.kind.set(kind))
    };
    let [a, b, c, d, e, f] = Kind::ALL.map(choice);
    let make = {
        let ready = ready.clone();
        move || s.create(ready.clone(), load)
    };
    let enter = make.clone();
    let place = move || {
        let games = start::games().unwrap_or_else(|_| PathBuf::from("."));
        format!("In {}", tidy(&start::folder(&games, &s.name.get())))
    };
    let ready = move || !s.busy.get() && !s.name.with(|n| n.trim().is_empty());
    col! {
            row! { headline("New project").font_size(15), spacer() }.height(26).fill_width(),
            col! {
                row! { a, b }.gap(GAP),
                row! { c, d }.gap(GAP),
                row! { e, f }.gap(GAP),
            }
            .gap(GAP),
            // What is chosen, in words.
            text(move || s.kind.get().detail())
                .font_size(12)
                .foreground(QUIET)
                .text_align(TextAlign::Start)
                .fill_width(),
            col! {
                small("Name").fill_width(),
                field(s.name, "Name").on_submit(move |_| enter()),
            }
            .gap(6)
            .fill_width(),
            row! {
                switch("")
                    .value(s.touch)
                    .accessibility_label("Stick and buttons for phones")
                    .enabled(move || s.kind.get().touch()),
                label("Stick and buttons for phones")
                    .foreground(move || if s.kind.get().touch() { TEXT } else { MUTED }),
                spacer(),
            }
            .gap(10)
            .fill_width(),
            text(move || s.error.get())
                .font_size(12)
                .foreground(DANGER)
                .text_align(TextAlign::Start)
                .lines(4)
                .min_width(0)
                .fill_width(),
            spacer(),
            row! {
                text(place)
                    .font_size(12)
                    .foreground(QUIET)
                    .text_align(TextAlign::Start)
                    .lines(1)
    .ellipsis()
                    .min_width(0)
                    .fill_width()
                    .grow(1),
                named(
                    control(button(
                        text(move || if s.busy.get() { "Creating…" } else { "Create" })
                            .font_size(13)
                            .font_weight(FontWeight::Semibold)
                            .foreground(INK),
                    )),
                    "Create",
                )
                .width(104)
                .height(32)
                .radius(6)
                .background(Color::rgb(63, 110, 166))
                .hovered(|b| b.background(Color::rgb(75, 127, 189)))
                .enabled(ready)
                .on_press(make),
            }
            .gap(14)
            .fill_width(),
        }
    .gap(14)
    .align(Align::Start)
    .padding(PAD)
    .width(MAKE)
    .fill_height()
}

/// A small drawing of what a project starts with, 120 by 80 units.
fn picture(kind: Kind, width: u16, height: u16) -> impl View {
    let drawing = canvas().dimensions(width, height).draw(move |d| {
        let u = (d.width() / 120.).max(d.height() / 80.);
        let (ox, oy) = ((d.width() - 120. * u) / 2., (d.height() - 80. * u) / 2.);
        let color = Color::rgb;
        let area = |d: &mut Drawing, c: Color, points: &[(f32, f32)]| {
            d.fill(c, |p| {
                for (i, &(x, y)) in points.iter().enumerate() {
                    let (x, y) = (x * u + ox, y * u + oy);
                    if i == 0 {
                        p.move_to(x, y)
                    } else {
                        p.line_to(x, y)
                    }
                }
                p.close();
            });
        };
        let round = |d: &mut Drawing, c: Color, x: f32, y: f32, w: f32, h: f32, r: f32| {
            d.fill(c, |p| {
                p.rounded_rect(x * u + ox, y * u + oy, w * u, h * u, r * u)
            });
        };
        let line = |d: &mut Drawing, c: Color, a: (f32, f32), b: (f32, f32)| {
            d.line(
                (a.0 * u + ox, a.1 * u + oy),
                (b.0 * u + ox, b.1 * u + oy),
                c,
                u.max(0.6),
            );
        };
        let floor = |d: &mut Drawing, fill: Color, ink: Color| {
            area(d, fill, &[(0., 80.), (32., 44.), (88., 44.), (120., 80.)]);
            for (a, b) in [
                ((16., 80.), (46., 44.)),
                ((60., 80.), (60., 44.)),
                ((104., 80.), (74., 44.)),
                ((12., 66.), (108., 66.)),
                ((22., 55.), (98., 55.)),
            ] {
                line(d, ink, a, b);
            }
        };
        let back = |d: &mut Drawing, c| area(d, c, &[(0., 0.), (120., 0.), (120., 80.), (0., 80.)]);
        match kind {
            Kind::Character => {
                back(d, color(38, 48, 63));
                floor(d, color(60, 74, 94), color(85, 103, 127));
                round(d, MINT, 52., 27., 16., 35., 8.);
            }
            Kind::Landscape => {
                back(d, color(143, 185, 221));
                round(d, color(255, 240, 201), 85., 10., 14., 14., 7.);
                area(
                    d,
                    color(95, 143, 106),
                    &[
                        (0., 48.),
                        (16., 36.),
                        (34., 35.),
                        (52., 44.),
                        (72., 46.),
                        (96., 39.),
                        (120., 42.),
                        (120., 80.),
                        (0., 80.),
                    ],
                );
                area(
                    d,
                    color(68, 112, 79),
                    &[
                        (0., 62.),
                        (22., 55.),
                        (46., 56.),
                        (66., 62.),
                        (94., 67.),
                        (120., 62.),
                        (120., 80.),
                        (0., 80.),
                    ],
                );
                round(d, color(79, 143, 184), 62., 57., 48., 11., 5.5);
                round(d, AMBER, 36., 42., 8., 18., 4.);
            }
            Kind::Platformer => {
                back(d, color(43, 41, 71));
                round(d, color(245, 227, 179), 81., 11., 18., 18., 9.);
                let stone = color(122, 107, 181);
                round(d, stone, 0., 64., 48., 16., 0.);
                round(d, stone, 62., 50., 34., 7., 0.);
                round(d, stone, 104., 36., 16., 6., 0.);
                round(d, color(255, 139, 122), 24., 48., 10., 16., 4.);
            }
            Kind::Tiles => {
                back(d, color(36, 50, 68));
                for (x, y, n) in [(0., 60., 4), (48., 48., 2), (84., 36., 3)] {
                    round(
                        d,
                        color(138, 106, 76),
                        x,
                        y + 12.,
                        n as f32 * 12.,
                        68. - y,
                        0.,
                    );
                    for i in 0..n {
                        round(
                            d,
                            color(109, 143, 90),
                            x + i as f32 * 12. + 0.5,
                            y,
                            11.,
                            12.,
                            0.,
                        );
                    }
                }
                round(d, AMBER, 16., 46., 9., 14., 3.);
            }
            Kind::Empty => {
                let (base, grid) = (color(35, 38, 46), color(60, 67, 80));
                back(d, base);
                floor(d, base, grid);
                area(
                    d,
                    color(120, 130, 148),
                    &[(60., 24.), (74., 31.), (60., 38.), (46., 31.)],
                );
                area(
                    d,
                    color(92, 101, 118),
                    &[(46., 31.), (60., 38.), (60., 55.), (46., 48.)],
                );
                area(
                    d,
                    color(74, 82, 98),
                    &[(74., 31.), (60., 38.), (60., 55.), (74., 48.)],
                );
            }
            Kind::Empty2d => {
                let grid = color(50, 56, 67);
                back(d, color(35, 38, 46));
                for i in 1..6 {
                    line(d, grid, (i as f32 * 20., 0.), (i as f32 * 20., 80.));
                }
                for i in 1..4 {
                    line(d, grid, (0., i as f32 * 20.), (120., i as f32 * 20.));
                }
                round(d, color(104, 114, 132), 49., 29., 22., 22., 2.);
            }
        }
    });
    // A canvas has no corners of its own.
    col! { drawing }.dimensions(width, height).radius(4).clip()
}
