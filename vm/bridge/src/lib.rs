//! Typed messages exchanged by the UI guest and the native host. Never encode
//! pointers, closures, driver handles or memory belonging to another instance.
#[cfg(feature = "host")]
pub mod controls;
use rnkit_core::ViewId;
use rnkit_platform::{Edit, GestureTimer, PointerBatch, PointerTarget, PressChange};
use rnkit_renderer::{Kind, Layout, Motion, PageState, commands::Command};
use rnkit_runtime::Connections;
use serde::{Deserialize, Serialize};
use std::rc::Rc;

// New messages are append-only and negotiated before the initial render.
// A host without system tab support never receives a Bars message.
//
// 5: the source of an image carries the number of its answer, the window
// says whether the app is in front and which language it speaks, a text has
// a font, a scroll view can be pulled, and an answer can carry bytes.
// 6: native drawers, configured sheets and typography on editable controls.
// Older hosts cannot apply those commands, even on a later screen.
// 7: native bounds, fitted artwork, hit testing, surface styles, animation curves,
// keyboard overlay and floating sheet handles.
pub const VERSION: u16 = 7;
#[derive(Serialize, Deserialize)]
pub enum Op {
    Standard(Command),
    Motion(u64, Motion),
    Pointer(u64, PointerTarget),
    Timer(u64, GestureTimer),
    Image(u64, u64, rnkit_image::Frame, Layout),
    /// The view, what to show, and the number that the guest waits on to
    /// hear that the picture arrived. Zero when it does not wait.
    Source(u64, String, u64),
    Page {
        id: u64,
        tab_index: usize,
        container: u64,
        presentation: Option<u64>,
        previous: Option<u64>,
        system_back: bool,
        title: Rc<str>,
        dismissible: bool,
        visible: bool,
        covers: bool,
    },
    Bars(u64, rnkit_platform::bars::Bars),
    History(u64, rnkit_platform::browser::Update),
    PageSwitch(u64, rnkit_core::VisitKind, u64, rnkit_renderer::Transition),
    Web(u64, rnkit_core::WebProperty),
    Device(rnkit_platform::device::Call),
    // Only emitted by guests that import the matching rnkit_view factory.
    // Older hosts reject that import before a new operation can run.
    Native(u64, u64, rnkit_platform::api::ViewRequest, Layout),
    NativeValue(u64, Vec<u8>),
    Drawer(u64, rnkit_platform::DrawerInput),
    KeyboardOverlay(u64, bool),
}

impl Op {
    pub fn id(&self) -> u64 {
        match self {
            Self::Standard(c) => c.id(),
            Self::Device(_) => 0,
            Self::Bars(id, ..)
            | Self::Native(id, ..)
            | Self::Drawer(id, _)
            | Self::KeyboardOverlay(id, _)
            | Self::NativeValue(id, ..)
            | Self::History(id, ..)
            | Self::PageSwitch(id, ..)
            | Self::Web(id, ..)
            | Self::Image(id, ..)
            | Self::Pointer(id, _)
            | Self::Timer(id, _)
            | Self::Motion(id, _)
            | Self::Source(id, _, _)
            | Self::Page { id, .. } => *id,
        }
    }
    fn convert(cmd: Command) -> Result<Self, &'static str> {
        match cmd {
            Command::Create(id, parent, Kind::Native(h), layout) => {
                if let Some(frame) = h.get::<rnkit_image::Frame>() {
                    return Ok(Self::Image(id, parent, frame.clone(), layout));
                }
                if let Some(view) = h.get::<rnkit_platform::api::ViewRequest>() {
                    return Ok(Self::Native(id, parent, view.clone(), layout));
                }
                Err(
                    "custom native view or virtual list requires a native host. Wrap platform view creation in #[native_view]",
                )
            }
            Command::Configure(id, h) => {
                if let Some(value) = h.get::<rnkit_platform::api::ViewValue>() {
                    Ok(Self::NativeValue(id, value.0.clone()))
                } else if let Some(bar) = h.get::<rnkit_platform::bars::Bars>() {
                    Ok(Self::Bars(id, bar.clone()))
                } else if let Some(transition) = h.get::<rnkit_renderer::PageSwitch>() {
                    Ok(Self::PageSwitch(
                        id,
                        transition.kind,
                        transition.from.generation(),
                        transition.transition,
                    ))
                } else if let Some(route) = h.get::<rnkit_platform::browser::Update>() {
                    Ok(Self::History(id, route.clone()))
                } else if let Some(call) = h.get::<rnkit_platform::device::Call>() {
                    Ok(Self::Device(call.clone()))
                } else if let Some(property) = h.get::<rnkit_core::WebProperty>() {
                    Ok(Self::Web(id, property.clone()))
                } else if let Some(policy) = h.get::<rnkit_layout::KeyboardOverlay>() {
                    Ok(Self::KeyboardOverlay(id, policy.0))
                } else if let Some(input) = h.get::<rnkit_platform::DrawerInput>() {
                    Ok(Self::Drawer(id, *input))
                } else if let Some(m) = h.get::<Motion>() {
                    Ok(Self::Motion(id, *m))
                } else if let Some(p) = h.get::<PointerTarget>() {
                    Ok(Self::Pointer(id, *p))
                } else if let Some(t) = h.get::<GestureTimer>() {
                    Ok(Self::Timer(id, *t))
                } else if let Some(source) = h.get::<rnkit_image::Source>() {
                    Ok(Self::Source(id, source.0.clone(), source.1))
                } else if let Some(p) = h.get::<PageState>() {
                    Ok(Self::Page {
                        id,
                        tab_index: p.tab_index,
                        container: p.container.generation(),
                        presentation: p.presentation.map(ViewId::generation),
                        previous: p.previous.map(ViewId::generation),
                        system_back: p.system_back,
                        title: p.title.clone(),
                        dismissible: p.dismissible,
                        visible: p.visible,
                        covers: p.covers,
                    })
                } else {
                    Err("native callback requires a native host")
                }
            }
            other => Ok(Self::Standard(other)),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Batch {
    version: u16,
    commands: Result<Vec<Op>, String>,
}

pub fn encode(commands: Vec<Command>) -> Vec<u8> {
    let commands = commands
        .into_iter()
        // It lends the position of a running animation to the app, which the
        // interpreter cannot reach. The app then reads the target instead.
        .filter(|command| {
            !matches!(command, Command::Configure(_, hook)
                if hook.get::<rnkit_renderer::MotionProbe>().is_some())
        })
        .map(Op::convert)
        .collect::<Result<Vec<_>, _>>()
        .map_err(str::to_owned);
    postcard::to_allocvec(&Batch {
        version: VERSION,
        commands,
    })
    .expect("encode VM commands")
}

/// What the app answers to an input that none of its views takes, such as a
/// late event of a screen that another one covers. It is not a command batch.
pub const DECLINED: &[u8] = &[0];

pub fn decode(bytes: &[u8]) -> Result<Vec<Op>, String> {
    let (batch, tail) =
        postcard::take_from_bytes::<Batch>(bytes).map_err(|_| "invalid command batch")?;
    if batch.version != VERSION || !tail.is_empty() {
        return Err("incompatible command batch".into());
    }
    batch.commands
}

#[derive(Serialize, Deserialize)]
pub enum Input {
    Press(u64),
    Edit(u64, Edit),
    Adjust(u64, u16),
    Scroll(u64, u32, u32),
    Interaction(u64, PressChange),
    Pointer(u64, PointerBatch),
    Window(rnkit_layout::WindowMetrics),
    Back,
    Properties(Vec<u8>),
    Bar(u64, usize, Option<usize>),
    BrowserPath(u64, String),
    Device(u64, rnkit_platform::device::Response),
    /// A question of the development tools. The answer is not a command batch.
    Inspect(Vec<u8>),
}
impl Input {
    /// The view that an input of a person goes to.
    pub fn view(&self) -> Option<u64> {
        match self {
            Self::Press(id)
            | Self::Edit(id, _)
            | Self::Adjust(id, _)
            | Self::Scroll(id, ..)
            | Self::Interaction(id, _)
            | Self::Pointer(id, _) => Some(*id),
            _ => None,
        }
    }
    /// The body of [`Self::Inspect`], or none for every other input.
    pub fn question(bytes: &[u8]) -> Option<Vec<u8>> {
        // Each variant starts with its number, so nothing else is decoded.
        if bytes.first() != Some(&12) {
            return None;
        }
        match postcard::from_bytes(bytes).ok()? {
            Self::Inspect(call) => Some(call),
            _ => None,
        }
    }
    pub fn bytes(&self) -> Vec<u8> {
        postcard::to_allocvec(self).expect("serialize VM input")
    }
    pub fn dispatch(
        bytes: &[u8],
        ui: &Connections,
        key: u64,
        report: impl FnOnce(rnkit_layout::WindowMetrics),
    ) -> Vec<Command> {
        Self::dispatch_with(bytes, ui, key, report, |_| false).unwrap_or_default()
    }
    pub fn dispatch_with(
        bytes: &[u8],
        ui: &Connections,
        key: u64,
        report: impl FnOnce(rnkit_layout::WindowMetrics),
        properties: impl FnOnce(&[u8]) -> bool,
    ) -> Option<Vec<Command>> {
        match postcard::from_bytes(bytes).ok()? {
            Self::Bar(token, index, action) => {
                #[cfg(rnkit_vm_guest)]
                {
                    rnkit_platform::bars::guest::ACTIONS.with(|listeners| listeners.get(token))?(
                        index, action,
                    );
                    ui.flush(key)
                }
                #[cfg(not(rnkit_vm_guest))]
                {
                    let _ = (token, index, action);
                    None
                }
            }
            Self::BrowserPath(token, path) => {
                #[cfg(rnkit_vm_guest)]
                {
                    rnkit_platform::browser::guest::ROUTES.with(|routes| routes.get(token))?(&path);
                    ui.flush(key)
                }
                #[cfg(not(rnkit_vm_guest))]
                {
                    let _ = (token, path);
                    None
                }
            }
            Self::Device(token, response) => {
                #[cfg(rnkit_vm_guest)]
                {
                    rnkit_platform::device::guest::complete(token, response);
                    ui.flush(key)
                }
                #[cfg(not(rnkit_vm_guest))]
                {
                    let _ = (token, response);
                    None
                }
            }
            Self::Properties(patch) => {
                if !properties(&patch) {
                    return None;
                }
                ui.flush(key)
            }
            Self::Inspect(_) => None,
            Self::Back => ui.system_back(key),
            Self::Window(metrics) => {
                report(metrics);
                ui.flush(key)
            }
            Self::Press(id) => ui.press(key, id),
            Self::Edit(id, value) => ui.edit(key, id, value),
            Self::Adjust(id, value) => ui.adjust(key, id, value),
            Self::Scroll(id, offset, max) => ui.scrolled(key, id, offset, max),
            Self::Interaction(id, change) => ui.interaction(key, id, change),
            Self::Pointer(id, event) => ui.pointer(key, id, event),
        }
    }
}
pub use rnkit_image::Source as ImageSource;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responsive_layout_and_decoration_round_trip_only_with_current_host() {
        let layout = Layout {
            max_width: Some(380),
            max_height: Some(400),
            aspect: Some((7, 5)),
            fit: Some((350, 286)),
            passive: true,
            ..Default::default()
        };
        let style = rnkit_renderer::Decoration {
            corners: Some([20, 0, 0, 9]),
            continuous: true,
            ..Default::default()
        };
        let batch = encode(vec![
            Command::Create(1, 0, rnkit_renderer::Kind::Overlay, layout),
            Command::Decoration(1, style),
        ]);
        let ops = decode(&batch).unwrap();
        assert!(
            matches!(&ops[..],[Op::Standard(Command::Create(_,_,_,l)),Op::Standard(Command::Decoration(_,d))] if *l==layout && *d==style)
        );
        let old = postcard::to_allocvec(&Batch {
            version: 6,
            commands: Ok(vec![]),
        })
        .unwrap();
        assert!(decode(&old).is_err());
    }

    #[test]
    fn drawer_commands_round_trip_and_format_five_is_rejected() {
        use rnkit_platform::DrawerInput;
        let inputs = [
            DrawerInput::Sidebar {
                open: true,
                width: None,
            },
            DrawerInput::Surface {
                overlay: false,
                scrim: 0x44000000,
                width: 310,
                radius: 32,
                edge: 24,
                duration: 420,
                open: true,
                swipe: true,
                haptics: true,
                shadow: Some(0x66000000),
            },
            DrawerInput::Dismiss,
        ];
        for input in inputs {
            let message = Command::Configure(7, rnkit_core::Hook::new(input));
            let ops = decode(&encode(vec![message])).unwrap();
            assert!(matches!(&ops[..], [Op::Drawer(7, value)] if *value == input));
        }
        let old = postcard::to_allocvec(&Batch {
            version: 5,
            commands: Ok(vec![]),
        })
        .unwrap();
        assert!(decode(&old).is_err());
    }

    #[test]
    fn keyboard_policy_reaches_the_guest_window_root() {
        for overlay in [true, false] {
            let change = Command::Configure(
                1,
                rnkit_core::Hook::new(rnkit_layout::KeyboardOverlay(overlay)),
            );
            let ops = decode(&encode(vec![change])).unwrap();
            assert!(matches!(&ops[..], [Op::KeyboardOverlay(1, value)] if *value == overlay));
        }
    }

    #[test]
    fn sheet_options_round_trip_and_plain_sheet_keeps_its_encoding() {
        use rnkit_core::{
            PresentationSpec, PresentationStyle, SheetGrabber, SheetHeight, SheetOptions,
        };
        let mut spec = PresentationSpec {
            style: PresentationStyle::Sheet,
            dismissible: true,
        };
        assert_eq!(postcard::to_allocvec(&spec).unwrap(), [2, 1]);
        for (grabber, byte) in [(SheetGrabber::Hidden, 0), (SheetGrabber::System, 1)] {
            let options = SheetOptions {
                grabber: Some(grabber),
                ..Default::default()
            };
            let bytes = [0, 0, 0, 0, 1, byte, 0];
            assert_eq!(postcard::to_allocvec(&options).unwrap(), bytes);
            assert_eq!(
                postcard::from_bytes::<SheetOptions>(&bytes).unwrap(),
                options
            );
        }
        spec.style = PresentationStyle::ConfiguredSheet(SheetOptions {
            height: Some(SheetHeight::Content),
            max_height: Some(SheetHeight::Percent(72)),
            background: Some(0xfff6f5f2),
            radius: Some(26),
            grabber: Some(SheetGrabber::Hidden),
            max_width: Some(420),
        });
        let mut floating = spec.sheet_options().unwrap();
        floating.grabber = Some(SheetGrabber::Floating { tint: 0xff1c1b1a });
        spec.style = PresentationStyle::ConfiguredSheet(floating);
        let create = Command::Create(1, 0, Kind::Presentation(spec), Layout::default());
        let ops = decode(&encode(vec![create.clone()])).unwrap();
        assert!(matches!(&ops[..], [Op::Standard(cmd)] if *cmd == create));
    }

    #[test]
    fn a_declined_input_is_never_taken_for_commands() {
        assert!(decode(DECLINED).is_err());
        let nothing = encode(Vec::new());
        assert_ne!(nothing, DECLINED);
        assert!(decode(&nothing).unwrap().is_empty());
    }
    #[test]
    fn only_a_question_of_the_tools_is_taken_out_of_the_input() {
        let call = Input::Inspect(b"{}".to_vec()).bytes();
        assert_eq!(Input::question(&call).as_deref(), Some(&b"{}"[..]));
        for other in [Input::Press(12), Input::Back, Input::Properties(vec![12])] {
            assert_eq!(Input::question(&other.bytes()), None);
        }
    }
}
