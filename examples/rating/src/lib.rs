//! A part that a package brings: a row of stars to rate something with.
//!
//! It is made of views of the kit, so it runs on every platform and needs
//! no code of a platform. An app uses it like a view of the kit:
//!
//! ```
//! use rnkit_example_rating::rating;
//! use rust_native::prelude::*;
//!
//! #[screen]
//! fn review() -> impl View {
//!     let stars = state(|| 3u8);
//!     col! {
//!         rating(stars).count(5).size(32),
//!         text(move || format!("{} of 5", stars.get())),
//!     }
//! }
//! ```
use rust_native::{Node, prelude::*};
use std::rc::Rc;

const GOLD: Color = Color::rgb(245, 166, 35);
const EMPTY: Color = Color::rgb(170, 176, 190);

/// What [`rating`] returns. Its methods set what the stars look like.
#[must_use]
pub struct Rating {
    value: State<u8>,
    count: u8,
    size: u16,
    color: Color,
    changed: Option<Rc<dyn Fn(u8)>>,
}

/// Five stars that follow `value`. A press on a star sets the value to its
/// number. A press on the star that is the value already sets zero.
pub fn rating(value: State<u8>) -> Rating {
    Rating {
        value,
        count: 5,
        size: 28,
        color: GOLD,
        changed: None,
    }
}

impl Rating {
    /// How many stars there are.
    pub fn count(mut self, count: u8) -> Self {
        self.count = count.max(1);
        self
    }
    /// The side of one star in logical units.
    pub fn size(mut self, size: u16) -> Self {
        self.size = size.max(1);
        self
    }
    /// The color of the stars up to the value.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
    /// Hear the new value after a press of the person.
    pub fn on_change(mut self, changed: impl Fn(u8) + 'static) -> Self {
        self.changed = Some(Rc::new(changed));
        self
    }
}

impl View for Rating {
    fn into_node(self) -> Node {
        let Self {
            value,
            count,
            size,
            color,
            changed,
        } = self;
        let stars = (1..=count).map(|star| {
            let changed = changed.clone();
            // The files are in this package. `asset!` names them from here,
            // whatever the app or another package has under the same path.
            let shape = icon(move || {
                if value.get() >= star {
                    asset!("assets/star.png")
                } else {
                    asset!("assets/star-outline.png")
                }
                .to_owned()
            })
            .size(size);
            button(shape)
                .foreground(move || if value.get() >= star { color } else { EMPTY })
                .label(format!("{star} of {count} stars"))
                .on_press(move || {
                    let next = if value.get() == star { 0 } else { star };
                    value.set(next);
                    if let Some(changed) = &changed {
                        changed(next)
                    }
                })
        });
        row! {}.gap(4).children(stars).into_node()
    }
}
