use super::*;
use crate::hero::Move;
use std::f32::consts::{FRAC_PI_2, TAU};
#[cfg(feature = "packaged")]
macro_rules! art {
    ($name:literal) => {
        Texture::packed_png($name, include_bytes!(concat!("../assets/", $name, ".png")))
    };
}
#[cfg(not(feature = "packaged"))]
macro_rules! art {
    ($name:literal) => {
        Texture::png($name, include_bytes!(concat!("../assets/", $name, ".png")))
    };
}
const SKY: Texture = art!("valley");
const TREE: Texture = art!("blossom");
const STONE: Texture = art!("terrace");
const HERO: Texture = art!("guardian");
const FOE: Texture = art!("enemy");
const ITEMS: Texture = art!("relics");
const HERO_FRAMES: [Region; 8] = [
    Region::new(1, 1, 430, 430).pivot(0.55, 0.93),
    Region::new(443, 1, 427, 430).pivot(0.55, 0.945),
    Region::new(885, 1, 454, 430).pivot(0.54, 0.93),
    Region::new(1342, 1, 432, 430).pivot(0.55, 0.945),
    Region::new(0, 444, 421, 443).pivot(0.58, 0.943),
    Region::new(440, 440, 377, 397).pivot(0.58, 0.92),
    Region::new(820, 460, 512, 416).pivot(0.435, 0.95),
    Region::new(1341, 450, 433, 437).pivot(0.53, 0.945),
];
const WINGS: [Region; 2] = [
    Region::new(0, 0, 605, 617).pivot(0.43, 0.47),
    Region::new(634, 0, 620, 617).pivot(0.44, 0.53),
];
const WARDEN: [Region; 2] = [
    Region::new(0, 633, 601, 621).pivot(0.49, 0.94),
    Region::new(602, 633, 652, 621).pivot(0.62, 0.94),
];
const BLOOM: Region = Region::new(28, 48, 559, 492);
const MASK: Region = Region::new(640, 10, 610, 560);
const LAMP: Region = Region::new(65, 574, 500, 680);
const BLADE: Region = Region::new(624, 565, 630, 640);
fn rgba(c: u32, a: f32) -> Ink {
    Ink::srgba_u8(
        (c >> 16) as u8,
        (c >> 8) as u8,
        c as u8,
        (a.clamp(0., 1.) * 255.).round() as u8,
    )
}
fn rgb(c: u32) -> Ink {
    rgba(c, 1.)
}
fn glow(d: &mut Draw2D, p: Vec2, r: f32, c: u32, a: f32) {
    d.radial(p, Vec2::splat(r), rgba(c, a), rgba(c, 0.));
}
fn label(d: &mut Draw2D, text: &'static str, p: Vec2, size: f32, color: Ink) {
    d.text(text, p + vec2(0., size * 0.075), size, rgba(0x060f1e, 0.78));
    d.text(text, p, size, color).z = 101.;
}
fn shape(d: &mut Draw2D, p: Vec2, r: Vec2, angle: f32, color: Ink) {
    let u = Vec2::from_angle(angle);
    let (x, y) = (r.x * u, r.y * u.perp());
    d.polygon(&[p + x, p + y, p - x, p - y], color);
}
impl Bloomfall {
    pub(super) fn paint(&self, d: &mut Draw2D, frame: FrameTime) {
        let size = d.size();
        let Some(hud) = Self::hud(size, frame.insets) else {
            return;
        };
        let portrait = size.y > size.x;
        let scale = if portrait {
            (size.x / 570.).max(size.y / 1450.)
        } else {
            size.y / 720.
        };
        let Some(mut l) = self.camera.lens(size, scale) else {
            return;
        };
        l.center += frame.between(self.last_camera, self.camera.center) - self.camera.center;
        let p = frame.between(self.player.previous, self.player.body.feet);
        if size.x / scale < 910. {
            l.center.x = l.center.x.min(p.x + size.x / scale * 0.135);
        }
        let t = self.age as f32 * DT;
        d.clear(rgb(0x0f3c55));
        self.valley(d, l, t);
        self.islands(d, l, t);
        self.figures(d, l, frame, p);
        self.effects(d, l, frame, t);
        self.overlay(d, hud);
    }

    fn valley(&self, d: &mut Draw2D, l: Lens2d, t: f32) {
        let size = d.size();
        let height = size.y.max(size.x * 0.5) * 1.075;
        let offset = ((l.center.x - 570.) / 4200. - 0.5).clamp(-0.5, 0.5);
        let drift = (height * 2. - size.x)
            * if size.x >= size.y {
                offset * 0.70
            } else {
                0.21 + offset * 0.2
            };
        d.image(
            SKY,
            size * 0.5 - vec2(drift, (l.center.y - 360.) * l.scale * 0.065),
            vec2(height * 2., height),
        );
        let distant = l.parallax(vec2(570., 360.), vec2(0.52, 0.6));
        for (i, x) in [1510., 2550., 3660., 4610.].into_iter().enumerate() {
            let pos = distant.screen(vec2(x, 520.));
            let wh = vec2(620., 413.) * l.scale;
            if pos.x > -wh.x && pos.x < size.x + wh.x {
                d.image(TREE, pos, wh)
                    .region(Region::new(0, 0, 1536, 1024).pivot(0.25, 0.98))
                    .tint(rgba(0xb9edff, 0.48))
                    .mirrored(i % 2 == 0);
            }
        }
        for x in [0., 2012., 3520., 4800.] {
            let right = x > 4700.;
            let s = if x == 0. { 1. } else { 0.86 };
            let point = l.screen(vec2(x, 530.));
            let wh = vec2(850., 567.) * (s * l.scale);
            if point.x > -wh.x && point.x < size.x + wh.x {
                d.image(TREE, point, wh)
                    .region(Region::new(0, 0, 1536, 1024).pivot(0.205, 0.973))
                    .mirrored(right);
            }
        }
        for i in 0..13 {
            let k = i as f32;
            let drift = l.parallax(vec2(570., 360.), Vec2::splat(0.23));
            let pos = drift.screen(vec2(
                220. + k * 167. + 15. * (t * 0.35 + k).sin(),
                245. + (k * 59. + t * 8.).rem_euclid(216.),
            ));
            let w = (16. + k % 4. * 4.) * l.scale;
            if pos.x > 0. && pos.x < size.x {
                d.image(ITEMS, pos, vec2(w, w * 1.46))
                    .region(LAMP)
                    .rotate(0.09 * (t + k).sin())
                    .tint(rgba(0xfff2d8, 0.79));
                glow(d, pos, w * 0.65, 0xffc968, 0.32);
            }
        }
    }

    fn islands(&self, d: &mut Draw2D, l: Lens2d, t: f32) {
        let s = l.scale;
        for (i, island) in self.level.islands.iter().enumerate() {
            let r = island.bounds(t);
            let p = l.screen(vec2(r.center().x, r.min.y));
            let w = (r.width() + 14.) * s;
            if p.x + w * 0.5 < 0. || p.x - w * 0.5 > l.size.x {
                continue;
            }
            let h = (w / 3.).clamp(160. * s, 345. * s);
            d.image(STONE, p, vec2(w, h))
                .region(Region::new(0, 0, 2172, 724).pivot(0.5, 0.26))
                .mirrored(i % 2 != 0);
        }
        for (i, &q) in self.level.shrines.iter().enumerate() {
            self.lantern(d, l, q, i < self.checkpoint, t, 1.);
        }
        self.lantern(
            d,
            l,
            self.level.end,
            self.level.foes.last().is_some_and(|f| !f.hp.alive()),
            t,
            1.5,
        );
        for (i, &(q, taken)) in self.level.pickups.iter().enumerate() {
            let p = l.screen(q + Vec2::Y * 6. * (t * 2.8 + i as f32).sin());
            if !taken && p.x > -35. * s && p.x < l.size.x + 35. * s {
                let phase = t * 3. + i as f32;
                let w = (41. + phase.sin() * 2.) * s;
                d.image(ITEMS, p, vec2(w, w * 0.94))
                    .region(BLOOM)
                    .rotate(0.17 * phase.sin());
                glow(d, p, w * 0.83, 0xffdd69, 0.36);
                let point = p + Vec2::from_angle(phase) * w * 0.38;
                shape(d, point, vec2(2.2, 6.) * s, 0., rgb(0xfffadc));
                shape(d, point, vec2(5., 1.6) * s, 0., rgb(0xffffff));
            }
        }
    }
    fn lantern(&self, d: &mut Draw2D, l: Lens2d, feet: Vec2, lit: bool, t: f32, k: f32) {
        let s = l.scale * k;
        let p = l.screen(feet);
        if p.x < -180. * s || p.x > l.size.x + 180. * s {
            return;
        }
        let center = p - vec2(0., 115. + (t * 1.7).sin() * 6.) * s;
        d.image(ITEMS, center, vec2(128., 171.) * s)
            .region(LAMP)
            .rotate(0.045 * (t * 1.9).sin())
            .tint(if lit { Ink::WHITE } else { rgb(0x99acc0) });
        glow(
            d,
            center,
            s * 90.,
            if lit { 0xffbd46 } else { 0x50ffff },
            0.5,
        );
        d.radial(
            p,
            vec2(101., 12.) * s,
            rgba(0xffdf94, 0.65),
            rgba(0xffd761, 0.),
        );
    }
    fn figures(&self, d: &mut Draw2D, l: Lens2d, frame: FrameTime, p: Vec2) {
        let s = l.scale;
        for f in &self.level.foes {
            let q = l.screen(frame.between(f.previous, f.at));
            if !f.hp.alive() || q.x < -280. * s || q.x > l.size.x + 280. * s {
                continue;
            }
            let striking = f.ai.state() == Behavior::Strike;
            let (area, w) = if f.boss {
                (
                    WARDEN[usize::from(striking)],
                    if striking { 314. } else { 285. },
                )
            } else {
                (WINGS[(self.age as usize / 9) % 2], 149.)
            };
            let tint = if f.flash > 0 {
                Ink::linear_rgb(2.7, 2., 2.)
            } else if f.charge > 0. {
                Ink::linear_rgb(1. + f.charge * 1.4, 0.88, 0.76)
            } else {
                Ink::WHITE
            };
            d.image(
                FOE,
                q,
                vec2(w, w * area.height as f32 / area.width as f32) * s,
            )
            .region(area)
            .mirrored(f.facing > 0.)
            .tint(tint);
            if f.boss {
                d.radial(
                    q,
                    vec2(138., 15.) * s,
                    rgba(0x040d23, 0.52),
                    rgba(0x040d23, 0.),
                );
            }
            if f.charge > 0. {
                let center = if f.boss {
                    q - Vec2::Y * 235. * s
                } else {
                    q - Vec2::Y * 61. * s
                };
                glow(d, center, 31. * s, 0xff361f, 0.95);
                d.arc(
                    center,
                    19. * s,
                    -FRAC_PI_2..f.charge * TAU - FRAC_PI_2,
                    3. * s,
                    rgb(0xffb43c),
                );
                label(d, "!", center, 23. * s, Ink::WHITE);
            }
            if !f.boss && f.hp.fraction() < 1. {
                let pos = q - Vec2::Y * 68. * s;
                d.rounded_rect(
                    Rect::from_center_size(pos, vec2(50., 5.) * s),
                    2. * s,
                    rgba(0x190f21, 0.82),
                );
                d.rect(
                    Rect::from_corners(
                        pos - vec2(23., 1.5) * s,
                        pos + vec2(46. * f.hp.fraction() - 23., 1.5) * s,
                    ),
                    rgb(0xff7e58),
                );
            }
        }
        let h = &self.player;
        let origin = l.screen(p);
        let area = HERO_FRAMES[h.anim.frame()];
        let dim = vec2(area.width as f32, area.height as f32) * 0.388 * s;
        let face = if h.anim.state() == Move::Attack {
            h.blade_dir
        } else {
            h.body.facing
        };
        if h.body.grounded() {
            d.radial(
                origin,
                vec2(91., 10.) * s,
                rgba(0x060d20, 0.67),
                rgba(0x060d20, 0.),
            );
        }
        if h.body.dashing() {
            for i in (1..=4).rev() {
                let delta = vec2(i as f32 * 26. * face, 0.) * s;
                d.image(HERO, origin - delta, dim)
                    .region(area)
                    .mirrored(face < 0.)
                    .tint(rgba(0x57fffc, 0.46 - i as f32 * 0.09));
            }
        }
        let tint = if h.flash > 10 {
            Ink::linear_rgb(2.5, 0.9, 0.9)
        } else if h.hp.protected() && !h.body.dashing() && self.age % 8 < 4 {
            rgba(0xffdddd, 0.68)
        } else {
            Ink::WHITE
        };
        d.image(HERO, origin, dim)
            .region(area)
            .mirrored(face < 0.)
            .tint(tint);
        if h.sword_age < 10 {
            let q = origin + vec2(face * 99., -76.) * s;
            let k = h.sword_age as f32 / 10.;
            let w = if h.combo == 3 { 255. } else { 190. };
            d.image(ITEMS, q, Vec2::splat(w * s))
                .region(BLADE)
                .mirrored(face < 0.)
                .rotate(face * (k - 0.4) * 0.78)
                .tint(rgba(0xffffff, 1. - k * k));
            glow(
                d,
                q + Vec2::X * face * 38. * s,
                98. * s,
                0x6fffff,
                0.45 * (1. - k),
            );
        }
    }

    fn effects(&self, d: &mut Draw2D, l: Lens2d, frame: FrameTime, t: f32) {
        let s = l.scale;
        for e in self.fx.iter() {
            let p = l.screen(e.at(frame.alpha).truncate());
            let tint = match e.kind {
                0 => 0xffd8b7,
                1 => 0x80ffff,
                2 => 0xffbf34,
                _ => 0xff5235,
            };
            let k = 1. - e.progress();
            let size = e.size * s * k;
            if e.kind == 0 {
                d.circle(p, size * 1.5, rgba(tint, k * 0.56));
            } else {
                let u = e.velocity.truncate().normalize_or_zero();
                d.line(p, p - u * (size * 4.5), 1.8 * s * k, rgba(tint, 0.98));
                shape(d, p, vec2(size, size * 2.), e.angle, rgba(0xfffee6, k));
                glow(d, p, size * 5., tint, k * 0.6);
            }
        }
        // A deterministic petal field follows its own parallax plane.
        for i in 0..77 {
            let f = i as f32;
            let k = 0.34 + (f * 0.43).fract() * 1.04;
            let w = l.size.x + 80. * s;
            let h = l.size.y + 80. * s;
            let x = (f * 413.37 * s
                + (t * 53. * k - l.center.x * k + (t * 1.6 + f).sin() * 32.) * s)
                .rem_euclid(w)
                - 40. * s;
            let y = (f * 237.1 * s + (t * 38. * k - l.center.y * k + (t * 2. + f).cos() * 18.) * s)
                .rem_euclid(h)
                - 40. * s;
            let p = vec2(x, y);
            let r = (1.7 + k * k * 2.8) * s;
            let angle = f + (1.45 + k * 0.8) * t;
            let long = Vec2::from_angle(angle) * r;
            let wide = long.perp() * (0.14 + 0.43 * (angle * 0.83).sin().abs());
            d.polygon(
                &[
                    p - long,
                    p - wide - long * 0.18,
                    p - wide * 0.58 + long * 0.67,
                    p + long,
                    p + wide * 0.94,
                ],
                rgba(if i % 3 == 0 { 0xff88ac } else { 0xffd3db }, k * 0.72),
            );
        }
        if self.player.flash > 0 {
            let a = self.player.flash as f32 / 20.;
            d.gradient(
                Rect::from_corners(Vec2::ZERO, l.size * vec2(1., 0.42)),
                rgba(0xff2f30, a * 0.47),
                rgba(0xff2f30, 0.),
            );
            d.gradient(
                Rect::from_corners(l.size * vec2(0., 0.6), l.size),
                rgba(0xff2f30, 0.),
                rgba(0xfa2f28, a * 0.63),
            );
        }
    }

    fn overlay(&self, d: &mut Draw2D, h: Hud) {
        let s = h.scale;
        let p = h.top_left(vec2(75., 74.));
        let deep = rgba(0x071624, 0.91);
        let gold = rgb(0xffdb96);
        let light = rgb(0xfff2cf);
        let bar = |d: &mut Draw2D, base: Vec2, w: f32, height: f32, color: Ink| {
            d.polygon(
                &[
                    base,
                    base + vec2(w, 0.) * s,
                    base + vec2(w - height * 0.64, height) * s,
                    base + vec2(0., height) * s,
                ],
                color,
            );
        };
        bar(d, p + vec2(1., -21.) * s, 257., 34., gold);
        bar(d, p + vec2(1., -19.) * s, 253., 30., deep);
        for i in 0..6 {
            let pos = p + vec2(36. + i as f32 * 34., -15.) * s;
            let lit = i < self.player.hp.remaining();
            let tint = if lit { rgb(0xe63548) } else { rgb(0x412336) };
            let poly = |d: &mut Draw2D, dy: f32, color: Ink| {
                d.polygon(
                    &[
                        pos,
                        pos + vec2(31., 0.) * s,
                        pos + vec2(31. - dy * 0.55, dy) * s,
                        pos + vec2(-dy * 0.55, dy) * s,
                    ],
                    color,
                )
            };
            poly(d, 21., tint);
            if lit {
                poly(d, 9., rgb(0xff7568));
                poly(d, 2., rgb(0xffc799));
            }
        }
        let amount =
            (1. - self.player.body.dash_cooldown() / self.player.tune.dash_cooldown).clamp(0., 1.);
        bar(d, p + vec2(1., 13.) * s, 202., 13., deep);
        if amount > 0.03 {
            bar(d, p + vec2(30., 15.) * s, 167. * amount, 8., rgb(0x4ae4df));
        }
        d.circle(p, 45. * s, deep);
        d.arc(p, 43. * s, 0.0..TAU, 2. * s, gold);
        d.image(ITEMS, p, vec2(119., 111.) * s)
            .region(MASK)
            .depth(25.);
        if self.touch {
            let pause = Self::pause_button(h);
            d.circle(pause.center, 31. * s, deep);
            d.arc(pause.center, 31. * s, 0.0..TAU, 1.8 * s, gold);
            for dir in [-1., 1.] {
                let at = pause.center + Vec2::X * dir * 6. * s;
                d.line(
                    at - Vec2::Y * 11. * s,
                    at + Vec2::Y * 11. * s,
                    5. * s,
                    light,
                );
            }
        }
        let counter = h.top_right(vec2(if self.touch { 183. } else { 92. }, 61.));
        d.rounded_rect(
            Rect::from_center_size(counter, vec2(132., 45.) * s),
            22. * s,
            deep,
        );
        d.arc(
            counter - Vec2::X * 43. * s,
            22. * s,
            0.0..TAU,
            1.8 * s,
            gold,
        );
        d.image(ITEMS, counter - Vec2::X * 43. * s, Vec2::splat(50. * s))
            .region(BLOOM)
            .depth(22.);
        d.text(
            format!("{:02} / {}", self.collected, self.level.pickups.len()),
            counter + vec2(18., 0.) * s,
            16. * s,
            light,
        );

        let center = d.size() * 0.5;
        if let Some(b) = self.level.foes.last()
            && b.hp.alive()
            && self.player.body.feet.x > 3490.
        {
            let q = vec2(center.x, h.safe.max.y - 79. * s);
            let w = 385. * s;
            label(d, "THE ASH WARDEN", q, 22. * s, light);
            d.rounded_rect(
                Rect::from_center_size(q + Vec2::Y * 29. * s, vec2(w + 10. * s, 21. * s)),
                9. * s,
                deep,
            );
            let start = q + vec2(-w * 0.5, 23. * s);
            d.gradient(
                Rect::from_corners(start, start + vec2(w * b.hp.fraction(), 12. * s)),
                rgb(0xff9c59),
                rgb(0xb52f45),
            );
        } else if self.notice > 0 {
            label(
                d,
                "LANTERN  KINDLED",
                vec2(center.x, 144. * s),
                24. * s,
                light,
            );
        } else if !self.touch && self.age < 540 {
            let pt = vec2(center.x, d.height() - 45. * s);
            d.rounded_rect(
                Rect::from_center_size(pt, vec2(682., 38.) * s),
                19. * s,
                rgba(0x041527, 0.72),
            );
            label(
                d,
                "A D   MOVE       SPACE   JUMP x2       J   STRIKE       SHIFT   DASH",
                pt,
                14. * s,
                light,
            );
        }
        if self.touch {
            let (stick, buttons) = Self::pad_layout(h);
            let edge = rgba(0xfffbde, 0.65);
            let bg = rgba(0x03213a, 0.39);
            d.circle(stick.center, stick.radius, bg);
            d.arc(stick.center, stick.radius, 0.0..TAU, 2. * s, edge);
            let knob = stick.center + self.pad.direction * stick.radius * 0.6;
            d.circle(knob, stick.radius * 0.38, edge);
            for (b, name) in buttons.into_iter().zip(["CUT", "JUMP", "DASH"]) {
                d.circle(
                    b.circle.center,
                    b.circle.radius,
                    if self.pad.actions.held(b.action) {
                        rgba(0x6df8ff, 0.68)
                    } else {
                        bg
                    },
                );
                d.arc(b.circle.center, b.circle.radius, 0.0..TAU, 2. * s, edge);
                label(d, name, b.circle.center, 20. * s, light);
            }
        }
        if self.paused || self.state != Outcome::Playing {
            let title = if self.paused {
                "P A U S E D"
            } else if self.state == Outcome::Victory {
                "D A W N   B R E A K S"
            } else {
                "F A L L E N"
            };
            d.gradient(
                Rect::from_corners(Vec2::ZERO, d.size()),
                rgba(0x08152a, 0.56),
                rgba(0x040719, 0.84),
            );
            let line = vec2(183. * s, 0.);
            let q = center + vec2(0., 18.) * s;
            d.line(q - line, q + line, 1.5 * s, gold);
            shape(d, q, vec2(11., 6.) * s, 0., gold);
            label(d, title, center - Vec2::Y * 34. * s, 42. * s, light);
            let prompt = if self.paused && self.touch {
                "TAP   TO   RESUME"
            } else if self.paused {
                "ESC   RESUME"
            } else {
                "TAP  /  SPACE   TO RESTART"
            };
            label(d, prompt, center + Vec2::Y * 79. * s, 18. * s, light);
        }
    }
}
