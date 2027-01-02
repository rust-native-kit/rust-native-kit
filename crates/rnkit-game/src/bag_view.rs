//! The bag of the player in the widgets of a scene.
use crate::{
    assets::AssetId,
    scene::{SceneError, ScenePlayer, SceneResult},
    story::{Book, Progress},
    ui::WidgetId,
};

/// Shows the places of [`Progress::bag`] in a panel that was made in Studio.
///
/// Every place is a panel `Place 1`, `Place 2` and so on. It shows the image
/// of its item, or the title without one, and how many there are in a label
/// `Count` inside of it. Places that accept `item` and carry as `item` let the
/// player move things around.
#[derive(Clone, Debug)]
pub struct BagView {
    panel: WidgetId,
    places: Vec<(WidgetId, Option<WidgetId>)>,
    open: bool,
    shown: Option<Vec<Option<(String, u32)>>>,
    language: String,
}
/// What the player did with the bag in this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BagEvent {
    /// A place was pressed, for example to use what is in it.
    Pressed(usize),
    /// Something changed its place.
    Moved { from: usize, to: usize },
    /// Carried out of the bag onto another widget, such as a shop or a bin.
    GivenTo { from: usize, widget: WidgetId },
}
impl BagView {
    /// The panel named `Bag`, if the scene has one. It begins closed.
    pub fn find(player: &mut ScenePlayer, book: &Book) -> SceneResult<Option<Self>> {
        match player.ui().id("Bag") {
            Ok(_) => Self::bind(player, "Bag", book).map(Some),
            Err(_) => Ok(None),
        }
    }
    pub fn bind(player: &mut ScenePlayer, panel: &str, book: &Book) -> SceneResult<Self> {
        let mut icons = Vec::new();
        for icon in book.story.icons() {
            icons.push(AssetId::new(icon).map_err(wrong)?);
        }
        player.keep_images(icons);
        let mut ui = player.ui_mut();
        let id = ui.id(panel).map_err(SceneError::Lookup)?;
        let names = (1..).map(|n| format!("Place {n}"));
        let places = names.map_while(|name| {
            let place = ui.find(id, &name)?;
            Some((place, ui.find(place, "Count")))
        });
        let places: Vec<_> = places.collect();
        if places.is_empty() {
            return Err(SceneError::Lookup(format!(
                "Put panels named \"Place 1\", \"Place 2\" and so on into {panel:?}."
            )));
        }
        ui.set_visible(id, false).map_err(wrong)?;
        Ok(Self {
            panel: id,
            places,
            open: false,
            shown: None,
            language: String::new(),
        })
    }
    pub fn places(&self) -> usize {
        self.places.len()
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn set_open(&mut self, player: &mut ScenePlayer, open: bool) {
        self.open = open;
        // The panel was found when it was bound.
        let _ = player.ui_mut().set_visible(self.panel, open);
    }
    /// Call once per tick, after the scene. Moves what was carried to another
    /// place, and shows the bag if it changed.
    pub fn step(
        &mut self,
        player: &mut ScenePlayer,
        book: &Book,
        progress: &mut Progress,
    ) -> SceneResult<Vec<BagEvent>> {
        let mut events = Vec::new();
        if self.open {
            let ui = player.ui();
            let place = |id| self.places.iter().position(|(place, _)| *place == id);
            for (i, (id, _)) in self.places.iter().enumerate() {
                if ui.clicked(*id) {
                    events.push(BagEvent::Pressed(i));
                }
            }
            for drop in ui.drops() {
                let (Some(from), Some(widget)) = (place(drop.widget), drop.target) else {
                    continue;
                };
                match place(widget) {
                    Some(to) if progress.carry(&book.story, from, to) => {
                        events.push(BagEvent::Moved { from, to });
                    }
                    Some(_) => {}
                    None if progress.bag().get(from).is_some_and(Option::is_some) => {
                        events.push(BagEvent::GivenTo { from, widget });
                    }
                    None => {}
                }
            }
        }
        let now: Vec<_> = (0..self.places.len())
            .map(|i| {
                let stack = progress.bag().get(i)?.as_ref()?;
                Some((stack.item.clone(), stack.count))
            })
            .collect();
        if self.shown.as_ref() == Some(&now) && self.language == book.language() {
            return Ok(events);
        }
        for ((id, count), stack) in self.places.iter().zip(&now) {
            let item = stack
                .as_ref()
                .and_then(|(name, _)| book.story.items.get(name));
            let icon = item.and_then(|item| AssetId::new(&item.icon).ok());
            player.set_icon(*id, icon.as_ref());
            let title = match item {
                Some(item) if icon.is_none() => book.say(&item.title),
                _ => "",
            };
            let mut ui = player.ui_mut();
            ui.set_label(*id, title).map_err(wrong)?;
            if let Some(count) = count {
                let number = stack.as_ref().map_or(0, |(_, number)| *number);
                let text = if number > 1 {
                    number.to_string()
                } else {
                    String::new()
                };
                ui.set_label(*count, &text).map_err(wrong)?;
            }
        }
        self.shown = Some(now);
        self.language = book.language().into();
        Ok(events)
    }
}
fn wrong(error: impl std::fmt::Display) -> SceneError {
    SceneError::Lookup(error.to_string())
}
