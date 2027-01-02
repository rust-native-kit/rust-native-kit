//! WinUI controls that Rust creates and changes itself, through the generated
//! bindings of the Windows App SDK. No C# stands between a command and the
//! control it changes.
#[path = "decoration.rs"]
mod decoration;
use crate::{Local, field::Words};
use rnkit_layout::{Axis, Position};
use rnkit_platform::{Edit, PressChange};
use rnkit_renderer::{Color, Hook, Kind, Layout, Paint, commands::Command};
use rnkit_view::{Native as NativeView, NativeHook, SizeExt};
use rnkit_windows_sdk::{
    Microsoft::UI::Xaml::{
        Automation::AutomationProperties,
        Controls::{
            Button, CheckBox, ComboBox, Control, ControlTemplate, DatePicker, Grid, Orientation,
            Panel,
            Primitives::{ButtonBase, ToggleButton},
            ProgressBar, ProgressRing, RadioButton, ScrollBarVisibility, ScrollMode, ScrollViewer,
            Slider, SplitView, StackPanel, TextBlock, TextBox, TimePicker, ToggleSwitch,
        },
        CornerRadius, DependencyObject, DependencyProperty, DependencyPropertyChangedCallback,
        FocusState, FrameworkElement, HorizontalAlignment,
        Markup::XamlReader,
        Media::{SolidColorBrush, VisualTreeHelper},
        TextAlignment, Thickness, UIElement, VerticalAlignment,
    },
    Windows::{Foundation::PropertyValue, UI::Color as Argb},
};
use std::cell::Cell;
use std::{collections::HashMap, rc::Rc};
use windows_core::{EventRevoker, HSTRING, Interface, Param, Result};

struct NativeMount(Option<Box<dyn FnOnce()>>);
impl Drop for NativeMount {
    fn drop(&mut self) {
        if let Some(cleanup) = self.0.take() {
            cleanup();
        }
    }
}

type CreateFn = dyn Fn() -> Result<(FrameworkElement, NativeMount)>;
type ConfigureFn = dyn Fn(&FrameworkElement) -> Result<()>;
/// What [`native`] puts in a hook.
struct Create(Box<CreateFn>);
/// What [`NativeExt::with_native`] puts in a hook.
struct Configure(Box<ConfigureFn>);

/// Any WinUI element as a part of the screen, placed like the built-in
/// controls: centered, at the size it asks for.
///
/// `create` runs once for every window that shows the view. Attach handlers
/// there, with [`on_event`](crate::on_event).
pub fn native<T>(create: impl Fn() -> Result<T> + 'static) -> NativeView
where
    T: Interface,
    for<'a> &'a T: Param<FrameworkElement>,
{
    NativeView::new(Hook::new(Create(Box::new(move || {
        Ok((create()?.cast()?, NativeMount(None)))
    }))))
}

/// Attach native resources to one mount. The returned cleanup runs on the
/// UI thread when the element is removed, including on a failed mount.
/// Each window has its own lifetime even when it reuses a declaration.
pub fn native_with_cleanup<T, D>(create: impl Fn() -> Result<(T, D)> + 'static) -> NativeView
where
    T: Interface,
    for<'a> &'a T: Param<FrameworkElement>,
    D: FnOnce() + 'static,
{
    NativeView::new(Hook::new(Create(Box::new(move || {
        let (element, cleanup) = create()?;
        let mount = NativeMount(Some(Box::new(cleanup)));
        Ok((element.cast()?, mount))
    }))))
}

/// Forward captured pointer batches from a custom WinUI element. Dropping
/// the returned revokers detaches the handlers.
pub fn watch_pointer(
    element: &FrameworkElement,
    capture: bool,
    receive: impl Fn(rnkit_platform::PointerBatch) + 'static,
) -> Result<Vec<EventRevoker>> {
    let send: crate::pointer::Input = Rc::new(move |_, batch| receive(batch));
    crate::pointer::bind(element, 0, &send, capture)
}

/// Reach the WinUI control behind a view of the kit.
pub trait NativeExt: SizeExt {
    /// Lends the control that the kit created, after its declared properties
    /// are set and before its children exist. A property that the
    /// declaration also binds is written again when its state changes.
    ///
    /// # Panics
    /// When the controls are created, if the control is not a `T`.
    #[must_use]
    fn with_native<T: Interface + 'static>(
        mut self,
        configure: impl Fn(&T) -> Result<()> + 'static,
    ) -> Self {
        let hook = Configure(Box::new(move |element| configure(&cast(element))));
        let hook = NativeHook::Once(Hook::new(hook));
        self.attributes().native.push(hook);
        self
    }

    /// Like [`NativeExt::with_native`], and again whenever `value` changes:
    /// how a control of the platform follows state. `value` is read like the
    /// text of a label; `apply` writes it to the control.
    #[must_use]
    fn bind_native<T: Interface + 'static, V: PartialEq + 'static>(
        mut self,
        value: impl Fn() -> V + 'static,
        apply: impl Fn(&T, &V) -> Result<()> + 'static,
    ) -> Self {
        let apply = Rc::new(apply);
        let hook = NativeHook::bound(value, move |value| {
            let apply = apply.clone();
            Hook::new(Configure(Box::new(move |element| {
                apply(&cast(element), &value)
            })))
        });
        self.attributes().native.push(hook);
        self
    }
}

fn cast<T: Interface>(element: &FrameworkElement) -> T {
    let name = std::any::type_name::<T>();
    element
        .cast()
        .unwrap_or_else(|_| panic!("this view is not a {name}"))
}
impl<V: SizeExt> NativeExt for V {}

/// What a view asks of the scroll view around it.
fn around(view: FrameworkElement, ask: rnkit_layout::Around) -> Result<()> {
    use rnkit_layout::Around;
    use rnkit_windows_sdk::Microsoft::UI::Dispatching::DispatcherQueueHandler;
    let scroll = |view: &FrameworkElement| {
        let mut above = VisualTreeHelper::GetParent(view).ok()?;
        loop {
            if let Ok(scroll) = above.cast::<ScrollViewer>() {
                return Some(scroll);
            }
            above = VisualTreeHelper::GetParent(&above).ok()?;
        }
    };
    match ask {
        // WinUI takes a pan away from a finger that something else follows.
        Around::Rest | Around::Still => {}
        Around::Start => {
            if let Some(scroll) = scroll(&view) {
                scroll.ScrollToVerticalOffset(0.0)?;
            }
        }
        // The view has its place after the changes of this turn.
        Around::Show => {
            let queue = view.DispatcherQueue()?;
            let own = Local::new(view);
            queue.TryEnqueue(&DispatcherQueueHandler::new(move || match own.try_get() {
                Some(view) => view.StartBringIntoView(),
                None => Ok(()),
            }))?;
        }
    }
    Ok(())
}

fn jump(view: &ScrollViewer, horizontal: bool, target: rnkit_renderer::ScrollTarget) -> Result<()> {
    view.UpdateLayout()?;
    let max = if horizontal {
        view.ScrollableWidth()?
    } else {
        view.ScrollableHeight()?
    };
    let offset = match target {
        rnkit_renderer::ScrollTarget::End => max,
        rnkit_renderer::ScrollTarget::Offset(n) => f64::from(n).min(max),
    };
    view.ChangeViewWithOptionalAnimation(
        horizontal.then_some(offset),
        (!horizontal).then_some(offset),
        None,
        true,
    )?;
    Ok(())
}

type Interaction = Rc<dyn Fn(u64, PressChange)>;

// A stock template replaces local brushes in its disabled and pointer
// states. A styled button keeps the native control and forwards the exact
// colors chosen by its interaction bindings to the presenter. Rows on
// one dispatcher share the parsed template until the last owner closes.
fn action_template() -> Result<Rc<ControlTemplate>> {
    thread_local! {
        static TEMPLATE: std::cell::RefCell<std::rc::Weak<ControlTemplate>> =
            const { std::cell::RefCell::new(std::rc::Weak::new()) };
    }
    if let Some(t) = TEMPLATE.with(|last| last.borrow().upgrade()) {
        return Ok(t);
    }
    let xaml = HSTRING::from(include_str!("Action.xaml"));
    let template = Rc::new(XamlReader::Load(&xaml)?.cast::<ControlTemplate>()?);
    TEMPLATE.with(|last| last.replace(Rc::downgrade(&template)));
    Ok(template)
}

/// The theme's shape of a text box, taken away. Its own template still owns
/// the selection, the caret and the input method.
fn field_resources() -> Result<rnkit_windows_sdk::Microsoft::UI::Xaml::ResourceDictionary> {
    XamlReader::Load(&HSTRING::from(include_str!("Field.xaml")))?.cast()
}

/// The theme adds a button that clears a focused field. Its width is the only
/// thing that the template's own states leave alone.
fn hide_clear_button(node: &DependencyObject) -> Result<bool> {
    for index in 0..VisualTreeHelper::GetChildrenCount(node)? {
        let child = VisualTreeHelper::GetChild(node, index)?;
        if let Ok(element) = child.cast::<FrameworkElement>()
            && element.Name()? == "DeleteButton"
        {
            element.SetMinWidth(0.0)?;
            element.SetWidth(0.0)?;
            return Ok(true);
        }
        if hide_clear_button(&child)? {
            return Ok(true);
        }
    }
    Ok(false)
}

struct ActionSurface {
    button: Button,
    _click: EventRevoker,
    properties: Vec<(DependencyProperty, i64)>,
}

impl ActionSurface {
    fn observe(&mut self, id: u64, notify: &Interaction) -> Result<()> {
        for (kind, prop) in [
            ButtonBase::IsPressedProperty()?,
            ButtonBase::IsPointerOverProperty()?,
            UIElement::FocusStateProperty()?,
        ]
        .into_iter()
        .enumerate()
        {
            let notify = Local::new(notify.clone());
            let callback = DependencyPropertyChangedCallback::new(move |sender, _| {
                if let Some(sender) = sender.as_ref()
                    && let Some(send) = notify.try_get()
                {
                    let button = sender.cast::<Button>()?;
                    let change = match kind {
                        0 => {
                            if button.IsPressed()? {
                                PressChange::Down
                            } else {
                                PressChange::Up
                            }
                        }
                        1 => {
                            if button.IsPointerOver()? {
                                PressChange::Enter
                            } else {
                                PressChange::Leave
                            }
                        }
                        _ => {
                            if button.FocusState()? != FocusState::Unfocused {
                                PressChange::Focus
                            } else {
                                PressChange::Blur
                            }
                        }
                    };
                    send(id, change);
                }
                Ok(())
            });
            let key = self
                .button
                .RegisterPropertyChangedCallback(&prop, &callback)?;
            self.properties.push((prop, key));
        }
        Ok(())
    }
}
impl Drop for ActionSurface {
    fn drop(&mut self) {
        for (prop, key) in &self.properties {
            let _ = self.button.UnregisterPropertyChangedCallback(prop, *key);
        }
    }
}

type Adjust = Rc<dyn Fn(u64, u16)>;

enum ValueView {
    Toggle(ToggleSwitch),
    Slider(Slider),
    Progress(ProgressBar),
    Busy(ProgressRing),
    Mark(ToggleButton),
    Select(ComboBox),
    Date(DatePicker),
    Time(TimePicker),
}

/// Every platform shows the same switch, track and knob. These resources set
/// their colors and sizes. The control's own template keeps its behavior.
const LEVEL_ON: u32 = 0xff63_6366;
fn level_resources(
    tint: u32,
) -> Result<rnkit_windows_sdk::Microsoft::UI::Xaml::ResourceDictionary> {
    let xaml = include_str!("Level.xaml").replace("$TINT", &format!("#{tint:08X}"));
    XamlReader::Load(&HSTRING::from(xaml))?.cast()
}

/// The parts of a checkbox and a radio button that show that it is on.
const TINTED: &[&str] = &[
    "CheckBoxCheckBackgroundFillChecked",
    "CheckBoxCheckBackgroundFillCheckedPointerOver",
    "CheckBoxCheckBackgroundFillCheckedPressed",
    "CheckBoxCheckBackgroundStrokeChecked",
    "CheckBoxCheckBackgroundStrokeCheckedPointerOver",
    "CheckBoxCheckBackgroundStrokeCheckedPressed",
    "RadioButtonOuterEllipseCheckedFill",
    "RadioButtonOuterEllipseCheckedFillPointerOver",
    "RadioButtonOuterEllipseCheckedFillPressed",
    "RadioButtonOuterEllipseCheckedStroke",
    "RadioButtonOuterEllipseCheckedStrokePointerOver",
    "RadioButtonOuterEllipseCheckedStrokePressed",
];
/// The box of a select, date or time picker goes away: the app draws its own.
/// The rest keeps the colors of the system until the app sets one.
fn choice_resources(
    tint: Option<u32>,
) -> Result<rnkit_windows_sdk::Microsoft::UI::Xaml::ResourceDictionary> {
    let tinted = tint.map_or_else(String::new, |tint| {
        TINTED
            .iter()
            .map(|key| format!(r##"<SolidColorBrush x:Key="{key}" Color="#{tint:08X}" />"##))
            .collect()
    });
    let xaml = include_str!("Choice.xaml").replace("$TINTED", &tinted);
    XamlReader::Load(&HSTRING::from(xaml))?.cast()
}

struct Level {
    view: ValueView,
    writing: Rc<Cell<bool>>,
    _event: Option<EventRevoker>,
}
impl Level {
    fn create(
        spec: rnkit_renderer::LevelSpec,
        id: u64,
        send: &Adjust,
    ) -> Result<(Native, FrameworkElement)> {
        use rnkit_renderer::LevelSpec;
        let writing = Rc::new(Cell::new(false));
        let (view, element, event): (_, FrameworkElement, _) = match spec {
            LevelSpec::Checkbox | LevelSpec::Radio => {
                let view: ToggleButton = if spec == LevelSpec::Radio {
                    RadioButton::new()?.cast()?
                } else {
                    CheckBox::new()?.cast()?
                };
                view.SetFontSize(17.0)?;
                view.SetMinWidth(0.0)?;
                view.SetMinHeight(0.0)?;
                let callback = Local::new((writing.clone(), send.clone()));
                let event = view.Click(move |sender, _| {
                    if let Some(c) = callback.try_get()
                        && !c.0.get()
                        && let Some(sender) = sender.as_ref()
                        && let Ok(n) = sender.cast::<ToggleButton>().and_then(|s| s.IsChecked())
                    {
                        (c.1)(id, n.into());
                    }
                })?;
                let element = view.cast()?;
                (ValueView::Mark(view), element, Some(event))
            }
            LevelSpec::Select { .. } => {
                let view = ComboBox::new()?;
                view.SetFontSize(17.0)?;
                view.SetMinWidth(0.0)?;
                view.SetMinHeight(0.0)?;
                let callback = Local::new((writing.clone(), send.clone()));
                let event = view.SelectionChanged(move |sender, _| {
                    if let Some(c) = callback.try_get()
                        && !c.0.get()
                        && let Some(sender) = sender.as_ref()
                        && let Ok(n) = sender.cast::<ComboBox>().and_then(|s| s.SelectedIndex())
                        && let Ok(n) = u16::try_from(n)
                    {
                        (c.1)(id, n);
                    }
                })?;
                let element = view.cast()?;
                (ValueView::Select(view), element, Some(event))
            }
            LevelSpec::Date => {
                let view = DatePicker::new()?;
                view.SetFontSize(17.0)?;
                view.SetMinWidth(0.0)?;
                view.SetMinHeight(0.0)?;
                view.SetMinYear(ticks(0))?;
                let callback = Local::new((writing.clone(), send.clone()));
                let event = view.DateChanged(move |_, args| {
                    if let Some(c) = callback.try_get()
                        && !c.0.get()
                        && let Some(args) = args.as_ref()
                        && let Ok(date) = args.NewDate()
                    {
                        let days = date.universal_time.div_euclid(DAY) - DAYS_1900;
                        (c.1)(id, days.clamp(0, i64::from(u16::MAX)) as u16);
                    }
                })?;
                let element = view.cast()?;
                (ValueView::Date(view), element, Some(event))
            }
            LevelSpec::Time => {
                let view = TimePicker::new()?;
                view.SetFontSize(17.0)?;
                view.SetMinWidth(0.0)?;
                view.SetMinHeight(0.0)?;
                let callback = Local::new((writing.clone(), send.clone()));
                let event = view.TimeChanged(move |_, args| {
                    if let Some(c) = callback.try_get()
                        && !c.0.get()
                        && let Some(args) = args.as_ref()
                        && let Ok(time) = args.NewTime()
                    {
                        (c.1)(id, (time.duration / MINUTE).clamp(0, 1439) as u16);
                    }
                })?;
                let element = view.cast()?;
                (ValueView::Time(view), element, Some(event))
            }
            LevelSpec::Switch => {
                let view = ToggleSwitch::new()?;
                view.SetOnContent(None)?;
                view.SetOffContent(None)?;
                view.SetMinWidth(0.0)?;
                let callback = Local::new((writing.clone(), send.clone()));
                let event = view.Toggled(move |sender, _| {
                    if let Some(c) = callback.try_get()
                        && !c.0.get()
                        && let Some(sender) = sender.as_ref()
                        && let Ok(n) = sender.cast::<ToggleSwitch>().and_then(|s| s.IsOn())
                    {
                        (c.1)(id, n.into());
                    }
                })?;
                let element = view.cast()?;
                (ValueView::Toggle(view), element, Some(event))
            }
            LevelSpec::Slider { min, max } => {
                let view = Slider::new()?;
                view.SetMaximum(max.into())?;
                view.SetMinimum(min.into())?;
                view.SetStepFrequency(1.)?;
                let callback = Local::new((writing.clone(), send.clone()));
                let event = view.ValueChanged(move |_, args| {
                    if let Some(c) = callback.try_get()
                        && !c.0.get()
                        && let Some(args) = args.as_ref()
                        && let Ok(n) = args.NewValue()
                    {
                        (c.1)(id, n.round() as u16);
                    }
                })?;
                let element = view.cast()?;
                (ValueView::Slider(view), element, Some(event))
            }
            LevelSpec::Progress { max } => {
                let view = ProgressBar::new()?;
                view.SetMaximum(max.into())?;
                let element = view.cast()?;
                (ValueView::Progress(view), element, None)
            }
            LevelSpec::Busy { .. } => {
                // The bindings that this adapter turns on have no constructor
                // for the ring, so the markup reader of WinUI makes it.
                let view: ProgressRing = XamlReader::Load(&HSTRING::from(
                    r#"<ProgressRing xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" IsIndeterminate="True" IsActive="True"/>"#,
                ))?
                .cast()?;
                let element = view.cast()?;
                (ValueView::Busy(view), element, None)
            }
        };
        element.SetResources(&match spec {
            LevelSpec::Switch | LevelSpec::Slider { .. } | LevelSpec::Progress { .. } => {
                level_resources(LEVEL_ON)?
            }
            LevelSpec::Checkbox | LevelSpec::Radio => choice_resources(Some(LEVEL_ON))?,
            _ => choice_resources(None)?,
        })?;
        if let ValueView::Busy(ring) = &view {
            ring.cast::<Control>()?
                .SetForeground(&brush(Color(0x8e, 0x8e, 0x93))?)?;
        }
        Ok((
            Native::Level(Box::new(Self {
                view,
                writing,
                _event: event,
            })),
            element,
        ))
    }
    fn set(&self, n: u16) -> Result<()> {
        self.writing.set(true);
        let result = match &self.view {
            ValueView::Toggle(v) => v.SetIsOn(n != 0),
            ValueView::Slider(v) => v.SetValue2(n.into()),
            ValueView::Progress(v) => v.SetValue2(n.into()),
            ValueView::Busy(_) => Ok(()),
            ValueView::Mark(v) => v.SetIsChecked(Some(n != 0)),
            ValueView::Select(v) => v.SetSelectedIndex(n.into()),
            ValueView::Date(v) => v.SetDate(ticks(n)),
            ValueView::Time(v) => v.SetTime(windows_time::TimeSpan {
                duration: i64::from(n) * MINUTE,
            }),
        };
        self.writing.set(false);
        result
    }
    fn tinted(
        &self,
        tint: u32,
    ) -> Result<rnkit_windows_sdk::Microsoft::UI::Xaml::ResourceDictionary> {
        match &self.view {
            ValueView::Toggle(_) | ValueView::Slider(_) | ValueView::Progress(_) => {
                level_resources(tint)
            }
            ValueView::Busy(ring) => {
                let [_, red, green, blue] = tint.to_be_bytes();
                ring.cast::<Control>()?
                    .SetForeground(&brush(Color(red, green, blue))?)?;
                rnkit_windows_sdk::Microsoft::UI::Xaml::ResourceDictionary::new()
            }
            _ => choice_resources(Some(tint)),
        }
    }
    /// A checkbox shows its label, and a select takes its items from it.
    fn label(&self, element: &FrameworkElement, label: &str) -> Result<()> {
        let mut name = label;
        match &self.view {
            ValueView::Mark(v) => {
                return v.SetContent(&PropertyValue::CreateString(&HSTRING::from(label))?);
            }
            ValueView::Select(v) => {
                let mut parts = label.split(rnkit_renderer::ITEM_SEPARATOR);
                name = parts.next().unwrap_or_default();
                let now = v.SelectedIndex()?;
                let items = v.Items()?;
                self.writing.set(true);
                let filled = (|| {
                    items.Clear()?;
                    for item in parts {
                        items.Append(&PropertyValue::CreateString(&HSTRING::from(item))?)?;
                    }
                    v.SetSelectedIndex(now)
                })();
                self.writing.set(false);
                filled?;
            }
            _ => {}
        }
        AutomationProperties::SetName(element, &HSTRING::from(name))
    }
}

// Windows counts 100-nanosecond ticks from the year 1601.
const MINUTE: i64 = 60 * 10_000_000;
const DAY: i64 = 24 * 60 * MINUTE;
const DAYS_1900: i64 = 134_774 + rnkit_renderer::FIRST_DAY;
/// Noon, so that a time zone cannot move the day.
fn ticks(day: u16) -> windows_time::DateTime {
    windows_time::DateTime {
        universal_time: (i64::from(day) + DAYS_1900) * DAY + DAY / 2,
    }
}

enum Native {
    Presentation(Box<crate::dialogs::Page>),
    Level(Box<Level>),
    Action(Box<ActionSurface>),
    Scroll {
        view: ScrollViewer,
        horizontal: bool,
        pending: Rc<Cell<Option<rnkit_renderer::ScrollTarget>>>,
        _loaded: EventRevoker,
        _changed: Option<EventRevoker>,
    },
    Stack(StackPanel, Axis, Position),
    Weighted(Grid, Axis, Position),
    Overlay(Grid),
    // Keep a direct control reference for native hooks even when an outer
    // grid handles the extra height and participates in parent layout.
    Text(TextBlock, Option<FrameworkElement>),
    Field {
        view: Control,
        words: Words,
        _events: Vec<EventRevoker>,
        marked: Rc<Cell<bool>>,
        submit: Option<EventRevoker>,
    },
    Styled(Box<ActionSurface>),
    Button {
        button: Button,
        /// Takes the handler away when the button is removed.
        _click: EventRevoker,
    },
    #[cfg(feature = "canvas")]
    Canvas(Box<crate::canvas::Binding>),
    Image(crate::image::Binding),
    List {
        _mount: rnkit_list::Mount,
    },
    Other {
        _mount: NativeMount,
    },
}

/// One view of the kit and the element that shows it.
struct Entry {
    native: Native,
    element: FrameworkElement,
    parent: u64,
}

impl Entry {
    fn control_view(&self) -> &FrameworkElement {
        match &self.native {
            Native::Text(_, Some(view)) => view,
            _ => &self.element,
        }
    }
}

// Keep the WinUI template, default pane length, keyboard handling, light
// dismissal and animation. Applications supply the pane and content views.
struct Sidebar {
    split: SplitView,
    open: Rc<Cell<bool>>,
    pane: Option<u64>,
    _closed: EventRevoker,
}

impl Sidebar {
    fn new(grid: &Grid, id: u64, notify: Rc<dyn Fn(u64)>, width: Option<u16>) -> Result<Self> {
        let split = SplitView::new()?;
        if let Some(width) = width {
            split.SetOpenPaneLength(width.into())?;
        }
        let open = Rc::new(Cell::new(false));
        let callback = Local::new((open.clone(), notify));
        let closed = split.PaneClosed(move |sender, _| {
            if let Some(pair) = callback.try_get()
                && sender.as_ref().is_some_and(|s| s.IsPaneOpen() == Ok(false))
                && pair.0.replace(false)
            {
                (pair.1)(id)
            }
        })?;
        grid.Children()?.Append(&split)?;
        Ok(Self {
            split,
            open,
            pane: None,
            _closed: closed,
        })
    }

    fn set(&self, open: bool) -> Result<()> {
        self.open.set(open);
        if self.split.IsPaneOpen()? != open {
            self.split.SetIsPaneOpen(open)?;
        }
        Ok(())
    }
}

/// The controls of one window. Lives on the thread of that window.
pub struct Views {
    root: Panel,
    outside: Option<crate::outside::OutsideTap>,
    controls: HashMap<u64, Entry>,
    dialogs: Option<Box<crate::dialogs::Dialogs>>,
    action_template: Option<Rc<ControlTemplate>>,
    pressed: Rc<dyn Fn(u64)>,
    adjust: Adjust,
    interaction: Interaction,
    pointer: crate::pointer::Input,
    drawers: HashMap<u64, Sidebar>,
    pointers: HashMap<u64, Vec<EventRevoker>>,
    motions: HashMap<u64, crate::motion::Surface>,
    timers: HashMap<u64, crate::pointer::Timer>,
    pages: HashMap<u64, EventRevoker>,
    swap: Option<crate::swap::Swap>,
    playing: Option<crate::swap::Playing>,
    scrolled: Rc<dyn Fn(u64, u32, u32)>,
    edited: Rc<dyn Fn(u64, Edit)>,
}

impl Views {
    /// `pressed` receives the id of a pressed button.
    pub fn new(root: &Panel, pressed: impl Fn(u64) + 'static) -> Self {
        Self {
            root: root.clone(),
            outside: None,
            controls: HashMap::new(),
            dialogs: None,
            action_template: None,
            pressed: Rc::new(pressed),
            adjust: Rc::new(|_, _| {}),
            interaction: Rc::new(|_, _| {}),
            drawers: HashMap::new(),
            pointers: HashMap::new(),
            motions: HashMap::new(),
            timers: HashMap::new(),
            pages: HashMap::new(),
            swap: None,
            playing: None,
            pointer: Rc::new(|_, _| {}),
            scrolled: Rc::new(|_, _, _| {}),
            edited: Rc::new(|_, _| {}),
        }
    }

    /// Install before applying the first create commands.
    pub fn on_edit(mut self, edited: impl Fn(u64, Edit) + 'static) -> Self {
        self.edited = Rc::new(edited);
        self
    }

    pub fn on_adjust(mut self, f: impl Fn(u64, u16) + 'static) -> Self {
        self.adjust = Rc::new(f);
        self
    }
    pub fn on_interaction(mut self, handler: impl Fn(u64, PressChange) + 'static) -> Self {
        self.interaction = Rc::new(handler);
        self
    }
    pub fn on_pointer(
        mut self,
        handler: impl Fn(u64, rnkit_platform::PointerBatch) + 'static,
    ) -> Self {
        self.pointer = Rc::new(handler);
        self
    }
    pub fn on_scroll(mut self, handler: impl Fn(u64, u32, u32) + 'static) -> Self {
        self.scrolled = Rc::new(handler);
        self
    }
    /// Applies the commands in order, up to the first one that Windows refuses.
    pub fn apply(&mut self, commands: &[Command]) -> Result<()> {
        for command in commands {
            match command {
                Command::Create(id, parent, kind, layout) => {
                    self.create(*id, *parent, kind, *layout)?;
                }
                Command::Configure(id, hook) if hook.get::<rnkit_layout::BoundSize>().is_some() => {
                    let size = hook.get::<rnkit_layout::BoundSize>().unwrap();
                    let entry = self.control(*id);
                    // Image creation reserves its initial thumbnail dimensions.
                    // They must not prevent the same image from shrinking.
                    if matches!(entry.native, Native::Image(_)) {
                        entry.element.SetMinWidth(0.0)?;
                        if size.height.is_some() {
                            entry.element.SetMinHeight(0.0)?;
                        }
                    }
                    entry.element.SetWidth(size.width.into())?;
                    if let Some(height) = size.height {
                        entry.element.SetHeight(height.into())?;
                    }
                }
                Command::Configure(id, hook)
                    if hook.get::<rnkit_platform::DrawerInput>().is_some() =>
                {
                    if let Some(&rnkit_platform::DrawerInput::Sidebar { open, width }) =
                        hook.get::<rnkit_platform::DrawerInput>()
                    {
                        let Native::Overlay(grid) = &self.controls[id].native else {
                            unreachable!()
                        };
                        if let std::collections::hash_map::Entry::Vacant(slot) =
                            self.drawers.entry(*id)
                        {
                            slot.insert(Sidebar::new(grid, *id, self.pressed.clone(), width)?);
                        }
                        self.drawers[id].set(open)?;
                    }
                }
                Command::Configure(id, hook)
                    if hook.get::<rnkit_renderer::MotionProbe>().is_some() =>
                {
                    let element = &self.controls[id].element;
                    let probe = *hook.get::<rnkit_renderer::MotionProbe>().unwrap();
                    self.motions
                        .get_mut(id)
                        .expect("initial motion")
                        .bind(element, probe);
                }
                Command::Configure(id, hook) if hook.get::<rnkit_renderer::Motion>().is_some() => {
                    let element = &self.controls[id].element;
                    self.motions
                        .entry(*id)
                        .or_default()
                        .apply(element, *hook.get::<rnkit_renderer::Motion>().unwrap())?;
                }
                Command::Configure(id, hook)
                    if hook.get::<rnkit_renderer::PageSwitch>().is_some() =>
                {
                    // A faster change ends the one before it.
                    self.playing = None;
                    let switch = hook.get::<rnkit_renderer::PageSwitch>().unwrap();
                    self.swap = Some(crate::swap::Swap::new(*id, *switch));
                }
                Command::Configure(id, hook)
                    if hook.get::<rnkit_renderer::PageState>().is_some() =>
                {
                    self.page(*id, hook.get::<rnkit_renderer::PageState>().unwrap())?;
                }
                Command::Configure(id, hook)
                    if hook.get::<rnkit_platform::PointerTarget>().is_some() =>
                {
                    let target = hook.get::<rnkit_platform::PointerTarget>().unwrap();
                    let events = crate::pointer::bind(
                        &self.control(*id).element,
                        *id,
                        &self.pointer,
                        target.capture,
                    )?;
                    self.pointers.insert(*id, events);
                }
                Command::Configure(id, hook)
                    if hook.get::<rnkit_platform::GestureTimer>().is_some() =>
                {
                    let t = hook.get::<rnkit_platform::GestureTimer>().unwrap();
                    let timer = crate::pointer::Timer::schedule(*id, &self.pointer, *t)?;
                    self.timers.insert(*id, timer);
                }
                #[cfg(feature = "canvas")]
                Command::Configure(id, hook) if hook.get::<rnkit_canvas::Scene>().is_some() => {
                    let Native::Canvas(binding) =
                        &mut self.controls.get_mut(id).expect("canvas").native
                    else {
                        unreachable!()
                    };
                    binding.set(hook.get::<rnkit_canvas::Scene>().unwrap())?;
                }
                Command::Configure(id, hook) if hook.get::<rnkit_image::Source>().is_some() => {
                    let entry = self.controls.get_mut(id).expect("image control");
                    let Native::Image(binding) = &mut entry.native else {
                        unreachable!()
                    };
                    binding.set(
                        &entry.element,
                        &self.root,
                        hook.get::<rnkit_image::Source>().unwrap(),
                    );
                }
                Command::Configure(id, hook) => {
                    let configure = hook.get::<Configure>();
                    let configure = configure.expect("a closure over a WinUI control");
                    (configure.0)(self.control(*id).control_view())?;
                }
                Command::Show(id) => {
                    if self.dialogs.is_none() {
                        self.dialogs = Some(Box::new(crate::dialogs::Dialogs::new(
                            &self.root,
                            self.pressed.clone(),
                        )?));
                    }
                    let Native::Presentation(page) = &self.controls[id].native else {
                        unreachable!()
                    };
                    self.dialogs.as_mut().unwrap().push(page)?;
                }
                Command::Scroll(id, target) => {
                    let Native::Scroll {
                        view,
                        horizontal,
                        pending,
                        ..
                    } = &self.control(*id).native
                    else {
                        unreachable!()
                    };
                    if view.IsLoaded()? {
                        jump(view, *horizontal, *target)?;
                    } else {
                        pending.set(Some(*target));
                    }
                }
                Command::Translate(id, point) => {
                    let element = &self.control(*id).element;
                    let rtl = element.FlowDirection()?
                        == rnkit_windows_sdk::Microsoft::UI::Xaml::FlowDirection::RightToLeft;
                    element.SetTranslation(windows_numerics::Vector3 {
                        x: if rtl { -point.x() } else { point.x() },
                        y: point.y(),
                        z: element.Translation()?.z,
                    })?;
                }
                Command::Paint(id, paint) => self.paint(*id, *paint)?,
                Command::Accessibility(id, info) => {
                    use rnkit_windows_sdk::Microsoft::UI::Xaml::Automation::Peers::AutomationHeadingLevel;
                    let entry = self.control(*id);
                    let element = entry.control_view();
                    if let Some(label) = &info.label {
                        AutomationProperties::SetName(element, &HSTRING::from(label.as_str()))?;
                    }
                    if let Some(hint) = &info.hint {
                        AutomationProperties::SetHelpText(element, &HSTRING::from(hint.as_str()))?;
                    }
                    if let Some(key) = &info.identifier {
                        if let Native::Text(text, Some(_)) = &entry.native {
                            // Without a background WinUI reports just the union of
                            // the children, shrinking a 32-unit label to its glyphs.
                            // Keep the requested bounds and a live accessible name.
                            let frame: Grid = entry.element.cast()?;
                            if frame.Background().is_err() {
                                frame.SetBackground(&SolidColorBrush::CreateInstanceWithColor(
                                    Argb::default(),
                                )?)?;
                            }
                            AutomationProperties::SetLabeledBy(&entry.element, text)?;
                        }
                        AutomationProperties::SetAutomationId(
                            &entry.element,
                            &HSTRING::from(key.as_str()),
                        )?;
                    }
                    if info.heading > 0 {
                        AutomationProperties::SetHeadingLevel(
                            element,
                            AutomationHeadingLevel(i32::from(info.heading)),
                        )?;
                    }
                }
                Command::Content(id, settings) => {
                    use decoration::adjust_padding;
                    let p = settings.padding;
                    let padding = Thickness {
                        Left: p.start.into(),
                        Top: p.top.into(),
                        Right: p.end.into(),
                        Bottom: p.bottom.into(),
                    };
                    match &mut self.controls.get_mut(id).expect("container").native {
                        Native::Stack(panel, _, align) => {
                            panel.SetPadding(adjust_padding(
                                padding,
                                -panel.BorderThickness()?.Left,
                            ))?;
                            panel.SetSpacing(settings.gap.into())?;
                            *align = settings.align;
                        }
                        Native::Weighted(grid, axis, align) => {
                            grid.SetPadding(adjust_padding(
                                padding,
                                -grid.BorderThickness()?.Left,
                            ))?;
                            match axis {
                                Axis::Horizontal => grid.SetColumnSpacing(settings.gap.into())?,
                                Axis::Vertical => grid.SetRowSpacing(settings.gap.into())?,
                            }
                            *align = settings.align;
                        }
                        Native::Overlay(grid) => {
                            grid.SetPadding(adjust_padding(
                                padding,
                                -grid.BorderThickness()?.Left,
                            ))?;
                        }
                        Native::Button { button, .. } => button.SetPadding(padding)?,
                        Native::Styled(action) => action.button.SetPadding(padding)?,
                        _ => unreachable!("container settings"),
                    }
                }
                Command::Decoration(id, layers) => decoration::apply(self.control(*id), *layers)?,
                Command::Typography(id, style) => {
                    use rnkit_renderer::TextAlign;
                    use rnkit_windows_sdk::{
                        Microsoft::UI::Xaml::{TextTrimming, TextWrapping},
                        Windows::UI::Text::FontWeight,
                    };
                    if let Native::Field { view, .. } = &self.control(*id).native {
                        view.SetFontSize(f64::from(style.size.max(1)))?;
                        view.SetFontWeight(FontWeight {
                            Weight: style.weight as u16,
                        })?;
                        continue;
                    }
                    let Native::Text(text, inner) = &self.control(*id).native else {
                        unreachable!()
                    };
                    if let Some(label) = inner {
                        label.SetVerticalAlignment(match style.vertical {
                            Position::Start => VerticalAlignment::Top,
                            Position::Center => VerticalAlignment::Center,
                            Position::End => VerticalAlignment::Bottom,
                        })?;
                    }
                    text.SetFontSize(f64::from(style.size.max(1)))?;
                    text.SetFontWeight(FontWeight {
                        Weight: style.weight as u16,
                    })?;
                    text.SetTextAlignment(match style.alignment {
                        TextAlign::Start => TextAlignment::Start,
                        TextAlign::Center => TextAlignment::Center,
                        TextAlign::End => TextAlignment::End,
                    })?;
                    text.SetMaxLines(i32::from(style.most_lines()))?;
                    text.SetTextWrapping(if style.most_lines() == 1 {
                        TextWrapping::NoWrap
                    } else {
                        TextWrapping::Wrap
                    })?;
                    text.SetTextTrimming(if style.truncate && style.most_lines() > 0 {
                        TextTrimming::CharacterEllipsis
                    } else {
                        TextTrimming::Clip
                    })?;
                }
                // A pull to load again is a gesture of phones.
                Command::Refreshing(..) => {}
                Command::Around(id, ask) => around(self.control(*id).element.clone(), *ask)?,
                Command::Font(id, font) => {
                    use rnkit_windows_sdk::{
                        Microsoft::UI::Xaml::{LineStackingStrategy, Media::FontFamily},
                        Windows::UI::Text::TextDecorations,
                    };
                    if let Native::Field { view, .. } = &self.control(*id).native
                        && let Some(family) = &font.family
                    {
                        let source =
                            HSTRING::from(crate::fonts::source(family, view.FontWeight()?.Weight));
                        view.SetFontFamily(&FontFamily::CreateInstanceWithName(&source)?)?;
                    }
                    if let Native::Text(text, _) = &self.control(*id).native {
                        match &font.family {
                            Some(family) => {
                                let weight = text.FontWeight()?.Weight;
                                let source = HSTRING::from(crate::fonts::source(family, weight));
                                text.SetFontFamily(&FontFamily::CreateInstanceWithName(&source)?)?;
                            }
                            None => text.ClearValue(&TextBlock::FontFamilyProperty()?)?,
                        }
                        if font.line_height > 0 {
                            text.SetLineStackingStrategy(LineStackingStrategy::BlockLineHeight)?;
                        }
                        text.SetLineHeight(f64::from(font.line_height))?;
                        // WinUI counts the space in thousandths of the font size.
                        let size = text.FontSize()?.max(1.0);
                        let space = f64::from(font.letter_spacing) / 100.0 / size * 1000.0;
                        text.SetCharacterSpacing(space.round() as i32)?;
                        // The numbers of WinUI are the same: 1 under and 2 through.
                        text.SetTextDecorations(TextDecorations(font.lines().into()))?;
                    }
                }
                Command::Field(id, command) => {
                    use rnkit_renderer::FieldCommand;
                    let Native::Field {
                        view,
                        words,
                        marked,
                        submit,
                        ..
                    } = &mut self.controls.get_mut(id).expect("field").native
                    else {
                        unreachable!()
                    };
                    if *command == FieldCommand::EnableSubmit {
                        use rnkit_windows_sdk::Windows::System::VirtualKey;
                        let action = Local::new((marked.clone(), self.pressed.clone()));
                        let id = *id;
                        *submit = Some(view.KeyDown(move |_, args| {
                            if let Some(args) = args.as_ref()
                                && !args.Handled().unwrap_or(true)
                                && matches!(args.Key(), Ok(VirtualKey::Enter))
                                && let Some(action) = action.try_get()
                                && !action.0.get()
                            {
                                let _ = args.SetHandled(true);
                                if !args.KeyStatus().is_ok_and(|k| k.WasKeyDown) {
                                    (action.1)(id);
                                }
                            }
                        })?);
                    } else if *command == FieldCommand::Tell {
                        use rnkit_windows_sdk::Microsoft::UI::Dispatching::DispatcherQueueHandler;
                        // The runtime is still busy with this change.
                        let ask = Local::new((words.clone(), self.edited.clone()));
                        let id = *id;
                        let tell = DispatcherQueueHandler::new(move || {
                            if let Some(ask) = ask.try_get() {
                                (ask.1)(id, ask.0.selected()?);
                            }
                            Ok(())
                        });
                        view.DispatcherQueue()?.TryEnqueue(&tell)?;
                    } else if let FieldCommand::Select(from, to) = *command {
                        words.select(from, to)?;
                    } else if *command == FieldCommand::Blur {
                        if view.FocusState()? != FocusState::Unfocused {
                            crate::outside::blur(&self.root)?;
                        }
                    } else if view.Focus(FocusState::Programmatic)?
                        && *command == FieldCommand::SelectAll
                    {
                        words.select_all()?;
                    }
                }
                Command::Level(id, n) => {
                    let Native::Level(level) = &self.control(*id).native else {
                        unreachable!()
                    };
                    level.set(*n)?;
                }
                Command::Text(id, value) => {
                    let value = HSTRING::from(&**value);
                    match &self.control(*id).native {
                        Native::Presentation(page) => {
                            page.title.replace(value);
                        }
                        Native::Level(level) => {
                            level.label(&self.control(*id).element, &value.to_string_lossy())?
                        }
                        Native::Action(action) => {
                            AutomationProperties::SetName(&action.button, &value)?
                        }
                        Native::Styled(action) => action
                            .button
                            .SetContent(&PropertyValue::CreateString(&value)?)?,
                        Native::Button { button, .. } => {
                            button.SetContent(&PropertyValue::CreateString(&value)?)?;
                        }
                        Native::Text(text, _) => text.SetText(&value)?,
                        Native::Field { words, .. } => words.write(&value)?,
                        #[cfg(feature = "canvas")]
                        Native::Canvas(_) => unreachable!("text on a canvas"),
                        Native::Scroll { .. }
                        | Native::Stack(..)
                        | Native::Weighted(..)
                        | Native::Overlay(_)
                        | Native::Image(_)
                        | Native::Other { .. }
                        | Native::List { .. } => {
                            panic!("text on a view without text")
                        }
                    }
                }
                Command::Enabled(id, enabled) => {
                    let control: Control = self.control(*id).element.cast()?;
                    control.SetIsEnabled(*enabled)?;
                }
                Command::Remove(id) => self.remove(*id)?,
            }
        }
        Ok(())
    }

    /// The control behind an id, for calls that the kit has no command for.
    pub fn view(&self, id: u64) -> Option<&FrameworkElement> {
        self.controls.get(&id).map(Entry::control_view)
    }

    /// Lets go of every control and empties the root. The logical state
    /// stays in Rust.
    pub fn clear(&mut self) -> Result<()> {
        // The handlers of the buttons go with their controls.
        self.pages.clear();
        self.pointers.clear();
        self.timers.clear();
        self.dialogs.take();
        self.controls.clear();
        self.root.Children()?.Clear()
    }

    fn page(&mut self, id: u64, state: &rnkit_renderer::PageState) -> Result<()> {
        use rnkit_windows_sdk::{Microsoft::UI::Xaml::Visibility, Windows::System::VirtualKey};
        self.pages.remove(&id);
        let element = self.control(id).element.clone();
        let swap = self
            .swap
            .as_mut()
            .filter(|swap| swap.deck == state.container.generation());
        // An app's own transition still shows the old page while it leaves.
        let leaving = !state.visible
            && swap.is_some_and(|swap| swap.leave(id, state.tab_index, element.clone()));
        if !leaving {
            element.SetVisibility(if state.visible {
                Visibility::Visible
            } else {
                Visibility::Collapsed
            })?;
        }
        if state.visible
            && let Some(swap) = self
                .swap
                .take_if(|swap| swap.deck == state.container.generation())
        {
            let Native::Overlay(deck) = &self.control(swap.deck).native else {
                unreachable!("page container")
            };
            self.playing = Some(swap.play(deck, &element, state.tab_index)?);
        }
        if !state.title.is_empty() {
            AutomationProperties::SetName(&element, &HSTRING::from(state.title.as_ref()))?;
        }
        if state.system_back {
            let region = if let Some(layer) = state.presentation {
                self.control(layer.generation()).element.clone()
            } else {
                self.root.cast::<FrameworkElement>()?
            };
            let action = Local::new(self.pressed.clone());
            let allowed = state.dismissible;
            let revoker = region.KeyDown(move |_, args| {
                if let Some(args) = args.as_ref()
                    && !args.Handled().unwrap_or(true)
                    && let Ok(VirtualKey::Escape | VirtualKey::GoBack | VirtualKey::GamepadB) =
                        args.Key()
                    && let Some(send) = action.try_get()
                {
                    let _ = args.SetHandled(true);
                    if allowed && !args.KeyStatus().is_ok_and(|k| k.WasKeyDown) {
                        send(id);
                    }
                }
            })?;
            self.pages.insert(id, revoker);
        }
        Ok(())
    }
    fn control(&self, id: u64) -> &Entry {
        self.controls.get(&id).expect("missing view")
    }

    fn create(&mut self, id: u64, parent: u64, kind: &Kind, layout: Layout) -> Result<()> {
        assert!(!self.controls.contains_key(&id), "view {id} exists");
        // Only the main axis of a weighted track provides a viewport.
        // Setting an explicit fallback length there defeats Grid's stretch.
        let grow = if layout.grow > 0 {
            self.controls
                .get(&parent)
                .and_then(|entry| match &entry.native {
                    Native::Weighted(_, axis, _) => Some(*axis),
                    _ => None,
                })
        } else {
            None
        };
        let padding = || {
            let inset = f64::from(layout.padding);
            Thickness {
                Left: inset,
                Top: inset,
                Right: inset,
                Bottom: inset,
            }
        };
        let (native, element): (Native, FrameworkElement) = match kind {
            Kind::Presentation(spec) => {
                let grid = Grid::new()?;
                let element = grid.cast()?;
                let page = crate::dialogs::Page {
                    _outside: Rc::new(crate::outside::OutsideTap::watch(&grid.cast()?)?),
                    grid,
                    title: Default::default(),
                    dismissible: spec.dismissible,
                    id,
                };
                self.controls.insert(
                    id,
                    Entry {
                        parent,
                        element,
                        native: Native::Presentation(Box::new(page)),
                    },
                );
                return Ok(());
            }
            Kind::Level(spec) => Level::create(*spec, id, &self.adjust)?,
            Kind::Scroll(spec) => {
                let view = ScrollViewer::new()?;
                let horizontal = spec.axis == Axis::Horizontal;
                view.SetIsHorizontalScrollChainingEnabled(spec.windows.chaining)?;
                view.SetIsVerticalScrollChainingEnabled(spec.windows.chaining)?;
                let bar = if spec.indicators {
                    ScrollBarVisibility::Auto
                } else {
                    ScrollBarVisibility::Hidden
                };
                view.SetHorizontalScrollMode(if horizontal {
                    ScrollMode::Enabled
                } else {
                    ScrollMode::Disabled
                })?;
                view.SetVerticalScrollMode(if horizontal {
                    ScrollMode::Disabled
                } else {
                    ScrollMode::Enabled
                })?;
                view.SetHorizontalScrollBarVisibility(if horizontal {
                    bar
                } else {
                    ScrollBarVisibility::Disabled
                })?;
                view.SetVerticalScrollBarVisibility(if horizontal {
                    ScrollBarVisibility::Disabled
                } else {
                    bar
                })?;
                view.SetHorizontalContentAlignment(HorizontalAlignment::Left)?;
                view.SetVerticalContentAlignment(VerticalAlignment::Top)?;
                if !layout.fill_width && grow != Some(Axis::Horizontal) {
                    view.SetWidth(layout.min_width.into())?;
                }
                if !layout.fill_height && grow != Some(Axis::Vertical) {
                    view.SetHeight(layout.min_height.into())?;
                }
                let pending = Rc::new(Cell::new(None));
                let queued = Local::new(pending.clone());
                let loaded = view.Loaded(move |sender, _| {
                    if let Some(q) = queued.try_get()
                        && let Some(target) = q.take()
                        && let Some(sender) = sender.as_ref()
                        && let Ok(scroll) = sender.cast::<ScrollViewer>()
                    {
                        let _ = jump(&scroll, horizontal, target);
                    }
                })?;
                let changed = if spec.observe {
                    let notify = Local::new(self.scrolled.clone());
                    Some(view.ViewChanged(move |sender, _| {
                        if let Some(notify) = notify.try_get()
                            && let Some(sender) = sender.as_ref()
                            && let Ok(v) = sender.cast::<ScrollViewer>()
                        {
                            let (pos, max) = if horizontal {
                                (v.HorizontalOffset(), v.ScrollableWidth())
                            } else {
                                (v.VerticalOffset(), v.ScrollableHeight())
                            };
                            if let (Ok(pos), Ok(max)) = (pos, max) {
                                notify(id, pos.round() as u32, max.round() as u32);
                            }
                        }
                    })?)
                } else {
                    None
                };
                let element = view.cast()?;
                (
                    Native::Scroll {
                        view,
                        horizontal,
                        pending,
                        _loaded: loaded,
                        _changed: changed,
                    },
                    element,
                )
            }
            Kind::Overlay => {
                let grid = Grid::new()?;
                grid.SetPadding(padding())?;
                let element = if let Some((w, h)) = layout.fit {
                    use rnkit_windows_sdk::Microsoft::UI::Xaml::{
                        Controls::Viewbox, Media::Stretch,
                    };
                    grid.SetWidth(w.into())?;
                    grid.SetHeight(h.into())?;
                    let viewport = Viewbox::new()?;
                    viewport.SetStretch(Stretch::Uniform)?;
                    viewport.SetChild(&grid)?;
                    viewport.cast()?
                } else {
                    grid.cast()?
                };
                (Native::Overlay(grid), element)
            }
            Kind::Stack(axis) if layout.weighted => {
                let grid = Grid::new()?;
                grid.SetPadding(padding())?;
                match axis {
                    Axis::Horizontal => grid.SetColumnSpacing(layout.gap.into())?,
                    Axis::Vertical => grid.SetRowSpacing(layout.gap.into())?,
                }
                let element = grid.cast()?;
                (Native::Weighted(grid, *axis, Position::Center), element)
            }
            Kind::Stack(axis) => {
                let stack = StackPanel::new()?;
                stack.SetOrientation(if *axis == Axis::Vertical {
                    Orientation::Vertical
                } else {
                    Orientation::Horizontal
                })?;
                stack.SetSpacing(layout.gap.into())?;
                stack.SetPadding(padding())?;
                let element = stack.cast()?;
                (Native::Stack(stack, *axis, Position::Center), element)
            }
            Kind::Text => {
                let text = TextBlock::new()?;
                text.SetFontSize(17.0)?;
                text.SetTextAlignment(TextAlignment::Center)?;
                text.SetTextWrapping(rnkit_windows_sdk::Microsoft::UI::Xaml::TextWrapping::Wrap)?;
                let element: FrameworkElement = text.cast()?;
                if layout.min_height > 0 || layout.grow > 0 || layout.fill_height {
                    // WinUI TextBlock has no VerticalContentAlignment. Let a
                    // native grid position the measured block without changing
                    // line height, text wrapping or font scaling.
                    let frame = Grid::new()?;
                    element.SetVerticalAlignment(VerticalAlignment::Center)?;
                    frame.Children()?.Append(&text)?;
                    (Native::Text(text, Some(element)), frame.cast()?)
                } else {
                    (Native::Text(text, None), element)
                }
            }
            Kind::TextField(hint) | Kind::TextArea(hint) | Kind::SecretField(hint) => {
                if self.outside.is_none() {
                    self.outside = Some(crate::outside::OutsideTap::watch(&self.root)?);
                }
                let secret = matches!(kind, Kind::SecretField(_));
                let words = if secret {
                    Words::secret(hint)?
                } else {
                    Words::Open(TextBox::new()?)
                };
                let view = words.control()?;
                view.cast::<FrameworkElement>()?
                    .SetResources(&field_resources()?)?;
                view.SetFontSize(17.0)?;
                view.SetPadding(Thickness::default())?;
                view.SetBorderThickness(Thickness::default())?;
                view.SetMinWidth(0.0)?;
                view.SetMinHeight(0.0)?;
                view.SetVerticalContentAlignment(if matches!(kind, Kind::TextArea(_)) {
                    VerticalAlignment::Top
                } else {
                    VerticalAlignment::Center
                })?;
                let marked = Rc::new(Cell::new(false));
                // The words as they are now, once no letter is put together.
                let report = || {
                    let input = Local::new((words.clone(), marked.clone(), self.edited.clone()));
                    move || {
                        if let Some(input) = input.try_get()
                            && !input.1.get()
                            && let Ok(value) = input.0.text()
                        {
                            (input.2)(id, Edit::Commit(value));
                        }
                    }
                };
                let mut events = vec![view.Loaded(|sender, _| {
                    if let Some(sender) = sender.as_ref()
                        && let Ok(node) = sender.cast::<DependencyObject>()
                    {
                        let _ = hide_clear_button(&node);
                    }
                })?];
                match &words {
                    Words::Open(view) => {
                        view.SetPlaceholderText(&HSTRING::from(hint.as_ref()))?;
                        if matches!(kind, Kind::TextArea(_)) {
                            use rnkit_windows_sdk::Microsoft::UI::Xaml::TextWrapping;
                            view.SetAcceptsReturn(true)?;
                            view.SetTextWrapping(TextWrapping::Wrap)?;
                        }
                        let start = Local::new((marked.clone(), self.edited.clone()));
                        events.push(view.TextCompositionStarted(move |_, _| {
                            if let Some(editor) = start.try_get() {
                                editor.0.set(true);
                                (editor.1)(id, Edit::Composing);
                            }
                        })?);
                        let (finish, tell) = (Local::new(marked.clone()), report());
                        events.push(view.TextCompositionEnded(move |_, _| {
                            if let Some(marked) = finish.try_get() {
                                marked.set(false);
                                tell();
                            }
                        })?);
                        let tell = report();
                        events.push(view.TextChanged(move |_, _| tell())?);
                    }
                    Words::Secret(view) => {
                        let tell = report();
                        events.push(view.PasswordChanged(move |_, _| tell())?);
                    }
                }
                let element = view.cast()?;
                (
                    Native::Field {
                        view,
                        words,
                        _events: events,
                        marked,
                        submit: None,
                    },
                    element,
                )
            }
            Kind::Button | Kind::StyledButton { .. } | Kind::Pressable { .. } => {
                let button = Button::new()?;
                if self.action_template.is_none() {
                    self.action_template = Some(action_template()?);
                }
                button.SetTemplate(self.action_template.as_deref().expect("template assigned"))?;
                button.SetUseSystemFocusVisuals(true)?;
                button.SetBorderThickness(Thickness::default())?;
                button.SetPadding(Thickness::default())?;
                button.SetFontSize(17.0)?;
                if !matches!(kind, Kind::Pressable { .. }) {
                    button.SetBackground(&SolidColorBrush::CreateInstanceWithColor(
                        Argb::default(),
                    )?)?;
                }
                let pressed = Local::new(self.pressed.clone());
                let click = button.Click(move |sender, _| {
                    if let Some(pressed) = pressed.try_get() {
                        let control = sender.as_ref().and_then(|sender| sender.cast().ok());
                        let _anchor = crate::device::Anchor::new(control);
                        pressed(id);
                    }
                })?;
                let element = button.cast()?;
                let native = if let Kind::Pressable { observe } = kind {
                    button.SetHorizontalContentAlignment(HorizontalAlignment::Center)?;
                    button.SetVerticalContentAlignment(VerticalAlignment::Center)?;
                    button.SetBackground(&SolidColorBrush::CreateInstanceWithColor(
                        Argb::default(),
                    )?)?;
                    let mut action = Box::new(ActionSurface {
                        button,
                        _click: click,
                        properties: Vec::new(),
                    });
                    if *observe {
                        action.observe(id, &self.interaction)?;
                    }
                    Native::Action(action)
                } else if let Kind::StyledButton { observe } = kind {
                    let mut action = Box::new(ActionSurface {
                        button,
                        _click: click,
                        properties: Vec::new(),
                    });
                    if *observe {
                        action.observe(id, &self.interaction)?;
                    }
                    Native::Styled(action)
                } else {
                    Native::Button {
                        button,
                        _click: click,
                    }
                };
                (native, element)
            }
            #[cfg(feature = "canvas")]
            Kind::Native(create) if create.get::<rnkit_canvas::Surface>().is_some() => {
                let (binding, element) = crate::canvas::Binding::new(
                    create.get::<rnkit_canvas::Surface>().unwrap(),
                    id,
                    &self.pointer,
                )?;
                (Native::Canvas(Box::new(binding)), element)
            }
            Kind::Native(create) if create.get::<rnkit_image::Frame>().is_some() => {
                let (binding, element) =
                    crate::image::Binding::create(create.get::<rnkit_image::Frame>().unwrap())?;
                (Native::Image(binding), element)
            }
            Kind::Native(create) if create.get::<rnkit_list::Source>().is_some() => {
                let (mount, element) =
                    crate::list::create(create.get::<rnkit_list::Source>().unwrap())?;
                // Keep the intrinsic viewport on each unbounded axis. A
                // weighted track only stretches in its own direction.
                if layout.fill_width || grow == Some(Axis::Horizontal) {
                    element.SetWidth(f64::NAN)?;
                }
                if layout.fill_height || grow == Some(Axis::Vertical) {
                    element.SetHeight(f64::NAN)?;
                }
                (Native::List { _mount: mount }, element)
            }
            Kind::Native(create) => {
                let create = create.get::<Create>();
                let create = create.expect("a view declared for Windows");
                {
                    let (element, mount) = (create.0)()?;
                    (Native::Other { _mount: mount }, element)
                }
            }
        };
        let element = if layout.shaped_surface {
            decoration::backing(&element)?
        } else {
            element
        };
        if layout.fixed_width {
            element.SetWidth(layout.min_width.into())?;
        }
        if layout.fixed_height {
            element.SetHeight(layout.min_height.into())?;
        }
        if layout.min_width > 0 {
            element.SetMinWidth(layout.min_width.into())?;
        }
        if layout.min_height > 0 {
            element.SetMinHeight(layout.min_height.into())?;
        }
        if layout.passive {
            element.SetIsHitTestVisible(false)?;
        }
        if let Some(width) = layout.max_width {
            element.SetMaxWidth(width.into())?;
        }
        if let Some(height) = layout.max_height {
            element.SetMaxHeight(height.into())?;
        }
        if let Some((w, h)) = layout.aspect {
            let ratio = f64::from(w) / f64::from(h);
            if layout.fixed_width {
                element.SetHeight(f64::from(layout.min_width) / ratio)?;
            } else if layout.fixed_height {
                element.SetWidth(f64::from(layout.min_height) * ratio)?;
            } else {
                let by_height = layout.fill_height && !layout.fill_width;
                element
                    .SizeChanged(move |sender, args| {
                        if let (Some(sender), Some(args)) = (sender.as_ref(), args.as_ref())
                            && let Ok(element) = sender.cast::<FrameworkElement>()
                            && let Ok(size) = args.NewSize()
                        {
                            if by_height {
                                let _ = element.SetWidth(f64::from(size.Height) * ratio);
                            } else {
                                let _ = element.SetHeight(f64::from(size.Width) / ratio);
                            }
                        }
                    })?
                    .into_token();
            }
        }
        let align = layout.placement.unwrap_or_default();
        let edges = layout.insets;
        if edges.word() != 0 {
            element.SetMargin(Thickness {
                Left: edges.start.into(),
                Top: edges.top.into(),
                Right: edges.end.into(),
                Bottom: edges.bottom.into(),
            })?;
        }
        let mut horizontal = align.horizontal();
        let mut vertical = align.vertical();
        if let Some(Entry {
            native: Native::Stack(_, axis, cross) | Native::Weighted(_, axis, cross),
            ..
        }) = self.controls.get(&parent)
        {
            match axis {
                Axis::Horizontal => vertical = *cross,
                Axis::Vertical => horizontal = *cross,
            }
        }
        element.SetHorizontalAlignment(if layout.fill_width {
            HorizontalAlignment::Stretch
        } else {
            match horizontal {
                Position::Start => HorizontalAlignment::Left,
                Position::Center => HorizontalAlignment::Center,
                Position::End => HorizontalAlignment::Right,
            }
        })?;
        element.SetVerticalAlignment(if layout.fill_height {
            VerticalAlignment::Stretch
        } else {
            match vertical {
                Position::Start => VerticalAlignment::Top,
                Position::Center => VerticalAlignment::Center,
                Position::End => VerticalAlignment::Bottom,
            }
        })?;
        AutomationProperties::SetAutomationId(&element, &HSTRING::from(format!("rnkit-{id}")))?;
        if parent != 0
            && matches!(
                self.control(parent).native,
                Native::Action(_) | Native::Scroll { .. }
            )
        {
            match &self.control(parent).native {
                Native::Action(action) => {
                    element.SetIsHitTestVisible(false)?;
                    if layout.fill_width {
                        element.SetHorizontalAlignment(HorizontalAlignment::Stretch)?;
                        action
                            .button
                            .SetHorizontalContentAlignment(HorizontalAlignment::Stretch)?;
                    }
                    if layout.fill_height {
                        element.SetVerticalAlignment(VerticalAlignment::Stretch)?;
                        action
                            .button
                            .SetVerticalContentAlignment(VerticalAlignment::Stretch)?;
                    }
                    action.button.SetContent(&element)?;
                }
                Native::Scroll {
                    view, horizontal, ..
                } => {
                    view.SetHorizontalContentAlignment(if layout.fill_width {
                        HorizontalAlignment::Stretch
                    } else {
                        HorizontalAlignment::Left
                    })?;
                    view.SetVerticalContentAlignment(if layout.fill_height {
                        VerticalAlignment::Stretch
                    } else {
                        VerticalAlignment::Top
                    })?;
                    // Content shorter than the viewport starts where the
                    // scrolling starts, as on every other platform. Its own
                    // alignment would otherwise center it in the viewport.
                    if layout.placement.is_none() {
                        if *horizontal && !layout.fill_width {
                            element.SetHorizontalAlignment(HorizontalAlignment::Left)?;
                        } else if !*horizontal && !layout.fill_height {
                            element.SetVerticalAlignment(VerticalAlignment::Top)?;
                        }
                    }
                    view.SetContent(&element)?
                }
                _ => unreachable!(),
            }
            self.controls.insert(
                id,
                Entry {
                    native,
                    element,
                    parent,
                },
            );
            return Ok(());
        }
        if let Some(sidebar) = self.drawers.get_mut(&parent) {
            if sidebar.pane.is_none() {
                sidebar.split.SetPane(&element)?;
                sidebar.pane = Some(id);
            } else {
                sidebar.split.SetContent(&element)?;
            }
            self.controls.insert(
                id,
                Entry {
                    native,
                    element,
                    parent,
                },
            );
            return Ok(());
        }
        let children = if parent == 0 {
            self.root.Children()?
        } else {
            match &self.control(parent).native {
                Native::Stack(stack, ..) => stack.Children()?,
                Native::Overlay(grid) => grid.Children()?,
                Native::Presentation(page) => page.grid.Children()?,
                Native::Weighted(grid, axis, _) => {
                    append_track(grid, *axis, &element, layout.grow)?;
                    grid.Children()?
                }
                _ => panic!("the parent of view {id} is not a container"),
            }
        };
        children.Append(&element)?;
        if !layout.fill_width
            && align == rnkit_layout::Alignment::TopLeft
            && element.FlowDirection()?
                == rnkit_windows_sdk::Microsoft::UI::Xaml::FlowDirection::RightToLeft
        {
            element.SetHorizontalAlignment(HorizontalAlignment::Right)?;
        }
        self.controls.insert(
            id,
            Entry {
                native,
                element,
                parent,
            },
        );
        Ok(())
    }

    fn paint(&self, id: u64, paint: Paint) -> Result<()> {
        let control = self.control(id);
        let radius = f64::from(paint.radius);
        let radius = CornerRadius {
            TopLeft: radius,
            TopRight: radius,
            BottomRight: radius,
            BottomLeft: radius,
        };
        match &control.native {
            Native::Text(text, _) => {
                if let Some(ink) = paint.foreground {
                    text.SetForeground(&brush(ink)?)?;
                }
            }
            Native::Presentation(_) => {}
            #[cfg(feature = "canvas")]
            Native::Canvas(binding) => {
                if let Some(fill) = paint.background {
                    binding.grid.SetBackground(&brush(fill)?)?;
                    binding.grid.SetCornerRadius(radius)?;
                }
            }
            Native::Overlay(grid) | Native::Weighted(grid, ..) => {
                if let Some(fill) = paint.background {
                    grid.SetBackground(&brush(fill)?)?;
                    grid.SetCornerRadius(radius)?;
                }
            }
            Native::Stack(stack, ..) => {
                if let Some(fill) = paint.background {
                    stack.SetBackground(&brush(fill)?)?;
                    stack.SetCornerRadius(radius)?;
                }
            }
            Native::Styled(action) => {
                let button = &action.button;
                if let Some(fg) = paint.foreground {
                    button.SetForeground(&brush(fg)?)?;
                } else {
                    button.ClearValue(&Control::ForegroundProperty()?)?;
                }
                if let Some(fill) = paint.background {
                    button.SetBackground(&brush(fill)?)?;
                    button.SetCornerRadius(radius)?;
                } else {
                    button.ClearValue(&Control::BackgroundProperty()?)?;
                    button.ClearValue(&Control::CornerRadiusProperty()?)?;
                }
            }
            Native::Level(level) => {
                if let Some(tint) = paint.foreground {
                    control.element.SetResources(&level.tinted(tint.argb())?)?;
                }
            }
            Native::Image(image) => {
                if let Some(ink) = paint.foreground {
                    image.tint(&brush(ink)?.cast()?)?;
                }
            }
            Native::Action(_)
            | Native::Scroll { .. }
            | Native::Button { .. }
            | Native::Field { .. }
            | Native::Other { .. }
            | Native::List { .. } => {
                // An element of the app that is not a control has no surface to paint.
                let Ok(surface) = control.element.cast::<Control>() else {
                    return Ok(());
                };
                if let Some(ink) = paint.foreground {
                    surface.SetForeground(&brush(ink)?)?;
                }
                if let Some(fill) = paint.background {
                    surface.SetBackground(&brush(fill)?)?;
                    surface.SetCornerRadius(radius)?;
                }
            }
        }
        Ok(())
    }

    fn remove(&mut self, id: u64) -> Result<()> {
        self.pages.remove(&id);
        self.timers.remove(&id);
        self.motions.remove(&id);
        self.pointers.remove(&id);
        self.drawers.remove(&id);
        let control = self.controls.remove(&id).expect("missing view");
        if let Some(sidebar) = self.drawers.get_mut(&control.parent) {
            return if sidebar.pane == Some(id) {
                sidebar.pane = None;
                sidebar.split.SetPane(None::<&UIElement>)
            } else {
                sidebar.split.SetContent(None::<&UIElement>)
            };
        }
        if matches!(control.native, Native::Presentation(_)) {
            if let Some(dialogs) = self.dialogs.as_mut() {
                dialogs.pop(id)?;
            }
            return Ok(());
        }
        if control.parent != 0
            && let Native::Action(action) = &self.control(control.parent).native
        {
            return action
                .button
                .SetContent(None::<&windows_core::IInspectable>);
        }
        if control.parent != 0
            && let Native::Scroll { view, .. } = &self.control(control.parent).native
        {
            return view.SetContent(None::<&windows_core::IInspectable>);
        }
        // The runtime retires children first. A page that is still leaving keeps
        // them on screen, and its own transition removes it at the end.
        if let Some((page, gone)) = self.playing.as_ref().and_then(|p| p.departing.as_ref()) {
            if id == *page {
                gone.set(true);
                return Ok(());
            }
            let mut next = control.parent;
            while next != 0 {
                if next == *page {
                    return Ok(());
                }
                let Some(entry) = self.controls.get(&next) else {
                    break;
                };
                next = entry.parent;
            }
        }
        // WinUI can return a null visual parent before the first layout pass
        // or while replacing a page. Remove from the collection used by create.
        let children = if control.parent == 0 {
            self.root.Children()?
        } else {
            match &self.control(control.parent).native {
                Native::Stack(stack, ..) => stack.Children()?,
                Native::Overlay(grid) | Native::Weighted(grid, ..) => grid.Children()?,
                Native::Presentation(page) => page.grid.Children()?,
                _ => unreachable!("non-container parent"),
            }
        };
        let mut index = 0;
        if children.IndexOf(&control.element, &mut index)? {
            children.RemoveAt(index)?;
        }
        Ok(())
    }
}

// Only stacks with explicitly weighted children pay for track definitions.
fn append_track(grid: &Grid, axis: Axis, element: &FrameworkElement, weight: u16) -> Result<()> {
    use rnkit_windows_sdk::Microsoft::UI::Xaml::{
        Controls::{ColumnDefinition, RowDefinition},
        GridLength, GridUnitType,
    };
    let length = GridLength {
        Value: f64::from(weight.max(1)),
        GridUnitType: if weight > 0 {
            GridUnitType::Star
        } else {
            GridUnitType::Auto
        },
    };
    match axis {
        Axis::Horizontal => {
            let tracks = grid.ColumnDefinitions()?;
            let track = ColumnDefinition::new()?;
            track.SetWidth(length)?;
            Grid::SetColumn(element, tracks.Size()? as i32)?;
            if weight > 0 {
                element.SetHorizontalAlignment(HorizontalAlignment::Stretch)?;
            }
            tracks.Append(&track)?;
        }
        Axis::Vertical => {
            let tracks = grid.RowDefinitions()?;
            let track = RowDefinition::new()?;
            track.SetHeight(length)?;
            Grid::SetRow(element, tracks.Size()? as i32)?;
            if weight > 0 {
                element.SetVerticalAlignment(VerticalAlignment::Stretch)?;
            }
            tracks.Append(&track)?;
        }
    }
    Ok(())
}

fn brush(Color(red, green, blue): Color) -> Result<SolidColorBrush> {
    SolidColorBrush::CreateInstanceWithColor(Argb {
        A: 255,
        R: red,
        G: green,
        B: blue,
    })
}
