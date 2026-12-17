use super::TabScaffold;
use crate::{ColorScheme, NativeHook, Node, SizeExt, View};
use rnkit_core::Hook;
use rnkit_platform::bars::{Bars, guest::ACTIONS};

pub(super) fn build<K: Eq + Clone + 'static>(config: TabScaffold<K>) -> Node {
    let tabs = config.pages.handle();
    let mut pages = config.pages.fill();
    let hooks = &mut pages.attributes().native;
    let wake = rnkit_lifecycle::updater();
    let actions = config.actions;
    let buttons = actions
        .iter()
        .map(|a| (a.label.clone(), a.icon.symbol.clone()))
        .collect();
    let mut icons = Vec::new();
    for (i, action) in actions.iter().enumerate() {
        if let Some(alt) = action.selected.clone() {
            let symbols = [action.icon.symbol.clone(), alt.icon.symbol];
            icons.push(NativeHook::bound(
                move || (alt.active)(tabs.selected()),
                move |flag| Hook::new(Bars::Icon(i, symbols[usize::from(*flag)].clone())),
            ));
        }
    }
    let token = ACTIONS.with(|listeners| {
        listeners.insert(Box::new(move |index, action| {
            wake.run(|| {
                if let Some(i) = action {
                    if let Some(a) = actions.get(i) {
                        (a.run)(tabs.selected());
                    }
                } else {
                    tabs.select_index(index);
                }
            });
        }))
    });
    rnkit_lifecycle::on_dispose(move || {
        ACTIONS.with(|listeners| listeners.remove(token));
    });
    let c = config.tint;
    hooks.push(NativeHook::Once(Hook::new(Bars::Install {
        token,
        tabs: config
            .items
            .into_iter()
            .map(|i| (i.label, i.icon.symbol, i.title))
            .collect(),
        actions: buttons,
        initial: tabs.selected_index(),
        tint: [c.0, c.1, c.2],
        dark: config.appearance.map(|s| s == ColorScheme::Dark),
        fixed_header: config.fixed_header,
        haptics: config.haptics,
    })));
    hooks.push(NativeHook::bound(
        move || tabs.selected_index(),
        |v| Hook::new(Bars::Select(*v)),
    ));
    hooks.extend(icons);
    pages.into_node()
}
