//! Layered presentation. The 3D camera renders before RNKit's Draw2D HUD.
use crate::quest::{Goal, Quest};
use rnkit_game::{
    FrameTime, SceneRunner, Session,
    bevy::{
        core_pipeline::tonemapping::Tonemapping, ecs as bevy_ecs, post_process::bloom::Bloom,
        prelude::*,
    },
    host::Stage,
    sprites::Draw2D,
    ui::Hud,
};
type State = Session<SceneRunner<Quest>>;
#[derive(Component)]
struct Follow;
pub fn install(app: &mut App) {
    crate::actor::install(app);
    crate::effects::install(app);
    app.add_plugins((rnkit_game::model::WaterPlugin, rnkit_game::ResolutionPlugin))
        .add_systems(
            Startup,
            (setup, crate::environment::setup, crate::environment::pools),
        )
        .add_systems(Update, camera.in_set(Stage::Present));
}
fn setup(mut commands: Commands, state: Res<State>) {
    let q = &state.game.scene;
    let mut camera = commands.spawn((
        Camera3d::default(),
        Follow,
        rnkit_game::RenderScale(q.scale.unwrap_or(q.tier.budget().render_scale)),
        Projection::Perspective(PerspectiveProjection {
            fov: FOV,
            near: 0.07,
            far: 380.,
            ..default()
        }),
        Msaa::Off,
        DistanceFog {
            color: Color::srgb(0.66, 0.84, 0.91),
            falloff: FogFalloff::Linear {
                start: 16.,
                end: 80.,
            },
            ..default()
        },
        Tonemapping::TonyMcMapface,
        Transform::from_translation(q.pose.eye).looking_at(q.pose.target, Vec3::Y),
    ));
    if q.tier.budget().bloom {
        camera.insert(Bloom {
            intensity: 0.16,
            ..Bloom::NATURAL
        });
    }
}
fn camera(state: Res<State>, mut view: Query<&mut Transform, With<Follow>>) {
    let q = &state.game.scene;
    let pose = view_pose(q, state.display_alpha());
    if let Ok(mut tr) = view.single_mut() {
        *tr = Transform::from_translation(pose.eye).looking_at(pose.target, Vec3::Y);
    }
}
use rnkit_game::render::CameraPose;
use std::f32::consts::{PI, TAU};
const FOV: f32 = 60_f32.to_radians();
const NIGHT: u32 = 0x0d1829;
const GOLD: u32 = 0xffd287;
const LIGHT: u32 = 0xfff7dd;
const MINT: u32 = 0x7bffed;
const ROSE: u32 = 0xff5968;

pub fn alpha(q: &Quest, t: f32) -> f32 {
    if q.pause || matches!(q.goal, Goal::Complete | Goal::Fallen) {
        1.
    } else {
        t
    }
}
fn view_pose(q: &Quest, t: f32) -> CameraPose {
    let a = alpha(q, t);
    let mut pose = q.previous_pose.between(q.pose, a);
    let trauma = (q.hero.flash as f32 * 0.1).powi(2);
    if trauma > 0. {
        let k = (q.ticks as f32 + a) * 2.7;
        pose.target += vec3(k.sin(), 0.8 * (k * 1.6).cos(), 0.) * (0.051 * trauma);
    }
    pose
}

fn rgba(c: u32, a: f32) -> Color {
    Color::srgba_u8(
        (c >> 16) as u8,
        (c >> 8) as u8,
        c as u8,
        (a.clamp(0., 1.) * 255.) as u8,
    )
}
fn label(d: &mut Draw2D, text: &'static str, p: Vec2, size: f32, color: Color) {
    d.text(text, p + vec2(0., size * 0.08), size, rgba(0x030a15, 0.94));
    d.text(text, p, size, color).z = 101.;
}
fn lozenge(d: &mut Draw2D, p: Vec2, x: f32, y: f32, color: Color) {
    let w = Vec2::X * x;
    let h = Vec2::Y * y;
    d.polygon(&[p - w, p + h, p + w, p - h], color);
}
fn strip(d: &mut Draw2D, p: Vec2, s: f32, w: f32, h: f32, f: f32, c: u32) {
    let left = p - vec2(w, h) * 0.5 * s;
    let ratio = f.clamp(0., 1.);
    d.rounded_rect(
        Rect::from_center_size(p, vec2(w + 5., h + 5.) * s),
        s * 4.,
        rgba(0x030e19, 0.88),
    );
    if ratio > 0. {
        let span = w * ratio * s;
        d.rounded_rect(
            Rect::from_corners(left, left + vec2(span, h * s)),
            s * 2.,
            rgba(c, 1.),
        );
        d.line(
            left + Vec2::Y * s,
            left + vec2(span, s),
            1.4 * s,
            rgba(LIGHT, 0.45),
        );
    }
}
fn vitals(q: &Quest, d: &mut Draw2D, h: Hud) {
    let s = h.scale;
    let p = h.top_left(vec2(66., 65.));
    let ink = rgba(NIGHT, 0.8);
    let gold = rgba(GOLD, 1.);
    let bar = p + Vec2::X * 136. * s;
    d.rounded_rect(
        Rect::from_center_size(bar + vec2(3., -3.) * s, vec2(268., 60.) * s),
        9. * s,
        ink,
    );
    d.line(
        p + vec2(21., -33.) * s,
        p + vec2(264., -33.) * s,
        1.1 * s,
        gold,
    );
    d.circle(p, 40. * s, rgba(0x071622, 0.96));
    for a in [0., PI] {
        d.arc(p, 36. * s, (a + 0.11)..(a + PI - 0.11), 2. * s, gold);
        d.arc(p, 31. * s, (a + 0.3)..(a + PI - 0.3), s, gold);
        lozenge(d, p + Vec2::from_angle(a) * 36. * s, 5. * s, 3.5 * s, gold);
    }
    label(d, "LV", p - Vec2::Y * s * 11., 12. * s, gold);
    label(
        d,
        if q.hero.level == 1 { "1" } else { "2" },
        p + Vec2::Y * s * 9.,
        23. * s,
        rgba(LIGHT, 1.),
    );
    let x = p + Vec2::X * s * 149.;
    strip(d, x + Vec2::Y * s, s, 211., 11., q.hero.hp.fraction(), ROSE);
    strip(
        d,
        x + Vec2::Y * 16. * s,
        s,
        211.,
        5.,
        q.energy as f32 * 0.01,
        MINT,
    );
    label(d, "R E I", bar - vec2(64., 18.) * s, 14. * s, gold);
    d.text(
        format!("{} / {}", q.hero.hp.remaining(), q.hero.hp.maximum()),
        bar + vec2(74., -18.) * s,
        15. * s,
        rgba(LIGHT, 1.),
    );
    for i in 0..2 {
        let pt = p + vec2(57. + i as f32 * 22., 43.) * s;
        lozenge(d, pt, 10. * s, 12. * s, rgba(NIGHT, 0.92));
        lozenge(
            d,
            pt,
            6.5 * s,
            8. * s,
            rgba(if i < q.flasks { MINT } else { 0x526375 }, 1.),
        );
    }
    if !q.touch {
        label(
            d,
            "[ I ]   HEAL",
            p + vec2(147., 43.) * s,
            13. * s,
            rgba(LIGHT, 1.),
        );
    }
    if q.energy >= 100 && !q.touch {
        label(
            d,
            "[ E ]   BURST READY",
            p + vec2(233., 70.) * s,
            15. * s,
            rgba(MINT, 1.),
        );
    }
}
fn objectives(q: &Quest, d: &mut Draw2D, h: Hud) {
    let p = h.top_right(vec2(if q.touch { 239. } else { 163. }, 61.));
    let s = h.scale;
    let text = match q.goal {
        Goal::Seals => "BREAK THE SEALS",
        Goal::Warden => "DEFEAT THE WARDEN",
        Goal::Gate => "ENTER THE GATE",
        Goal::Complete => "QUEST COMPLETE",
        Goal::Fallen => "FALLEN",
    };
    d.rounded_rect(
        Rect::from_center_size(p, vec2(256., 66.) * s),
        10. * s,
        rgba(NIGHT, 0.72),
    );
    d.line(
        p + vec2(-114., -33.) * s,
        p + vec2(114., -33.) * s,
        s,
        rgba(GOLD, 0.94),
    );
    label(d, text, p - Vec2::Y * 11. * s, 16. * s, rgba(LIGHT, 1.));
    d.line(
        p + vec2(-65., 14.) * s,
        p + vec2(65., 14.) * s,
        s,
        rgba(GOLD, 0.64),
    );
    for i in 0..3 {
        let center = p + vec2((i as f32 - 1.) * 27., 14.) * s;
        lozenge(d, center, 7.5 * s, 9. * s, rgba(GOLD, 1.));
        lozenge(
            d,
            center,
            6. * s,
            7. * s,
            rgba(if i < q.seals { 0xfca53c } else { NIGHT }, 1.),
        );
        if i < q.seals {
            lozenge(d, center, 3. * s, 4. * s, rgba(LIGHT, 1.));
        }
    }
    let center = h.anchor(vec2(0.5, 0.), vec2(0., 61.));
    if q.goal == Goal::Warden {
        let boss = q.enemies.last().unwrap();
        let center = if h.safe.width() < 1110. * s {
            center + Vec2::Y * 86. * s
        } else {
            center
        };
        label(
            d,
            "C I N D E R    W A R D E N",
            center - Vec2::Y * 16. * s,
            16. * s,
            rgba(LIGHT, 1.),
        );
        strip(
            d,
            center + Vec2::Y * 6. * s,
            s,
            339.,
            9.,
            boss.unit.hp.fraction(),
            0xe23d49,
        );
        for a in [-1., 1.] {
            lozenge(
                d,
                center + vec2(a * 170., 6.) * s,
                7. * s,
                9. * s,
                rgba(GOLD, 1.),
            );
        }
    } else if h.safe.width() > 1060. * s {
        let at = q.hero.position();
        let target = q
            .enemies
            .iter()
            .filter(|e| e.unit.hp.alive() && !e.boss)
            .min_by(|a, b| {
                a.unit
                    .position()
                    .distance_squared(at)
                    .total_cmp(&b.unit.position().distance_squared(at))
            })
            .map_or(crate::world::GATE, |e| e.unit.position());
        let v = target - at;
        let angle = (-v.x).atan2(-v.z) - q.camera.yaw;
        let offset = -angle.sin().atan2(angle.cos()).clamp(-1.3, 1.3) * 84.;
        let mid = center - Vec2::Y * 6. * s;
        d.line(
            mid - Vec2::X * s * 121.,
            mid + Vec2::X * s * 121.,
            1.6 * s,
            rgba(NIGHT, 0.7),
        );
        for i in -5_i32..=5 {
            let tick = mid + Vec2::X * (i as f32 * 24. * s);
            let h = if i % 5 == 0 { 8. } else { 4. };
            d.line(tick - Vec2::Y * h * s, tick, 1.5 * s, rgba(LIGHT, 0.88));
        }
        let pos = mid + Vec2::X * s * offset;
        lozenge(d, pos, 9. * s, 12. * s, rgba(NIGHT, 0.98));
        lozenge(d, pos, 6. * s, 8. * s, rgba(GOLD, 1.));
        let below = pos + Vec2::Y * 25. * s;
        d.rounded_rect(
            Rect::from_center_size(below, vec2(46., 19.) * s),
            6. * s,
            rgba(NIGHT, 0.52),
        );
        d.text(
            format!("{:.0} m", v.length()),
            below,
            13. * s,
            rgba(LIGHT, 1.),
        );
    }
}

fn controls(q: &Quest, d: &mut Draw2D, h: Hud) {
    let s = h.scale;
    if !q.touch {
        if q.ticks < 600 {
            let p = h.bottom_left(vec2(329., 45.));
            d.rounded_rect(
                Rect::from_center_size(p, vec2(597., 40.) * s),
                12. * s,
                rgba(NIGHT, 0.67),
            );
            label(
                d,
                "WASD  Move    RMB  Look    J  Strike    K  Roll    Space  Jump    Esc  Pause",
                p,
                13. * s,
                rgba(LIGHT, 1.),
            );
        }
        return;
    }
    let (stick, buttons) = Quest::pad_layout(h);
    let r = stick.radius;
    let x = stick.center;
    d.circle(x, r, rgba(NIGHT, 0.38));
    for i in 0..4 {
        let a = i as f32 * PI * 0.5;
        d.arc(x, r, (a - 0.64)..(a + 0.64), 2. * s, rgba(LIGHT, 0.86));
        let v = Vec2::from_angle(a);
        let p = x + v * (r - 16. * s);
        let w = v.perp() * 8. * s;
        d.polygon(&[p - w, p + v * 9. * s, p + w], rgba(GOLD, 0.84));
    }
    let grip = x + q.pad.direction * r * 0.65;
    d.circle(grip, r * 0.38, rgba(LIGHT, 0.45));
    d.arc(grip, r * 0.38, 0.0..TAU, 2. * s, rgba(LIGHT, 1.));
    for (i, (button, name)) in buttons
        .iter()
        .zip(["Strike", "Roll", "Jump", "Burst", "Heal"])
        .enumerate()
    {
        let center = button.circle.center;
        let r = button.circle.radius;
        let f = match i {
            1 => 1. - q.recovery as f32 / 44.,
            3 => q.energy as f32 / 100.,
            4 => q.flasks as f32 * 0.5,
            _ => 1.,
        };
        let c = if i >= 3 { MINT } else { GOLD };
        let down = q.pad.actions.held(button.action);
        d.circle(
            center,
            r,
            if down {
                rgba(0xaa5329, 0.79)
            } else {
                rgba(NIGHT, 0.54)
            },
        );
        d.arc(center, r, 0.0..TAU, s, rgba(LIGHT, 0.6));
        d.arc(
            center,
            r - 5. * s,
            -PI * 0.5..(TAU * f - PI * 0.5),
            3. * s,
            rgba(c, 0.96),
        );
        label(
            d,
            name,
            center,
            if i == 0 { 22. } else { 19. } * s,
            rgba(LIGHT, 1.),
        );
    }
    let pause = Quest::pause_button(h);
    d.circle(pause.center, pause.radius, rgba(NIGHT, 0.71));
    for dx in [-5., 5.] {
        let mid = pause.center + Vec2::X * (dx * s);
        d.line(
            mid - Vec2::Y * s * 10.,
            mid + Vec2::Y * s * 10.,
            5. * s,
            rgba(LIGHT, 1.),
        );
    }
}
fn targets(q: &Quest, d: &mut Draw2D, h: Hud, t: f32) {
    let Some(lens) = view_pose(q, t).perspective(d.size(), FOV) else {
        return;
    };
    let s = h.scale;
    for e in &q.enemies {
        let f = &e.unit;
        if !f.hp.alive() || f.position().distance_squared(q.hero.position()) > 144. {
            continue;
        }
        let pos =
            f.previous.lerp(f.position(), alpha(q, t)) + Vec3::Y * if e.boss { 3.96 } else { 2.44 };
        if let Some((p, z)) = lens.project(pos)
            && z > 0.2
            && h.safe.contains(p)
            && p.y > 103. * s
        {
            if !e.boss {
                strip(d, p, s, 75., 4., f.hp.fraction(), ROSE);
            }
            if f.charge > 0. {
                let mark = p - Vec2::Y * s * 26.;
                d.circle(mark, 16. * s, rgba(0x471324, 0.91));
                label(d, "!", mark, 20. * s, rgba(LIGHT, 1.));
                d.arc(
                    mark,
                    16. * s,
                    -PI * 0.5..(TAU * f.charge - PI * 0.5),
                    3. * s,
                    rgba(ROSE, 1.),
                );
            }
        }
    }
}
fn result(q: &Quest, d: &mut Draw2D, h: Hud) {
    let s = h.scale;
    let center = h.safe.center();
    let (title, color, instruction) = match q.goal {
        Goal::Complete => (
            "S A N C T U A R Y    R E S T O R E D",
            GOLD,
            if q.touch {
                "Tap to play again"
            } else {
                "Space   /   Play again"
            },
        ),
        Goal::Fallen => (
            "F A L L E N",
            ROSE,
            if q.touch {
                "Tap to retry"
            } else {
                "Space   /   Retry"
            },
        ),
        _ => (
            "P A U S E D",
            LIGHT,
            if q.touch {
                "Tap pause to return"
            } else {
                "Esc   /   Resume     R   /   Restart"
            },
        ),
    };
    d.gradient(h.safe, rgba(NIGHT, 0.14), rgba(NIGHT, 0.54));
    let at = center + Vec2::Y * 90. * s;
    d.rounded_rect(
        Rect::from_center_size(at, vec2(689., 167.) * s),
        15. * s,
        rgba(NIGHT, 0.86),
    );
    for sign in [-1., 1.] {
        let point = at + Vec2::Y * s * sign * 81.;
        d.line(
            point - Vec2::X * 320. * s,
            point + Vec2::X * 320. * s,
            s,
            rgba(color, 0.91),
        );
        lozenge(d, point, 13. * s, 7. * s, rgba(color, 1.));
    }
    label(d, title, at - Vec2::Y * 33. * s, 27. * s, rgba(color, 1.));
    d.text(
        format!(
            "{} / 3 Seals    |    Lv {}    |    {:02}m {:02}s",
            q.seals,
            q.hero.level,
            q.ticks / 3600,
            q.ticks / 60 % 60
        ),
        at + Vec2::Y * 7. * s,
        16. * s,
        rgba(LIGHT, 1.),
    );
    label(
        d,
        instruction,
        at + Vec2::Y * 47. * s,
        16. * s,
        rgba(MINT, 1.),
    );
}
pub fn interface(q: &Quest, d: &mut Draw2D, frame: FrameTime) {
    let t = frame.alpha;
    let Some(h) = Quest::hud(d.size(), frame.insets) else {
        return;
    };
    let s = h.scale;
    if q.hero.flash > 0 || q.heal_time > 0 {
        let (c, a) = if q.hero.flash > 0 {
            (ROSE, 0.058 * q.hero.flash as f32)
        } else {
            (MINT, 0.007 * q.heal_time as f32)
        };
        let rect = Rect::from_corners(Vec2::ZERO, vec2(d.width(), d.height() * 0.29));
        d.gradient(rect, rgba(c, a), rgba(c, 0.));
        d.gradient(
            Rect::from_corners(Vec2::Y * d.height() * 0.71, d.size()),
            rgba(c, 0.),
            rgba(c, a),
        );
    }
    controls(q, d, h);
    vitals(q, d, h);
    objectives(q, d, h);
    targets(q, d, h, t);
    if q.pause || matches!(q.goal, Goal::Complete | Goal::Fallen) {
        result(q, d, h);
    } else if q.reward > 0 {
        let text = if q.goal == Goal::Gate {
            "GATE   OPENED"
        } else if q.seals == 2 {
            "LEVEL   2    /    +1   DAMAGE"
        } else {
            "SEAL   RELEASED"
        };
        let at = h.anchor(
            vec2(0.5, 1.),
            vec2(0., -129. - (115 - q.reward) as f32 * 0.11),
        );
        d.rounded_rect(
            Rect::from_center_size(at, vec2(313., 35.) * s),
            12. * s,
            rgba(NIGHT, 0.72),
        );
        label(d, text, at, 16. * s, rgba(GOLD, 1.));
    }
}
