//! The same vector postcard and pencil sample stream in all five hosts.
use rust_native::prelude::*;

struct Stroke {
    id: Option<(PointerKind, u64)>,
    points: Vec<(f32, f32)>,
    width: f32,
}

impl Stroke {
    // A keyboard and switch-accessible way to draw without a pointer.
    fn star(index: usize) -> Self {
        let (x, y) = [
            (125., 62.),
            (58., 85.),
            (183., 78.),
            (86., 38.),
            (221., 83.),
        ][index % 5];
        let mut points = Vec::with_capacity(22);
        for step in 0..=10 {
            let angle = std::f32::consts::PI * (step as f32 * 0.2 - 0.5);
            let radius = if step % 2 == 0 { 14. } else { 6.5 };
            let p = (x + angle.cos() * radius, y + angle.sin() * radius);
            points.extend([p, p]);
        }
        Self {
            id: None,
            points,
            width: 3.8,
        }
    }

    fn draw(&self, d: &mut Drawing) {
        let first = self.points[0];
        let white = Color::rgb(255, 246, 214);
        if self.points.len() == 1 {
            d.fill_circle(first.0, first.1, self.width * 0.5, white);
            return;
        }
        d.stroke(white, self.width, |p| {
            p.move_to(first.0, first.1);
            for pair in self.points[1..].windows(2) {
                let [(cx, cy), (x, y)] = [pair[0], pair[1]];
                p.quad_to(cx, cy, (cx + x) * 0.5, (cy + y) * 0.5);
            }
            let &(x, y) = self.points.last().unwrap();
            p.line_to(x, y);
        });
    }
}

fn paper(d: &mut Drawing) {
    let sky = Color::rgb(26, 40, 79);
    d.fill(Color::rgb(252, 210, 135), |p| p.circle(210., 36., 15.));
    d.fill_circle(215., 31., 13., sky);
    for (x, y, r) in [
        (32., 31., 1.2),
        (63., 50., 0.8),
        (114., 23., 1.),
        (154., 61., 0.9),
        (185., 51., 1.4),
        (235., 83., 0.9),
    ] {
        d.fill_circle(x, y, r, Color::rgb(255, 232, 191));
    }
    d.fill(Color::rgb(89, 104, 173), |p| {
        p.move_to(0., 133.);
        p.cubic_to(50., 87., 82., 166., 151., 124.);
        p.quad_to(209., 91., 264., 112.);
        p.line_to(264., 174.);
        p.line_to(0., 174.);
        p.close();
    });
    d.fill(Color::rgb(34, 158, 152).with_alpha(195), |p| {
        p.move_to(0., 148.);
        p.quad_to(68., 119., 137., 143.);
        p.cubic_to(195., 161., 238., 116., 264., 118.);
        p.line_to(264., 174.);
        p.line_to(0., 174.);
        p.close();
    });
    d.line((18., 157.), (56., 157.), Color::WHITE.opacity(0.5), 1.);
    d.line((62., 157.), (68., 157.), Color::WHITE.opacity(0.5), 1.);
}

fn record(strokes: &mut Vec<Stroke>, events: &[PointerEvent]) {
    for e in events {
        let id = Some((e.kind, e.id));
        let point = (e.x, e.y);
        match e.phase {
            PointerPhase::Down => {
                strokes.push(Stroke {
                    id,
                    points: vec![point],
                    width: e.pressure.map_or(3.5, |p| 1.5 + p * 4.),
                });
            }
            PointerPhase::Move | PointerPhase::Up => {
                if let Some(stroke) = strokes.iter_mut().rev().find(|s| s.id == id) {
                    if stroke.points.last() != Some(&point) {
                        stroke.points.push(point)
                    }
                    if e.phase == PointerPhase::Up {
                        stroke.id = None
                    }
                }
            }
            PointerPhase::Cancel => strokes.retain(|s| s.id != id),
            PointerPhase::Hover => (),
        }
    }
}

#[screen]
pub fn ink() -> impl View {
    let strokes = state(Vec::<Stroke>::new);
    col! {
        row! {
            text("밤하늘에 한 줄"),
            spacer(),
            text(move||format!("{}획",strokes.with(Vec::len))),
            button("별 추가").on_press(move||strokes.update(|s|s.push(Stroke::star(s.len())))),
        }.gap(8).width(264),
        canvas().dimensions(264,174).alt("밤하늘 엽서")
            .background(Color::rgb(26,40,79)).radius(14)
            .draw(move |d|{
                paper(d);
                strokes.with(|strokes|for stroke in strokes {stroke.draw(d)});
            })
            .on_pointers(move|batch|{
                if batch.iter().any(|e|e.phase!=PointerPhase::Hover){
                    strokes.update(|lines|record(lines,batch))
                }
            }),
        row! {
            button("한 획 취소").enabled(move||strokes.with(|s|!s.is_empty()))
                .on_press(move||strokes.update(|s|{s.pop();})),
            button("모두 지우기").enabled(move||strokes.with(|s|!s.is_empty()))
                .on_press(move||strokes.update(Vec::clear)),
        }.gap(12)
    }
    .gap(14)
}
