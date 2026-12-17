use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let vertical = state(|| "Top");
    let horizontal = state(|| "Left");
    let page = scroll_view(col! {
        text("Heading").height(108),
        text("Footnote").height(108),
    })
    .viewport(224, 160)
    .test_id("page")
    .on_scroll(move |position| {
        vertical.set(if position.offset == 0 {
            "Top"
        } else if position.offset == position.max_offset {
            "Bottom"
        } else {
            "Reading"
        });
    });
    let bar = scroll_view(row! {
        text("Previous").width(152),
        text("More").width(152),
    })
    .horizontal()
    .viewport(224, 64)
    .test_id("tools")
    .on_scroll(move |position| {
        horizontal.set(if position.offset == 0 {
            "Left"
        } else if position.offset == position.max_offset {
            "Right"
        } else {
            "Moving"
        });
    });
    col! {
        text(move || vertical.get()).test_id("vertical-status"),
        page,
        text(move || horizontal.get()),
        bar,
    }
    .gap(8)
}
