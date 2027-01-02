//! Reproduce the cost of dragging, resizing, and changing a HUD label.
//! Times cover a retained tree. The canvas and the renderer are excluded.
use super::*;

fn hud(delta: f32) -> Hud {
    Hud::new(vec2(1600. + delta, 1024.), Insets::default(), 1.).unwrap()
}
fn buttons(n: usize, overlapping: bool) -> WidgetTree {
    let mut tree = WidgetTree::new((0..n).map(|i| {
        let offset = if overlapping {
            Vec2::ZERO
        } else {
            vec2(50. * (i % 32) as f32, 32. * (i / 32) as f32)
        };
        WidgetNode::new(
            i as u64 + 1,
            Widget {
                size: vec2(43., 28.),
                offset,
                anchor: Vec2::ZERO,
                pivot: Vec2::ZERO,
                ..Widget::button("Test", 1)
            },
        )
    }))
    .unwrap();
    tree.layout(hud(0.)).unwrap();
    assert_eq!(
        tree.views().filter(|v| v.caption_visible).count(),
        if overlapping { 1 } else { n }
    );
    tree
}
fn time(label: &str, n: usize, mut work: impl FnMut(usize)) {
    const BATCH: usize = 4;
    let mut ns = Vec::with_capacity(64);
    for batch in 0..72 {
        let start = Instant::now();
        for i in 0..BATCH {
            work(batch * BATCH + i);
        }
        if batch >= 8 {
            ns.push(start.elapsed().as_nanos() / BATCH as u128);
        }
    }
    ns.sort_unstable();
    eprintln!(
        "HUD_CPU {label}_{n} n={n} batch={BATCH} samples=64 ns_p50={} ns_p95={} ns_p99={}",
        ns[31], ns[60], ns[63]
    );
}
#[test]
#[ignore = "CPU cost, run with --profile play --nocapture --test-threads=1"]
fn hud_layout_cost() {
    for n in [16, 128, 1024] {
        let mut tree = buttons(n, false);
        time("drag", n, |i| {
            tree.set_geometry(1, black_box(vec2((i % 4) as f32, 0.)), vec2(43., 28.))
                .unwrap();
            black_box(&tree);
        });
        time("resize", n, |i| {
            assert!(tree.layout(black_box(hud((i % 2 + 1) as f32))).unwrap());
            black_box(&tree);
        });
        time("label_presence", n, |i| {
            tree.set_label(1, black_box(if i % 2 == 0 { "" } else { "Test" }))
                .unwrap();
            black_box(&tree);
        });
        let mut stacked = buttons(n, true);
        time("stack", n, |i| {
            assert!(stacked.layout(black_box(hud((i % 2 + 1) as f32))).unwrap());
            black_box(&stacked);
        });
    }
}
