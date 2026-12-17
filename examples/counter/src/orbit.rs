//! Move a star with one finger, add another to rotate and resize it.
use rust_native::prelude::*;
use std::cell::Cell;
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy, PartialEq)]
struct Star {
    x: f32,
    y: f32,
    scale: f32,
    angle: f32,
    blue: bool,
    glow: bool,
}
impl Star {
    const START: Self = Self {
        x: 132.,
        y: 85.,
        scale: 1.,
        angle: 0.,
        blue: false,
        glow: false,
    };
    fn paint(self, ctx: &mut Drawing) {
        let star = if self.blue {
            Color::rgb(94, 213, 214)
        } else {
            Color::rgb(255, 201, 101)
        };
        let paper = Color::rgb(255, 251, 232);
        for (x, y, r) in [
            (21., 51., 1.4),
            (46., 101., 1.),
            (89., 29., 1.),
            (192., 126., 1.2),
            (219., 35., 2.),
            (242., 111., 1.),
            (101., 151., 1.6),
        ] {
            ctx.fill_circle(x, y, r, paper.opacity(0.75));
        }
        for r in [30., 59., 89.] {
            ctx.stroke(paper.opacity(0.16), 1., |p| p.circle(132., 85., r));
        }
        let radius = 31. * self.scale;
        if self.glow {
            for (size, a) in [(1.8, 0.06), (1.45, 0.12), (1.15, 0.18)] {
                ctx.fill_circle(self.x, self.y, radius * size, star.opacity(a));
            }
        }
        let path = |p: &mut rust_native::Path<'_>| {
            for i in 0..10 {
                let angle = self.angle - FRAC_PI_2 + PI * 0.2 * i as f32;
                let r = if i % 2 == 0 { radius } else { radius * 0.54 };
                let (s, c) = angle.sin_cos();
                let (x, y) = (self.x + r * c, self.y + r * s);
                if i == 0 {
                    p.move_to(x, y)
                } else {
                    p.line_to(x, y)
                }
            }
            p.close();
        };
        ctx.fill(star, path);
        ctx.stroke(paper, 3., path);
        ctx.fill_circle(
            self.x - radius * 0.18,
            self.y - 2.,
            2.,
            Color::rgb(29, 41, 75),
        );
        ctx.fill_circle(
            self.x + radius * 0.18,
            self.y - 2.,
            2.,
            Color::rgb(29, 41, 75),
        );
    }
}

#[screen]
pub fn orbit() -> impl View {
    let star = state(|| Star::START);
    let message = state(|| "별을 움직여 보세요");
    let anchor = Cell::new((0., 0.));
    let scale = Cell::new(1.);
    let angle = Cell::new(0.);
    let moving = drag().on_event(move |e| {
        if e.phase == GesturePhase::Start {
            anchor.set(star.with(|s| (s.x, s.y)))
        }
        let (x, y) = anchor.get();
        let (tx, ty) = if e.phase == GesturePhase::Cancel {
            (0., 0.)
        } else {
            e.translation
        };
        star.update(|s| {
            s.x = (x + tx).clamp(18., 246.);
            s.y = (y + ty).clamp(18., 152.);
        });
        if e.fingers == 1 && e.phase != GesturePhase::End {
            message.set(if e.phase == GesturePhase::Cancel {
                "이동 취소"
            } else {
                "별 이동"
            })
        }
    });
    let sizing = pinch().on_event(move |e| {
        if e.phase == GesturePhase::Start {
            scale.set(star.with(|s| s.scale))
        }
        let ratio = if e.phase == GesturePhase::Cancel {
            1.
        } else {
            e.scale
        };
        star.update(|s| s.scale = (scale.get() * ratio).clamp(0.55, 2.));
        message.set("두 손가락");
    });
    let turning = rotation().on_event(move |e| {
        if e.phase == GesturePhase::Start {
            angle.set(star.with(|s| s.angle))
        }
        let value = if e.phase == GesturePhase::Cancel {
            0.
        } else {
            e.rotation
        };
        star.update(|s| s.angle = angle.get() + value);
        message.set("두 손가락");
    });
    let reset = move || star.set(Star::START);
    let paint = move || {
        star.update(|s| s.blue = !s.blue);
        message.set("색 변경")
    };
    let light = move || {
        star.update(|s| s.glow = !s.glow);
        message.set("빛 전환")
    };
    col!{
        text(move||message.get()),
        view().child(canvas().dimensions(264,170).alt("별자리").background(Color::rgb(29,41,75)).radius(16)
            .draw(move|ctx|star.get().paint(ctx)))
            .gesture(race!{
                together!{moving,sizing,turning},
                long_press().on_start(move|_|light()),
                prefer!{double_tap().on_end(move|_|{reset();message.set("위치 복원")}),tap().on_end(move|_|paint())}
            }),
        text(move||star.with(|s|format!("{:.0}%  ·  {:.0}°",s.scale*100.,s.angle.to_degrees()))),
        row!{
            button("색상").on_press(paint),
            button("빛").on_press(light),
            button("처음으로").on_press(move||{reset();message.set("별을 움직여 보세요")}),
        }.gap(8),
    }.gap(12)
}
