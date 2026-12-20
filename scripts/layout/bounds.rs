use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    let done = state(|| false);
    let blue = Color::rgb(48, 86, 230);
    let art = fit_box(
        300,
        200,
        view().test_id("art").dimensions(300, 200).background(blue),
    )
    .max_width(240)
    .max_height(160);
    stack!{
        art.at(Alignment::Top),
        view().test_id("ratio").width(120).aspect_ratio(3,2).background(blue).at(Alignment::Bottom),
        button("Activate").test_id("action").dimensions(140,52).on_press(move||done.set(true)),
        stack!{
            view().dimensions(140,52).gradient(LinearGradient::rgba(blue.with_alpha(90),blue.with_alpha(0)))
                .radius_edges(22,0,22,0).continuous_corners().shadow(blue.with_alpha(90),6,1,2),
        }.dimensions(140,52).hit_test(false),
        when(move||done.get(),||text("Activated")).at(Alignment::Bottom),
    }.fill()
}
