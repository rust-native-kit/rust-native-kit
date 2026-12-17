//! A replaceable preview. The worker owns only Rgb values.
use rust_native::prelude::*;
use std::time::Duration;
type Rgb = [u8; 3];
type Ramp = [Rgb; 5];
const SEA: (Rgb, Rgb) = ([29, 66, 141], [225, 241, 251]);
const SUN: (Rgb, Rgb) = ([164, 44, 76], [255, 218, 147]);

#[worker]
fn shades((left, right): (Rgb, Rgb)) -> Ramp {
    std::array::from_fn(|step| {
        let t = step as f32 / 4.;
        std::array::from_fn(|channel| {
            let a = left[channel] as f32;
            let b = right[channel] as f32;
            ((1. - t) * a * a + t * b * b).sqrt().round() as u8
        })
    })
}
fn chip(colors: State<Ramp>, index: usize) -> impl View {
    view()
        .dimensions(44, 78)
        .radius(12)
        .background(move || {
            let [r, g, b] = colors.get()[index];
            Color::rgb(r, g, b)
        })
        .child(text(""))
}

#[screen]
pub fn work() -> impl View {
    let colors = state(|| [[206, 218, 236]; 5]);
    let status = state(|| "준비 중".to_string());
    let preview = latest();
    let select = move |sea: bool| {
        status.set("색을 섞는 중".into());
        preview
            .run(async move {
                sleep(Duration::from_millis(90)).await;
                let ramp = compute(shades, if sea { SEA } else { SUN }).await?;
                let [r, g, b] = ramp[2];
                colors.set(ramp);
                let title = if sea { "바다" } else { "노을" };
                status.set(format!("{title} · #{r:02X}{g:02X}{b:02X}"));
                Ok::<(), ComputeError>(())
            })
            .on_error(move |message| status.set(message.to_string()));
    };
    let first = select.clone();
    let second = select.clone();
    on_appear(move || first(true));
    col! {
        text("색 조합 미리보기").bold().font_size(18).foreground(Color::rgb(28,48,92)),
        row!{chip(colors,0),chip(colors,1),chip(colors,2),chip(colors,3),chip(colors,4)}.gap(6),
        text(move||status.get()).font_size(15).foreground(Color::rgb(53,75,118)),
        row!{
            button("바다").min_width(100).on_press(move||select(true)),
            button("노을").min_width(100).on_press(move||second(false)),
        }.gap(12),
    }
    .padding(14)
    .gap(14)
    .background(Color::rgb(247, 249, 253))
    .radius(22)
}

#[test]
fn endpoints_and_mean() {
    for (pair, middle) in [(SEA, [160, 177, 204]), (SUN, [214, 157, 117])] {
        let ramp = shades.call(pair);
        assert_eq!([ramp[0], ramp[2], ramp[4]], [pair.0, middle, pair.1]);
    }
}
