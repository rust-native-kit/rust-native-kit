//! Stop a native animation at the visible position. A fixed rail provides
//! stable input coordinates while the child moves underneath the pointer.
use rust_native::prelude::*;
use std::cell::Cell;

const EDGE: f32 = 74.;

#[screen]
pub fn dock() -> impl View {
    let x = animatable(-EDGE);
    let message = state(|| "밀어서 이동".to_owned());
    let origin = Cell::new(-EDGE);
    let slide = move || {
        let target = if x.get() >= 0. { -EDGE } else { EDGE };
        x.animate_to(target)
            .using(Animation::linear())
            .delay_ms(240)
            .duration_ms(1560);
        message.set(
            if target > 0. {
                "오른쪽으로"
            } else {
                "왼쪽으로"
            }
            .into(),
        );
    };
    let grab = move || {
        let visible = x.stop();
        message.set(format!("멈춤 · {visible:.0}"));
    };
    let reset = move || {
        x.snap_to(-EDGE);
        message.set("밀어서 이동".into());
    };
    let release = move |position: f32, velocity: f32| {
        let dock = if position + velocity * 0.09 > 0. {
            EDGE
        } else {
            -EDGE
        };
        x.animate_to(dock)
            .spring()
            .velocity(velocity.clamp(-1000., 1000.));
        message.set(
            if dock > 0. {
                "오른쪽 고정"
            } else {
                "왼쪽 고정"
            }
            .into(),
        );
    };
    let handle = view()
        .dimensions(80, 44)
        .radius(15)
        .background(Color::rgb(40, 78, 182))
        .child(text("책갈피").foreground(Color::WHITE))
        .offset_x(x);
    let rail = view()
        .width(252)
        .padding(8)
        .background(Color::rgb(225, 233, 248))
        .radius(22)
        .child(handle)
        .on_drag(move |e| {
            if e.phase == GesturePhase::Start {
                origin.set(x.stop())
            }
            let pos = (origin.get() + e.translation.0).clamp(-EDGE, EDGE);
            match e.phase {
                GesturePhase::Cancel => {
                    x.snap_to(origin.get());
                    message.set("이동 취소".into())
                }
                GesturePhase::End => release(pos, e.velocity.0),
                _ => {
                    x.snap_to(pos);
                    message.set("옮기는 중".into())
                }
            }
        });
    col! {
        text(move||message.get()),
        rail,
        row! {
            button("자동 이동").on_press(slide),
            button("멈춤").on_press(grab),
            button("처음").on_press(reset),
        }.gap(8),
    }
    .gap(16)
}
