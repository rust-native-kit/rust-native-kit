use super::TabScaffold;
use crate::{SizeExt, View};
use rnkit_ios::TabBar;

pub(super) fn build<K: Eq + Clone + 'static>(config: TabScaffold<K>) -> impl View {
    let tabs = config.pages.handle();
    let mut bar = TabBar::new()
        .leading_title(true)
        .fixed_header(config.fixed_header)
        .separate_buttons(true)
        .tint(config.tint);
    if let Some(scheme) = config.appearance {
        bar = bar.appearance(scheme);
    }
    for item in config.items {
        bar = bar.tab(&item.label, &item.icon.symbol, &item.title);
    }
    for action in config.actions {
        if let Some(other) = action.selected {
            bar = bar.toggle_button(
                &action.label,
                &action.icon.symbol,
                &other.icon.symbol,
                move || (other.active)(tabs.selected()),
                move || (action.run)(tabs.selected()),
            );
            continue;
        }
        bar = bar.button(&action.label, &action.icon.symbol, move || {
            (action.run)(tabs.selected())
        });
    }
    bar.attach(
        config.pages.fill(),
        move || tabs.selected_index(),
        move |index| super::press_tab(tabs, index, config.haptics),
    )
}
