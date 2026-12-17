//! Controls that no two systems offer alike. They are built from the native
//! press area, text field and menu, so focus, keyboard and screen readers
//! work as usual. Like every control they start without a background, and
//! `tint` colors the part that is on.
use crate::{
    Align, Alignment, Attributes, Color, DecorationExt, Node, PaddingExt, Pressable, SizeExt,
    State, SurfaceExt, TextAlign, View, col, device, pressable, row, stack, text, view, when,
};
use rnkit_view::{IntoColor, Prop};
use std::rc::Rc;

/// The same neutral colors as a switch or a slider.
const ON: Color = Color::rgb(99, 99, 102);
const EDGE: Color = Color::rgb(142, 142, 147);

type Tint = Rc<dyn Fn() -> Color>;
fn tint(color: impl IntoColor) -> Tint {
    match color.into_color() {
        Prop::Fixed(color) => Rc::new(move || color),
        Prop::Dynamic(read) => read.into(),
    }
}

/// The mark of a checkbox or radio button, followed by its label.
fn mark(
    label: String,
    round: bool,
    on: Rc<dyn Fn() -> bool>,
    color: Tint,
    press: impl Fn() + 'static,
) -> Pressable {
    // A checked box is one filled shape. A fill inside a border would leave the
    // corners between the two open.
    let mark = crate::keyed(
        move || on(),
        move |on| {
            let (edge, fill) = (color.clone(), color.clone());
            match (on, round) {
                (false, _) => view()
                    .size(22)
                    .radius(if round { 11 } else { 6 })
                    .border(2, EDGE)
                    .into_node(),
                (true, false) => stack! { text("✓").bold().font_size(15).foreground(Color::WHITE) }
                    .size(22)
                    .radius(6)
                    .background(move || fill())
                    .into_node(),
                (true, true) => stack! { view().size(10).radius(5).background(move || fill()) }
                    .size(22)
                    .radius(11)
                    .border(2, move || edge())
                    .into_node(),
            }
        },
    );
    pressable(label.clone(), row! { mark, text(label) }.gap(10))
        .min_height(24)
        .on_press(press)
}

/// A box that is on or off, with its label.
#[must_use]
pub struct Checkbox {
    label: String,
    value: State<bool>,
    tint: Tint,
    attributes: Attributes,
}
pub fn checkbox(label: impl Into<String>, value: State<bool>) -> Checkbox {
    Checkbox {
        label: label.into(),
        value,
        tint: tint(ON),
        attributes: Attributes::at_caller(),
    }
}
impl Checkbox {
    pub fn tint(mut self, color: impl IntoColor) -> Self {
        self.tint = tint(color);
        self
    }
}
/// Move size, motion and platform options to the outermost control.
fn outer(attributes: Attributes, view: impl View) -> Node {
    view.into_node().map_attributes(move |own| {
        if attributes.layout != Default::default() {
            own.layout = attributes.layout;
        }
        own.native.extend(attributes.native);
    })
}
impl SizeExt for Checkbox {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl View for Checkbox {
    fn into_node(self) -> Node {
        let value = self.value;
        outer(
            self.attributes,
            mark(
                self.label,
                false,
                Rc::new(move || value.get()),
                self.tint,
                move || value.set(!value.get()),
            ),
        )
    }
}

/// One choice out of several, each on its own line.
#[must_use]
pub struct RadioGroup {
    items: Vec<String>,
    value: State<usize>,
    tint: Tint,
    attributes: Attributes,
}
pub fn radio_group<T: Into<String>>(
    items: impl IntoIterator<Item = T>,
    value: State<usize>,
) -> RadioGroup {
    RadioGroup {
        items: items.into_iter().map(Into::into).collect(),
        value,
        tint: tint(ON),
        attributes: Attributes::at_caller(),
    }
}
impl RadioGroup {
    pub fn tint(mut self, color: impl IntoColor) -> Self {
        self.tint = tint(color);
        self
    }
}
impl SizeExt for RadioGroup {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl View for RadioGroup {
    fn into_node(self) -> Node {
        let (value, color) = (self.value, self.tint);
        let rows = self.items.into_iter().enumerate().map(|(index, label)| {
            let on = Rc::new(move || value.get() == index);
            mark(label, true, on, color.clone(), move || value.set(index))
        });
        outer(
            self.attributes,
            col! {}.children(rows).gap(12).align(Align::Start),
        )
    }
}

/// Two to five choices next to each other.
#[must_use]
pub struct Segmented {
    items: Vec<String>,
    value: State<usize>,
    tint: Tint,
    attributes: Attributes,
}
pub fn segmented<T: Into<String>>(
    items: impl IntoIterator<Item = T>,
    value: State<usize>,
) -> Segmented {
    let mut control = Segmented {
        items: items.into_iter().map(Into::into).collect(),
        value,
        tint: tint(ON),
        attributes: Attributes::at_caller(),
    };
    control = control.width(280);
    control
}
impl Segmented {
    pub fn tint(mut self, color: impl IntoColor) -> Self {
        self.tint = tint(color);
        self
    }
}
impl SizeExt for Segmented {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl View for Segmented {
    fn into_node(self) -> Node {
        let (value, color) = (self.value, self.tint);
        let mut bar = row! {};
        for (index, label) in self.items.into_iter().enumerate() {
            let on = move || value.get() == index;
            let fill = color.clone();
            let shown = label.clone();
            // Only the selected part has a fill, so it is a part of its own.
            let content = crate::keyed(on, move |on| {
                let title = text(&*shown).font_size(15).lines(1).ellipsis();
                let cell = if on {
                    let fill = fill.clone();
                    stack! { title.foreground(Color::WHITE) }
                        .background(move || fill())
                        .radius(7)
                } else {
                    stack! { title }
                };
                cell.height(32).fill_width().into_node()
            });
            bar = bar.child(
                pressable(label, stack! { content }.fill_width())
                    .fill_width()
                    .on_press(move || value.set(index))
                    .grow(1),
            );
        }
        outer(self.attributes, bar.border(1, EDGE).radius(9).padding(1))
    }
}

/// A field that shows one item and opens the system's menu to change it.
#[must_use]
pub struct Select {
    title: String,
    items: Rc<[String]>,
    value: State<usize>,
    attributes: Attributes,
}
pub fn select<T: Into<String>>(
    title: impl Into<String>,
    items: impl IntoIterator<Item = T>,
    value: State<usize>,
) -> Select {
    Select {
        title: title.into(),
        items: items.into_iter().map(Into::into).collect(),
        value,
        attributes: Attributes::at_caller(),
    }
    .min_width(160)
}
impl SizeExt for Select {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for Select {}
impl DecorationExt for Select {}
impl PaddingExt for Select {}

/// A value with a small arrow. The app decides how the box around it looks.
fn field(
    label: String,
    shown: impl Fn() -> String + 'static,
    mut attributes: Attributes,
    press: impl Fn() + 'static,
) -> Node {
    let content = row! {
        text(shown).lines(1).ellipsis().text_align(TextAlign::Start).fill_width().grow(1),
        text("⌄").foreground(EDGE),
    }
    .gap(8)
    .fill_width();
    // The box is inside the press area, so its padding opens the menu as well.
    let Some(frame) = attributes.surface() else {
        return outer(attributes, pressable(label, content).on_press(press));
    };
    let size = frame.layout;
    let content = Node::Overlay {
        children: vec![content.into_node().into()],
        alignment: Alignment::Center,
        attributes: frame,
    };
    let mut button = pressable(label, content).on_press(press);
    let area = &mut button.attributes().layout;
    area.fill_width = size.fill_width;
    area.fill_height = size.fill_height;
    area.grow = size.grow;
    button.into_node()
}
impl View for Select {
    fn into_node(self) -> Node {
        let (title, items, value) = (self.title.clone(), self.items.clone(), self.value);
        let shown = self.items;
        field(
            self.title,
            move || shown.get(value.get()).cloned().unwrap_or_default(),
            self.attributes,
            move || {
                device::choose(
                    title.clone(),
                    items.iter().cloned(),
                    Some(value.get()),
                    move |index| value.set(index),
                )
            },
        )
    }
}

/// A day that the system's own date picker changes.
#[must_use]
pub struct DateField {
    label: String,
    value: State<device::Date>,
    attributes: Attributes,
}
pub fn date_field(label: impl Into<String>, value: State<device::Date>) -> DateField {
    DateField {
        label: label.into(),
        value,
        attributes: Attributes::at_caller(),
    }
    .min_width(160)
}
impl SizeExt for DateField {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for DateField {}
impl DecorationExt for DateField {}
impl PaddingExt for DateField {}
impl View for DateField {
    fn into_node(self) -> Node {
        let value = self.value;
        field(
            self.label,
            move || value.get().to_string(),
            self.attributes,
            move || device::pick_date(value.get(), move |date| value.set(date)),
        )
    }
}

/// Hour and minute that the system's own time picker changes.
#[must_use]
pub struct TimeField {
    label: String,
    value: State<(u8, u8)>,
    attributes: Attributes,
}
pub fn time_field(label: impl Into<String>, value: State<(u8, u8)>) -> TimeField {
    TimeField {
        label: label.into(),
        value,
        attributes: Attributes::at_caller(),
    }
    .min_width(160)
}
impl SizeExt for TimeField {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for TimeField {}
impl DecorationExt for TimeField {}
impl PaddingExt for TimeField {}
impl View for TimeField {
    fn into_node(self) -> Node {
        let value = self.value;
        field(
            self.label,
            move || {
                let (hour, minute) = value.get();
                format!("{hour:02}:{minute:02}")
            },
            self.attributes,
            move || {
                let (hour, minute) = value.get();
                device::pick_time(hour, minute, move |hour, minute| value.set((hour, minute)));
            },
        )
    }
}

/// A button that opens the system's menu with these commands.
pub fn menu<T: Into<String>>(
    title: impl Into<String>,
    items: impl IntoIterator<Item = T>,
    picked: impl Fn(usize) + 'static,
) -> crate::Button {
    let title = title.into();
    let items: Rc<[String]> = items.into_iter().map(Into::into).collect();
    let picked = Rc::new(picked);
    crate::button(title.clone()).on_press(move || {
        let picked = picked.clone();
        device::choose(title.clone(), items.iter().cloned(), None, move |index| {
            picked(index)
        });
    })
}

/// A text field with a button that clears it.
pub fn search_field(
    placeholder: impl Into<Rc<str>>,
    clear: impl Into<String>,
    value: State<String>,
) -> crate::Stack {
    let field = crate::text_field().placeholder(placeholder).value(value);
    let clear = clear.into();
    row! {
        text("⌕").font_size(20).foreground(EDGE),
        field.fill_width().grow(1),
        when(
            move || value.with(|text| !text.is_empty()),
            move || {
                pressable(clear.clone(), text("✕").font_size(14).foreground(EDGE))
                    .size(24)
                    .on_press(move || value.set(String::new()))
                    .into_node()
            },
        ),
    }
    .gap(8)
    .min_width(200)
    .min_height(24)
}

/// A count on the corner of another view. Nothing shows at zero.
pub fn badge(content: impl View, count: impl Fn() -> u32 + 'static) -> crate::Overlay {
    let count = Rc::new(count);
    let shown = count.clone();
    stack! {
        content,
        when(
            move || shown() > 0,
            move || {
                let count = count.clone();
                let label = text(move || match count() {
                    n if n > 99 => "99+".to_owned(),
                    n => n.to_string(),
                });
                stack! { label.font_size(11).bold().foreground(Color::WHITE) }
                    .min_width(18)
                    .height(18)
                    .radius(9)
                    .background(ON)
                    .padding_x(5)
                    .into_node()
            },
        )
        .at(Alignment::TopEnd)
        .offset(8, -8),
    }
}

/// A thin line between two parts.
pub fn divider() -> crate::Stack {
    view()
        .height(1)
        .fill_width()
        .background(Color::rgb(198, 198, 200))
}

/// A vertical scroll view that loads again when a finger pulls it down.
/// `title` shows above the content while `loading` is true. Set `loading` to
/// false when the new content is there. A mouse cannot pull, so offer a button
/// as well on a desktop.
pub fn refreshable(
    title: impl Into<String>,
    loading: State<bool>,
    content: impl View,
    refresh: impl Fn() + 'static,
) -> crate::ScrollView {
    let title = title.into();
    let busy = when(
        move || loading.get(),
        move || {
            stack! { text(title.clone()).font_size(14).foreground(EDGE) }
                .height(44)
                .into_node()
        },
    );
    crate::scroll_view(col! { busy, content }.fill_width()).on_pull(move || {
        if !loading.get() {
            loading.set(true);
            refresh();
        }
    })
}
