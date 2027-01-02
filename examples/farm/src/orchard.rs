use rnkit_game::prelude::*;

const COUNT: usize = 12;
const RIPE: u16 = 360;

pub struct Farm {
    age: [u16; COUNT],
    time: f32,
}
impl Default for Farm {
    fn default() -> Self {
        Self::new()
    }
}
impl Farm {
    pub fn new() -> Self {
        Self {
            age: std::array::from_fn(|i| if i % 3 == 1 { i as u16 * 20 + 20 } else { RIPE }),
            time: 0.,
        }
    }
}

fn crop(size: Vec2, i: usize) -> (Vec2, f32) {
    let cols = if size.x >= 490. { 6 } else { 4 };
    let rows = COUNT / cols;
    let step = vec2(size.x * 0.84 / cols as f32, size.y * 0.49 / rows as f32);
    let cell = vec2((i % cols) as f32 + 0.5, (i / cols) as f32 + 0.5);
    (
        size * vec2(0.08, 0.4) + step * cell,
        step.min_element() * 0.4,
    )
}
impl GameScene for Farm {
    type Event = u32;
    type Command = ();
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        self.time += ctx.delta();
        let all = ctx.commands.next().is_some() || (ctx.taps.is_empty() && ctx.input.action);
        let mut value = 0;
        for (i, age) in self.age.iter_mut().enumerate() {
            let (center, r) = crop(ctx.size, i);
            if *age == RIPE
                && (all
                    || ctx
                        .taps
                        .iter()
                        .any(|p| p.distance(center - Vec2::Y * r * 0.2) < r * 1.13))
            {
                *age = 0;
                value += if i % 3 == 0 { 5 } else { 3 };
            } else {
                *age = age.saturating_add(1).min(RIPE);
            }
        }
        if value != 0 {
            ctx.emit(value);
        }
    }
    fn draw(&self, d: &mut Draw2D) {
        if d.size().min_element() < 2. {
            return;
        }
        landscape(d, self.time);
        for (i, age) in self.age.iter().enumerate() {
            let (p, r) = crop(d.size(), i);
            plant(d, p, r, *age, i, self.time);
        }
    }
}

fn ink(c: u32) -> Ink {
    Ink::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
fn landscape(d: &mut Draw2D, t: f32) {
    let s = d.size();
    let (w, h) = (s.x, s.y);
    let y = |v: f32| h * v;
    d.gradient(
        Rect::from_corners(Vec2::ZERO, s),
        ink(0x68bcc8),
        ink(0xffecb9),
    );
    let sun = s * vec2(0.73, 0.18);
    d.circle(sun, y(0.155), Ink::srgba(1., 0.99, 0.79, 0.16));
    d.circle(sun, y(0.105), ink(0xffedb3));
    d.circle(sun, y(0.094), ink(0xfff6d4));
    for i in 0..6 {
        let center = vec2(
            ((i as f32 * 0.275 + 0.13 + t * 0.006) % 1.5 - 0.2) * w,
            y(0.065 + (i % 3) as f32 * 0.065),
        );
        let scale = y(0.019 + 0.009 * (i % 2) as f32);
        for (x, v, r) in [
            (-3., 0., 1.4),
            (-1., -0.55, 1.55),
            (1., -0.35, 1.35),
            (2.9, 0., 0.85),
        ] {
            d.ellipse(
                center + vec2(x, v) * scale,
                vec2(1.7, 0.66) * r * scale,
                ink(0xfff7de),
            );
        }
    }
    for (layer, c) in [0x86bd9c, 0x579a86, 0x327a65].into_iter().enumerate() {
        for i in 0..10 {
            let x = i as f32 * 0.15 - layer as f32 * 0.075;
            let height = (i as f32 * 1.8 + layer as f32 * 1.6).cos() * 0.036;
            d.ellipse(
                s * vec2(x, 0.55 + layer as f32 * 0.04),
                s * vec2(0.2, 0.31 + height),
                ink(c),
            );
        }
    }
    let mill = s * vec2(0.24, 0.21);
    let scale = y(0.11);
    d.polygon(
        &[
            mill + vec2(-0.36, 0.05) * scale,
            mill + vec2(-0.6, 1.44) * scale,
            mill + vec2(0.6, 1.44) * scale,
            mill + vec2(0.36, 0.05) * scale,
        ],
        ink(0xffedc4),
    );
    d.polygon(
        &[
            mill + vec2(-0.6, 0.17) * scale,
            mill - Vec2::Y * scale * 0.53,
            mill + vec2(0.6, 0.17) * scale,
        ],
        ink(0xb95443),
    );
    d.rect(
        Rect::from_center_size(mill + Vec2::Y * scale, vec2(0.25, 0.5) * scale),
        ink(0x965646),
    );
    for i in 0..4 {
        let v = Vec2::from_angle(t * 0.38 + i as f32 * std::f32::consts::FRAC_PI_2);
        let tip = mill + v * scale * 1.4;
        d.line(mill, tip, scale * 0.069, ink(0x925947));
        d.polygon(
            &[
                mill + v * scale * 0.36,
                tip,
                tip + v.perp() * scale * 0.27,
                mill + (v * 0.4 + v.perp() * 0.14) * scale,
            ],
            ink(0xfff5d5),
        );
    }
    d.circle(mill, scale * 0.14, ink(0x82443a));
    d.gradient(
        Rect::from_corners(vec2(0., y(0.36)), s),
        ink(0xa6d365),
        ink(0x3c9653),
    );
    for i in 0..38 {
        let f = i as f32;
        let x = (f * 126.35) % w;
        let p = vec2(x, y(0.358));
        let r = y(0.022 + (f * 9.34).sin().abs() * 0.027);
        d.ellipse(
            p,
            vec2(1.6, 1.) * r,
            ink(if i % 2 == 0 { 0x2b7859 } else { 0x45945a }),
        );
        d.circle(p - Vec2::Y * r * 0.47, r * 0.72, ink(0x6aad58));
    }
    for i in 0..85 {
        let f = i as f32;
        let p = vec2((f * 203.63) % w, y(0.395 + 0.596 * ((f * 0.791).fract())));
        d.line(p, p + vec2(3., -4.), 1.8, ink(0xa9cf5d));
        if i % 4 == 1 {
            d.circle(p - Vec2::Y * 3., 2.7, ink(0xffedbe));
        }
    }
    for i in 0..3 {
        let shift = (i as f32 + 0.3) * 0.015;
        let a = s * vec2(0.05, 0.40 + shift);
        let b = s * vec2(0.95, 0.91 + shift);
        let c = ink([0x6d483a, 0x935034, 0xab6944][2 - i]);
        d.rect(Rect::from_corners(a, b), c);
    }
    for i in 0..16 {
        let x = (i as f32 + 0.3) * w / 16.;
        let a = vec2(x, y(0.938));
        d.line(a, a + vec2(0., y(0.029)), 3., ink(0x45763f));
        d.circle(a, 3.6, ink(if i % 3 == 0 { 0xffcd59 } else { 0xfff0d0 }));
    }
}
fn plant(d: &mut Draw2D, p: Vec2, r: f32, age: u16, i: usize, t: f32) {
    let spot = |x, y| p + vec2(x, y) * r;
    d.ellipse(spot(0., 0.26), vec2(1.12, 0.61) * r, ink(0x804332));
    d.ellipse(spot(0., 0.17), vec2(1.09, 0.52) * r, ink(0x603c34));
    let (shade, body, light) = match i % 3 {
        0 => (0xdd5e23, 0xff9136, 0xffc34f),
        1 => (0x6f4884, 0x9866ad, 0xe3a8ea),
        _ => (0xc5373c, 0xef5b49, 0xff9171),
    };
    let ripe = age == RIPE;
    let scale = r * (0.18 + age as f32 / RIPE as f32 * 0.82);
    let phase = t * 2.45 + i as f32 * 7.;
    let root = spot(0., 0.22);
    for (k, c) in [
        (-1., 0x337342),
        (0.95, 0x4c9b4b),
        (-0.55, 0x91b84d),
        (0.48, 0xc9d754),
    ] {
        let leaf = root + vec2(k, -0.6) * scale * 0.69;
        d.line(root, leaf, scale * 0.1, ink(c));
        d.ellipse(leaf, vec2(0.31, 0.19) * scale, ink(c));
    }
    let center = root - Vec2::Y * scale * (0.51 + if ripe { phase.sin() * 0.042 } else { 0. });
    for k in [-1., 1., 0.] {
        let body_center = center + Vec2::X * scale * 0.29 * k;
        d.ellipse(body_center, vec2(0.37, 0.5) * scale, ink(shade));
        d.ellipse(
            body_center - Vec2::Y * scale * 0.07,
            vec2(0.31, 0.41) * scale,
            ink(body),
        );
    }
    d.ellipse(
        center + vec2(-0.37, -0.25) * scale,
        vec2(0.118, 0.081) * scale,
        ink(light),
    );
    d.line(
        center - Vec2::Y * scale * 0.39,
        center + vec2(-0.12, -0.72) * scale,
        scale * 0.12,
        ink(0x386336),
    );
    d.ellipse(
        center + vec2(0.12, -0.58) * scale,
        vec2(0.26, 0.13) * scale,
        ink(0x8cc952),
    );
    if ripe {
        let spark = spot(0.71, -0.69);
        let b = r * (0.11 + 0.065 * phase.cos());
        for v in [Vec2::X, Vec2::Y * 1.36] {
            d.line(spark + v * b, spark - v * b, r * 0.052, ink(0xffebb1));
        }
    } else if age < 35 {
        let progress = age as f32 / 35.;
        for j in 0..7 {
            let v = Vec2::from_angle(j as f32 * 0.48 - std::f32::consts::PI);
            d.circle(
                p + (v * 1.05 - Vec2::Y * 0.55) * progress * r,
                0.09 * (1. - progress) * r,
                ink(0xffda67),
            );
        }
    }
}
