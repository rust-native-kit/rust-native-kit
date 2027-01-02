//! System features through WinUI and the Windows Runtime. Results of the
//! runtime arrive on a worker thread and come back over the dispatcher.
//! What Windows does not have answers `Unsupported`.
mod shell;
use crate::Local;
use rnkit_platform::device::{Connection, Date, Permission, Reply, Request, Response};
use rnkit_windows_sdk::{
    Microsoft::UI::Xaml::{
        Controls::{
            Border, DatePickerFlyout, MenuFlyout, MenuFlyoutItem, Panel,
            Primitives::{FlyoutPlacementMode, Popup},
            TextBlock, TimePickerFlyout,
        },
        CornerRadius, ElementTheme, FrameworkElement,
        Media::SolidColorBrush,
        Thickness,
    },
    Windows::UI::Color as Argb,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
};
use windows::{
    ApplicationModel::DataTransfer::{Clipboard, DataPackage, StandardDataFormats},
    Devices::Geolocation::{GeolocationAccessStatus, Geolocator},
    Foundation::Uri,
    Networking::Connectivity::{
        NetworkConnectivityLevel, NetworkInformation, NetworkStatusChangedEventHandler,
    },
    Security::Credentials::{
        PasswordCredential, PasswordVault,
        UI::{UserConsentVerificationResult, UserConsentVerifier},
    },
    System::{Display::DisplayRequest, Launcher},
};
use windows_core::{HSTRING, Interface, Result};

type Once = Rc<RefCell<Option<Reply>>>;
fn answer(reply: &Once, response: Response) {
    // A flyout reports a choice and then that it closed. The first counts.
    let reply = reply.borrow_mut().take();
    if let Some(reply) = reply {
        reply(response);
    }
}

thread_local! {
    static ROOT: RefCell<Option<FrameworkElement>> = const { RefCell::new(None) };
    static WAITING: RefCell<HashMap<u64, rnkit_runtime::dispatch::Subscription>> = RefCell::default();
}
thread_local! {
    static PRESSED: RefCell<Option<FrameworkElement>> = const { RefCell::new(None) };
}
/// A menu that a press asks for opens next to the pressed control.
pub(super) struct Anchor;
impl Anchor {
    pub fn new(control: Option<FrameworkElement>) -> Self {
        PRESSED.set(control);
        Self
    }
}
impl Drop for Anchor {
    fn drop(&mut self) {
        PRESSED.take();
    }
}

pub(super) fn connect(root: &Panel) {
    ROOT.set(root.cast().ok());
    rnkit_platform::device::install(perform);
}

/// A place that a worker thread fills before it wakes this thread.
fn later(reply: Once) -> impl FnOnce(Response) + Send + 'static {
    let slot = Arc::new(Mutex::new(None));
    let filled = slot.clone();
    let key = WAITING.with_borrow(|all| all.keys().max().map_or(1, |n| n + 1));
    let subscription = rnkit_runtime::dispatch::Subscription::new(move || {
        let response = slot.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(response) = response {
            let done = WAITING.with_borrow_mut(|all| all.remove(&key));
            answer(&reply, response);
            drop(done);
        }
    });
    let waker = subscription.waker();
    WAITING.with_borrow_mut(|all| all.insert(key, subscription));
    move |response| {
        *filled.lock().unwrap_or_else(|e| e.into_inner()) = Some(response);
        waker.wake();
    }
}

/// Every generated app has the same file name. `rnkit dev` names the project,
/// and an installed app has a folder of its own.
fn app() -> String {
    let mut hash = DefaultHasher::new();
    match std::env::var_os("RNKIT_APP_ID") {
        Some(id) => id.hash(&mut hash),
        None => std::env::current_exe().ok().hash(&mut hash),
    }
    format!("{:016x}", hash.finish())
}
fn file(key: &str) -> Option<PathBuf> {
    let name: String = key.bytes().map(|b| format!("{b:02x}")).collect();
    let folder = PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("rnkit")
        .join(app());
    // Long keys exceed the length of a file name.
    (name.len() <= 200).then(|| folder.join(name))
}

fn perform(request: Request, reply: Reply) {
    let reply: Once = Rc::new(RefCell::new(Some(reply)));
    // A refusal of Windows is an answer, not a crash.
    if run(request, &reply).is_err() {
        answer(&reply, Response::Unsupported);
    }
}

fn run(request: Request, reply: &Once) -> Result<()> {
    let root = ROOT.with_borrow(Clone::clone);
    let anchor = PRESSED.with_borrow(Clone::clone).or_else(|| root.clone());
    match request {
        Request::Copy(text) => {
            let package = DataPackage::new()?;
            package.SetText(&HSTRING::from(text))?;
            Clipboard::SetContent(&package)?;
            answer(reply, Response::Done);
        }
        Request::Paste => {
            let content = Clipboard::GetContent()?;
            if !content.Contains(&StandardDataFormats::Text()?)? {
                answer(reply, Response::Nothing);
                return Ok(());
            }
            let done = Mutex::new(Some(later(reply.clone())));
            content.GetTextAsync()?.when(move |text| {
                if let Some(done) = done.lock().ok().and_then(|mut d| d.take()) {
                    done(text.map_or(Response::Nothing, |t| Response::Text(t.to_string_lossy())));
                }
            })?;
        }
        Request::Open(url) => {
            let _operation = Launcher::LaunchUriAsync(&Uri::CreateUri(&HSTRING::from(url))?)?;
            answer(reply, Response::Done);
        }
        Request::Save {
            key,
            value,
            secure: true,
        } => {
            let (resource, name) = (
                HSTRING::from(format!("rnkit:{}", app())),
                HSTRING::from(key),
            );
            let entry = PasswordCredential::CreatePasswordCredential(
                &resource,
                &name,
                &HSTRING::from(value),
            )?;
            let saved = PasswordVault::new()?.Add(&entry).is_ok();
            answer(
                reply,
                if saved {
                    Response::Done
                } else {
                    Response::Denied
                },
            );
        }
        Request::Load { key, secure: true } => {
            let resource = HSTRING::from(format!("rnkit:{}", app()));
            let found = PasswordVault::new()?
                .Retrieve(&resource, &HSTRING::from(key))
                .and_then(|entry| entry.Password());
            answer(
                reply,
                found.map_or(Response::Nothing, |text| {
                    Response::Text(text.to_string_lossy())
                }),
            );
        }
        Request::Remove { key, secure: true } => {
            let vault = PasswordVault::new()?;
            let resource = HSTRING::from(format!("rnkit:{}", app()));
            if let Ok(entry) = vault.Retrieve(&resource, &HSTRING::from(key)) {
                vault.Remove(&entry)?;
            }
            answer(reply, Response::Done);
        }
        Request::Save { key, value, .. } => {
            let saved = file(&key).is_some_and(|path| {
                path.parent()
                    .is_some_and(|folder| std::fs::create_dir_all(folder).is_ok())
                    && std::fs::write(path, value).is_ok()
            });
            answer(
                reply,
                if saved {
                    Response::Done
                } else {
                    Response::Denied
                },
            );
        }
        Request::Load { key, .. } => {
            let value = file(&key).and_then(|path| std::fs::read_to_string(path).ok());
            answer(reply, value.map_or(Response::Nothing, Response::Text));
        }
        Request::Remove { key, .. } => {
            if let Some(path) = file(&key) {
                let _ = std::fs::remove_file(path);
            }
            answer(reply, Response::Done);
        }
        Request::Choose {
            items, selected, ..
        } => {
            let Some(anchor) = anchor else {
                return Err(windows_core::Error::empty());
            };
            let menu = MenuFlyout::new()?;
            for (index, item) in items.iter().enumerate() {
                let row = MenuFlyoutItem::new()?;
                let mark = if selected.map(usize::from) == Some(index) {
                    "✓ "
                } else {
                    ""
                };
                row.SetText(&HSTRING::from(format!("{mark}{item}")))?;
                let picked = Local::new(reply.clone());
                row.Click(move |_, _| {
                    if let Some(reply) = picked.try_get() {
                        answer(&reply, Response::Index(index as u16));
                    }
                })?
                .into_token();
                menu.Items()?.Append(&row)?;
            }
            menu.SetPlacement(FlyoutPlacementMode::BottomEdgeAlignedLeft)?;
            closed(&menu.cast()?, reply)?;
            menu.ShowAt(&anchor)?;
        }
        Request::PickDate(date) => {
            let Some(anchor) = anchor else {
                return Err(windows_core::Error::empty());
            };
            let picker = DatePickerFlyout::new()?;
            picker.SetDate(windows_time::DateTime {
                universal_time: (date.days() + DAYS_1601) * DAY + DAY / 2,
            })?;
            let picked = Local::new(reply.clone());
            picker
                .DatePicked(move |_, args| {
                    if let Some(reply) = picked.try_get()
                        && let Some(args) = args.as_ref()
                        && let Ok(date) = args.NewDate()
                    {
                        let days = date.universal_time.div_euclid(DAY) - DAYS_1601;
                        answer(&reply, Response::Date(Date::from_days(days)));
                    }
                })?
                .into_token();
            picker.SetPlacement(FlyoutPlacementMode::BottomEdgeAlignedLeft)?;
            closed(&picker.cast()?, reply)?;
            picker.ShowAt(&anchor)?;
        }
        Request::PickTime(minutes) => {
            let Some(anchor) = anchor else {
                return Err(windows_core::Error::empty());
            };
            let picker = TimePickerFlyout::new()?;
            picker.SetTime(windows_time::TimeSpan {
                duration: i64::from(minutes) * MINUTE,
            })?;
            let picked = Local::new(reply.clone());
            picker
                .TimePicked(move |_, args| {
                    if let Some(reply) = picked.try_get()
                        && let Some(args) = args.as_ref()
                        && let Ok(time) = args.NewTime()
                    {
                        answer(&reply, Response::Minutes((time.duration / MINUTE) as u16));
                    }
                })?
                .into_token();
            picker.SetPlacement(FlyoutPlacementMode::BottomEdgeAlignedLeft)?;
            closed(&picker.cast()?, reply)?;
            picker.ShowAt(&anchor)?;
        }
        Request::Toast(text) => {
            if let Some(root) = root {
                toast(&root, &text)?;
            }
            answer(reply, Response::Done);
        }
        Request::Allow(Permission::Location) | Request::Locate => {
            let find = matches!(request, Request::Locate);
            let done = Mutex::new(Some(later(reply.clone())));
            Geolocator::RequestAccessAsync()?.when(move |access| {
                let Some(done) = done.lock().ok().and_then(|mut d| d.take()) else {
                    return;
                };
                if !access.is_ok_and(|a| a == GeolocationAccessStatus::Allowed) {
                    return done(Response::Denied);
                }
                if !find {
                    return done(Response::Done);
                }
                let place = || -> Result<(f64, f64)> {
                    let place = Geolocator::new()?.GetGeopositionAsync()?.join()?;
                    let point = place.Coordinate()?.Point()?.Position()?;
                    Ok((point.Latitude, point.Longitude))
                };
                done(
                    place().map_or(Response::Nothing, |(latitude, longitude)| Response::Point {
                        latitude,
                        longitude,
                    }),
                );
            })?;
        }
        Request::Authenticate(reason) => {
            let done = Mutex::new(Some(later(reply.clone())));
            UserConsentVerifier::RequestVerificationAsync(&HSTRING::from(reason))?.when(
                move |result| {
                    if let Some(done) = done.lock().ok().and_then(|mut d| d.take()) {
                        done(match result {
                            Ok(UserConsentVerificationResult::Verified) => Response::Done,
                            Ok(
                                UserConsentVerificationResult::DeviceNotPresent
                                | UserConsentVerificationResult::NotConfiguredForUser,
                            )
                            | Err(_) => Response::Unsupported,
                            _ => Response::Denied,
                        });
                    }
                },
            )?;
        }
        Request::Appearance { dark } => {
            if let Some(root) = root {
                root.SetRequestedTheme(if dark {
                    ElementTheme::Dark
                } else {
                    ElementTheme::Light
                })?;
            }
            answer(reply, Response::Done);
        }
        Request::Settings => {
            Launcher::LaunchUriAsync(&Uri::CreateUri(&HSTRING::from("ms-settings:privacy"))?)?;
            answer(reply, Response::Done);
        }
        Request::Awake(on) => {
            // The request counts how often it was made, so hold one at most.
            let held = AWAKE.take();
            if on {
                let request = match held {
                    Some(request) => request,
                    None => {
                        let request = DisplayRequest::new()?;
                        request.RequestActive()?;
                        request
                    }
                };
                AWAKE.set(Some(request));
            } else if let Some(request) = held {
                request.RequestRelease()?;
            }
            answer(reply, Response::Done);
        }
        Request::Connection(known) => {
            watch_network()?;
            let reply = reply.clone();
            rnkit_platform::device::network::wait(
                known,
                Box::new(move |response| answer(&reply, response)),
            );
        }
        Request::PickFile { types, copy } => shell::pick_file(root.as_ref(), &types, copy, reply)?,
        Request::TakePhoto => shell::take_photo(root.as_ref(), reply)?,
        Request::Share(text) => {
            let name = option_env!("RNKIT_DISPLAY_NAME").unwrap_or("Share");
            shell::share(root.as_ref(), name, text, reply)?;
        }
        Request::Notify { title, body } => shell::notify(None, &title, &body, None, reply)?,
        Request::Notice {
            id,
            title,
            body,
            link,
            after_ms: 0,
        } => shell::notify(Some(&id), &title, &body, link.as_deref(), reply)?,
        Request::CancelNotice(id) => {
            shell::cancel_notice(&id)?;
            answer(reply, Response::Done);
        }
        Request::Allow(Permission::Notifications) | Request::Allowed(Permission::Notifications) => {
            let allowed = shell::notices_allowed()?;
            answer(
                reply,
                if allowed {
                    Response::Done
                } else {
                    Response::Denied
                },
            );
        }
        // Windows shows a later one only for an app from a package.
        Request::Notice { .. }
        | Request::Splash { .. }
        | Request::Allowed(_)
        | Request::Haptic { .. }
        | Request::StatusBar { .. }
        | Request::Wait(_)
        | Request::Hush(_)
        | Request::Allow(_) => answer(reply, Response::Unsupported),
    }
    Ok(())
}

thread_local! {
    static AWAKE: RefCell<Option<DisplayRequest>> = const { RefCell::new(None) };
    static NETWORK: RefCell<Option<rnkit_runtime::dispatch::Subscription>> = const { RefCell::new(None) };
}

fn connection() -> Result<Connection> {
    // No profile means no network at all.
    let Ok(profile) = NetworkInformation::GetInternetConnectionProfile() else {
        return Ok(Connection::Offline);
    };
    if profile.GetNetworkConnectivityLevel()? != NetworkConnectivityLevel::InternetAccess {
        return Ok(Connection::Offline);
    }
    if profile.IsWlanConnectionProfile()? {
        return Ok(Connection::Wifi);
    }
    if profile.IsWwanConnectionProfile()? {
        return Ok(Connection::Cellular);
    }
    // The number that IANA gives to Ethernet.
    let wired = profile.NetworkAdapter()?.IanaInterfaceType()? == 6;
    Ok(if wired {
        Connection::Wired
    } else {
        Connection::Other
    })
}
fn watch_network() -> Result<()> {
    if NETWORK.with_borrow(Option::is_some) {
        return Ok(());
    }
    let tell = || {
        rnkit_platform::device::network::changed(connection().unwrap_or(Connection::Other));
    };
    // Windows reports a change on a worker thread.
    let subscription = rnkit_runtime::dispatch::Subscription::new(tell);
    let waker = subscription.waker();
    NetworkInformation::NetworkStatusChanged(&NetworkStatusChangedEventHandler::new(move |_| {
        waker.wake_by_ref();
        Ok(())
    }))?;
    NETWORK.set(Some(subscription));
    tell();
    Ok(())
}

// Windows counts 100-nanosecond ticks from the year 1601.
const MINUTE: i64 = 60 * 10_000_000;
const DAY: i64 = 24 * 60 * MINUTE;
const DAYS_1601: i64 = 134_774;

fn closed(
    flyout: &rnkit_windows_sdk::Microsoft::UI::Xaml::Controls::Primitives::FlyoutBase,
    reply: &Once,
) -> Result<()> {
    let reply = Local::new(reply.clone());
    flyout
        .Closed(move |_, _| {
            if let Some(reply) = reply.try_get() {
                // The choice can be reported after the flyout has closed.
                let reply = reply.clone();
                let timer = Rc::new(RefCell::new(None));
                let held = timer.clone();
                let clock = crate::pointer::Timer::once(60, move || {
                    answer(&reply, Response::Nothing);
                    held.borrow_mut().take();
                });
                *timer.borrow_mut() = clock.ok();
            }
        })?
        .into_token();
    Ok(())
}

fn toast(root: &FrameworkElement, text: &str) -> Result<()> {
    let paint = |a, r, g, b| {
        SolidColorBrush::CreateInstanceWithColor(Argb {
            A: a,
            R: r,
            G: g,
            B: b,
        })
    };
    let label = TextBlock::new()?;
    label.SetText(&HSTRING::from(text))?;
    label.SetFontSize(15.)?;
    label.SetForeground(&paint(255, 255, 255, 255)?)?;
    let bubble = Border::new()?;
    bubble.SetBackground(&paint(240, 33, 33, 33)?)?;
    bubble.SetCornerRadius(CornerRadius {
        TopLeft: 20.,
        TopRight: 20.,
        BottomRight: 20.,
        BottomLeft: 20.,
    })?;
    bubble.SetPadding(Thickness {
        Left: 18.,
        Top: 10.,
        Right: 18.,
        Bottom: 10.,
    })?;
    bubble.SetChild(&label)?;
    bubble.Measure(windows_core_size(root)?)?;
    let size = bubble.DesiredSize()?;
    let popup = Popup::new()?;
    popup.SetChild(&bubble)?;
    popup.SetXamlRoot(&root.XamlRoot()?)?;
    popup.SetHorizontalOffset((root.ActualWidth()? - f64::from(size.Width)) / 2.)?;
    popup.SetVerticalOffset(root.ActualHeight()? - f64::from(size.Height) - 64.)?;
    popup.SetIsOpen(true)?;
    let timer = Rc::new(RefCell::new(None));
    let held = timer.clone();
    let clock = crate::pointer::Timer::once(2200, move || {
        let _ = popup.SetIsOpen(false);
        held.borrow_mut().take();
    })?;
    *timer.borrow_mut() = Some(clock);
    Ok(())
}
fn windows_core_size(
    root: &FrameworkElement,
) -> Result<rnkit_windows_sdk::Windows::Foundation::Size> {
    Ok(rnkit_windows_sdk::Windows::Foundation::Size {
        Width: (root.ActualWidth()? - 40.).max(1.) as f32,
        Height: 400.,
    })
}
