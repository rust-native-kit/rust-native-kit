use super::{BarAction, BarIcon, TabItem, TabScaffold, press_feedback as feedback};
use crate::{Node, prelude::*};
use rnkit_view::PageDetail;
use std::rc::Rc;

#[derive(Clone, Copy)]
struct Colors {
    background: Color,
    title: Color,
    secondary: Color,
    surface: Color,
    action: Option<Color>,
    tint: Color,
}

impl Colors {
    fn new(dark: bool, tint: Color, action: Option<Color>) -> Self {
        if dark {
            Self {
                background: Color::rgb(20, 21, 24),
                title: Color::WHITE,
                secondary: Color::rgb(185, 190, 201),
                surface: Color::rgb(44, 46, 52),
                action,
                tint,
            }
        } else {
            Self {
                background: Color::WHITE,
                title: Color::rgb(24, 29, 42),
                secondary: Color::rgb(107, 115, 132),
                surface: Color::rgb(243, 245, 249),
                action,
                tint,
            }
        }
    }
}

pub(super) fn build<K: Eq + Clone + 'static>(config: TabScaffold<K>) -> impl View {
    let tabs = config.pages.handle();
    let items = Rc::new(config.items);
    let labels = items.clone();
    let env = environment();
    let dark = move || {
        config
            .appearance
            .map_or_else(|| env.dark(), |mode| mode == ColorScheme::Dark)
    };
    let colors = move || Colors::new(dark(), config.tint, config.action_background);
    let width: Rc<dyn Fn() -> u16> = Rc::new(move || {
        config.width.as_ref().map_or_else(
            || (env.width() as u16).saturating_sub(32).max(1),
            |width| width().max(1),
        )
    });
    // Keep titles, action buttons, and tab icons mounted during a resize.
    let measure = width.clone();
    let header_width = width.clone();
    let metrics = move || (if crate::LIVE_SIZING { 0 } else { measure() }, dark());
    let (haptics, actions) = (config.haptics, config.actions);
    let (header_metrics, page_metrics) = (metrics.clone(), metrics.clone());
    let page_width = width.clone();
    let back = Rc::new(config.back);
    let page_back = back.clone();
    // The header, the pages next to the tab bar and the tab bar form one screen.
    let shell = move |body| {
        let header = keyed(
            move || (header_metrics(), tabs.shell_detail()),
            move |(_, detail)| {
                let width = header_width.clone();
                match detail {
                    Some(page) => {
                        detail_bar(tabs, &back, page, width, colors(), haptics).into_node()
                    }
                    None => root_bar(tabs, labels.clone(), &actions, width, colors()).into_node(),
                }
            },
        );
        col! {
            header,
            body,
            keyed(metrics, move |_| bottom_bar(tabs, &items, width.clone(), colors(), haptics).into_node()),
        }
        .fill()
        .background(move || colors().background)
        .into_node()
    };
    // A covering detail is a screen of its own with its own header.
    let detail = move |page: PageDetail, body| {
        let (width, back) = (page_width.clone(), page_back.clone());
        let header = keyed(page_metrics.clone(), move |_| {
            detail_bar(tabs, &back, page.clone(), width.clone(), colors(), haptics).into_node()
        });
        col! { header, body }
            .fill()
            .background(move || colors().background)
            .into_node()
    };
    col! { config.pages.framed(shell, detail).fill().grow(1) }
        .fill()
        .background(move || colors().background)
}

fn detail_bar<K: Eq + Clone + 'static>(
    tabs: TabsHandle<K>,
    back: &(String, Option<String>),
    page: PageDetail,
    width: Rc<dyn Fn() -> u16>,
    colors: Colors,
    haptics: bool,
) -> impl View {
    let button = page.back.map(|id| {
        let go = tabs.back_from(id);
        let content = match &back.1 {
            Some(source) => image(source.as_str()).size(21).into_node(),
            None => text("‹").font_size(26).foreground(colors.title).into_node(),
        };
        action(&back.0, content, colors).on_press(move || {
            if haptics {
                Haptic::Light.play();
            }
            go()
        })
    });
    let space = if button.is_some() { 52 } else { 0 };
    row! {}
        .children(button)
        .child(
            text(&*page.title)
                .bold()
                .font_size(21)
                .foreground(colors.title)
                .text_align(TextAlign::Start)
                .lines(1)
                .ellipsis()
                .bind_width(move || width().saturating_sub(space).max(1)),
        )
        .gap(10)
        .padding_y(10)
}

fn root_bar<K: Eq + Clone + 'static>(
    tabs: TabsHandle<K>,
    items: Rc<Vec<TabItem>>,
    actions: &[BarAction<K>],
    width: Rc<dyn Fn() -> u16>,
    colors: Colors,
) -> impl View {
    let space = (actions.len() as u16).saturating_mul(48);
    let title = text(move || items[tabs.selected_index()].title.clone())
        .bold()
        .font_size(21)
        .foreground(colors.title)
        .text_align(TextAlign::Start)
        .lines(1)
        .ellipsis()
        .bind_width(move || width().saturating_sub(space).max(1));
    let buttons = actions.iter().map(|item| {
        let run = item.run.clone();
        let icon = item.icon.clone();
        let selected = item.selected.clone();
        let picture = image(move || match &selected {
            Some(other) if (other.active)(tabs.selected()) => other.icon.asset.clone(),
            _ => icon.asset.clone(),
        })
        .size(21);
        action(&item.label, picture.into_node(), colors).on_press(move || run(tabs.selected()))
    });
    row! { title }.children(buttons).gap(6).padding_y(10)
}

fn action(label: &str, content: Node, colors: Colors) -> Pressable {
    let button = feedback(pressable(label, content), 0.9).dimensions(42, 42);
    match colors.action {
        Some(color) => button.background(color).radius(21),
        None => button,
    }
}

impl BarIcon {
    fn source(&self, selected: bool) -> String {
        if selected && let Some(source) = &self.selected {
            return source.clone();
        }
        self.asset.clone()
    }
}

fn bottom_bar<K: Eq + Clone + 'static>(
    tabs: TabsHandle<K>,
    items: &[TabItem],
    width: Rc<dyn Fn() -> u16>,
    colors: Colors,
    haptics: bool,
) -> impl View {
    let count = items.len() as u16;
    let rule = width.clone();
    let buttons = items.iter().enumerate().map(|(index, item)| {
        let selected = move || tabs.selected_index() == index;
        let width = width.clone();
        let icon = item.icon.clone();
        let picture = image(move || icon.source(selected())).size(23);
        let label = text(item.label.as_str())
            .font_size(12)
            .font_weight(FontWeight::Semibold)
            .foreground(move || {
                if selected() {
                    colors.tint
                } else {
                    colors.secondary
                }
            });
        feedback(
            pressable(
                item.label.as_str(),
                col! { picture, label }.gap(4).height(44),
            ),
            0.94,
        )
        .offset_y(move || if selected() { -2.0 } else { 0.0 })
        .height(64)
        .bind_width(move || (width().min(600) / count).max(1))
        .on_press(move || super::press_tab(tabs, index, haptics))
    });
    col! {
        view().height(1).bind_width(move ||rule()).background(colors.surface),
        row! {}.children(buttons),
    }
    .background(colors.background)
}
