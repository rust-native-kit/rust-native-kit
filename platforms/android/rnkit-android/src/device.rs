//! System features through the platform's own services, dialogs and apps.
//! Screens of other apps answer through the Activity that Rust writes.
use rnkit_android_sdk::{
    Env, Exception, Global, Null, ObjectArray, PrimitiveArray, Reference,
    android::{
        app::{
            Activity, AlertDialog_Builder, DatePickerDialog, DatePickerDialog_OnDateSetListener,
            KeyguardManager, Notification_Builder, NotificationChannel, NotificationManager,
            PendingIntent, TimePickerDialog, TimePickerDialog_OnTimeSetListener,
        },
        content::{
            ClipData, ClipboardManager, ContentResolver, Context, DialogInterface,
            DialogInterface_OnCancelListener, DialogInterface_OnClickListener, Intent,
            SharedPreferences, pm::PackageManager, res::Configuration,
        },
        graphics::{Bitmap, Bitmap_CompressFormat},
        location::{Location, LocationManager},
        net::Uri,
        os::Build_VERSION,
        view::{
            Gravity, HapticFeedbackConstants, View, WindowInsets_Type, WindowInsetsController,
            WindowManager_LayoutParams,
        },
        webkit::MimeTypeMap,
        widget::{
            FrameLayout, PopupMenu, PopupMenu_OnDismissListener, PopupMenu_OnMenuItemClickListener,
            Toast,
        },
    },
    attach, catch,
    java::{
        io::{ByteArrayOutputStream, InputStream},
        lang::{CharSequence, Long, String as JavaString},
        util::function::{BiFunction, Consumer},
    },
};
use rnkit_platform::{
    device::{Date, Permission, Reply, Request, Response},
    files::{self, Source},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    io::{self, Read},
    path::PathBuf,
    rc::Rc,
};

type Once = Rc<RefCell<Option<Reply>>>;
fn once(reply: Reply) -> Once {
    Rc::new(RefCell::new(Some(reply)))
}
fn answer(reply: &Once, response: Response) {
    // A dialog reports a choice and then that it closed. The first counts.
    let reply = reply.borrow_mut().take();
    if let Some(reply) = reply {
        reply(response);
    }
}

/// What to do with the result of another screen.
type Screen = Box<dyn for<'a> FnOnce(Env<'a>, &'a Activity, bool, Option<&'a Intent>)>;
type Granted = Box<dyn for<'a> FnOnce(Env<'a>, &'a Activity, bool)>;
thread_local! {
    static CONTEXT: RefCell<Option<Global<Context>>> = const { RefCell::new(None) };
    static NEXT: Cell<i32> = const { Cell::new(0x4b00) };
    static SCREENS: RefCell<HashMap<i32, Screen>> = RefCell::default();
    static GRANTS: RefCell<HashMap<i32, Granted>> = RefCell::default();
}
/// Read something of the system with the context of the app in sight. `None`
/// before the first screen opens, and on another thread than that of the UI.
pub fn with_context<T>(read: impl FnOnce(&Context) -> T) -> Option<T> {
    let context = CONTEXT.with_borrow(|context| {
        let context = context.as_ref()?;
        Some(attach(|env| context.get(env).global()))
    })?;
    // Nothing stays borrowed, so `read` may open a screen.
    Some(attach(|env| read(context.get(env))))
}
fn code() -> i32 {
    // Android only accepts codes of 16 bits here.
    let code = NEXT.get();
    NEXT.set(if code >= 0x4bff { 0x4b00 } else { code + 1 });
    code
}

thread_local! {
    static PRESSED: RefCell<Option<Global<View>>> = const { RefCell::new(None) };
}
/// A menu that a press asks for opens next to the pressed control.
pub(super) struct Anchor;
impl Anchor {
    pub fn new(view: Option<&View>) -> Self {
        PRESSED.set(view.map(Reference::global));
        Self
    }
}
impl Drop for Anchor {
    fn drop(&mut self) {
        PRESSED.take();
    }
}
fn menu(view: &View, items: &[String], selected: Option<u16>, reply: &Once) {
    let env = view.env();
    let Some(context) = view.get_context() else {
        return answer(reply, Response::Unsupported);
    };
    let popup = PopupMenu::new_context_view_int(
        env,
        crate::typography::themed(env, context),
        view,
        Gravity::START,
    );
    let Some(menu) = popup.get_menu() else {
        return answer(reply, Response::Unsupported);
    };
    for (index, text) in items.iter().enumerate() {
        let index = index as i32;
        if let Some(item) = menu.add_int_int_int_char_sequence(0, index, index, &**text)
            && let Some(selected) = selected
        {
            item.set_checkable(true);
            item.set_checked(i32::from(selected) == index);
        }
    }
    if selected.is_some() {
        menu.set_group_checkable(0, true, true);
    }
    let picked = reply.clone();
    popup.set_on_menu_item_click_listener(PopupMenu_OnMenuItemClickListener::from_fn_local(
        env,
        move |_, item| {
            if let Some(item) = item {
                answer(&picked, Response::Index(item.get_item_id().max(0) as u16));
            }
            true
        },
    ));
    let reply = reply.clone();
    popup.set_on_dismiss_listener(PopupMenu_OnDismissListener::from_fn_local(
        env,
        move |_, _| answer(&reply, Response::Nothing),
    ));
    popup.show();
}

pub(super) fn connect(root: &FrameLayout) {
    CONTEXT.set(root.get_context().map(Reference::global));
    rnkit_platform::device::install(perform);
}
pub(super) fn finished(
    activity: &Activity,
    code: i32,
    result: i32,
    intent: Option<&Intent>,
) -> bool {
    let Some(run) = SCREENS.with_borrow_mut(|all| all.remove(&code)) else {
        return false;
    };
    run(
        activity.env(),
        activity,
        result == Activity::RESULT_OK,
        intent,
    );
    true
}
pub(super) fn granted(activity: &Activity, code: i32, results: &PrimitiveArray<i32>) {
    let ok = results
        .to_vec()
        .contains(&PackageManager::PERMISSION_GRANTED);
    allowed(activity, code, ok);
}
fn allowed(activity: &Activity, code: i32, ok: bool) {
    if let Some(run) = GRANTS.with_borrow_mut(|all| all.remove(&code)) {
        run(activity.env(), activity, ok);
    }
}

/// Who asks the system in an Activity that another app wrote around the kit.
/// That Activity would keep the answers to itself, but a fragment gets its own.
/// The Activity of the kit asks by itself, and so does any other in an app that
/// has not packaged the class.
#[allow(
    deprecated,
    reason = "androidx has another one, which not every Activity takes"
)]
fn asks(activity: &Activity) -> Option<&rnkit_android_sdk::android::app::Fragment> {
    use rnkit_android_sdk::android::app::Fragment;
    const CLASS: &str = "dev.rnkit.RnkitResults";
    if crate::activity::own(activity) {
        return None;
    }
    let env = activity.env();
    let fragments = activity.get_fragment_manager()?;
    let there = fragments.find_fragment_by_tag(CLASS);
    let fragment = there.or_else(|| {
        let new = catch(|| Fragment::instantiate_context_string(env, activity, CLASS)).ok()??;
        let change = fragments.begin_transaction()?;
        change.add_fragment_string(new, CLASS);
        change.commit_now_allowing_state_loss();
        Some(new)
    })?;
    let hear = |answer: i64, intent: Option<&Intent>| {
        let (code, result) = ((answer >> 32) as i32, answer as i32);
        with_context(|context| {
            let Some(activity) = context.as_any().cast::<Activity>() else {
                return;
            };
            // Both kinds of questions take their numbers from the same row.
            if !finished(activity, code, result, intent) {
                allowed(activity, code, result == 1);
            }
        });
    };
    let hear = BiFunction::from_fn_local(env, move |_, answer, intent| {
        if let Some(answer) = answer.and_then(|answer| answer.cast::<Long>()) {
            hear(
                answer.long_value(),
                intent.and_then(|intent| intent.cast::<Intent>()),
            );
        }
        None
    });
    fragment.as_any().cast::<Consumer>()?.accept(hear);
    Some(fragment)
}

pub(super) fn perform(request: Request, reply: Reply) {
    let context =
        CONTEXT.with_borrow(|context| context.as_ref().map(|c| attach(|env| c.get(env).global())));
    let Some(context) = context else {
        return reply(Response::Unsupported);
    };
    let reply = once(reply);
    attach(|env| {
        // Another app can be missing or refuse. That is an answer, not a crash.
        let result: Result<(), Exception> =
            catch(|| run(env, context.get(env), request, reply.clone()));
        if result.is_err() {
            answer(&reply, Response::Unsupported);
        }
    });
}

fn preferences(context: &Context) -> Option<&SharedPreferences> {
    context.get_shared_preferences("rnkit", Context::MODE_PRIVATE)
}
fn service<'a, T: Reference>(context: &'a Context, name: &str) -> Option<&'a T> {
    context.get_system_service(name)?.as_any().cast::<T>()
}

fn run(env: Env<'_>, context: &Context, request: Request, reply: Once) {
    let activity = context.as_any().cast::<Activity>();
    match request {
        Request::Copy(text) => {
            let clip = ClipData::new_plain_text(env, "", &*text);
            if let Some(board) = service::<ClipboardManager>(context, Context::CLIPBOARD_SERVICE)
                && let Some(clip) = clip
            {
                board.set_primary_clip(clip);
            }
            answer(&reply, Response::Done);
        }
        Request::Paste => {
            let text = service::<ClipboardManager>(context, Context::CLIPBOARD_SERVICE)
                .and_then(|board| board.get_primary_clip())
                .and_then(|clip| clip.get_item_at(0))
                .and_then(|item| item.coerce_to_text(context))
                .map(|text| text.to_string())
                .filter(|text| !text.is_empty());
            answer(&reply, text.map_or(Response::Nothing, Response::Text));
        }
        Request::Open(url) => {
            let intent = Intent::new_string_uri(env, Intent::ACTION_VIEW, Uri::parse(env, &*url));
            context.start_activity(intent);
            answer(&reply, Response::Done);
        }
        Request::Share(text) => {
            let intent = Intent::new_string(env, Intent::ACTION_SEND);
            intent.set_type("text/plain");
            intent.put_extra_string_string(Intent::EXTRA_TEXT, &*text);
            context.start_activity(Intent::create_chooser(env, intent, Null));
            answer(&reply, Response::Done);
        }
        req @ (Request::Save { secure: true, .. }
        | Request::Load { secure: true, .. }
        | Request::Remove { secure: true, .. }) => {
            crate::storage::perform(req, Box::new(move |result| answer(&reply, result)));
        }
        Request::Save { key, value, .. } => {
            let saved = preferences(context).and_then(|p| p.edit()).map(|edit| {
                edit.put_string(&*key, &*value);
                edit.apply();
            });
            answer(&reply, saved.map_or(Response::Denied, |()| Response::Done));
        }
        Request::Load { key, .. } => {
            let value = preferences(context)
                .and_then(|p| p.get_string(&*key, Null))
                .map(|text| text.to_string());
            answer(&reply, value.map_or(Response::Nothing, Response::Text));
        }
        Request::Remove { key, .. } => {
            if let Some(edit) = preferences(context).and_then(|p| p.edit()) {
                edit.remove(&*key);
                edit.apply();
            }
            answer(&reply, Response::Done);
        }
        Request::Choose {
            title,
            items,
            selected,
        } => {
            if let Some(view) = PRESSED.take() {
                return menu(view.get(env), &items, selected, &reply);
            }
            let list = ObjectArray::<CharSequence>::new(env, items.len());
            for (index, item) in items.iter().enumerate() {
                list.set(index, &**item);
            }
            let picked = reply.clone();
            let click = DialogInterface_OnClickListener::from_fn_local(env, move |_, dialog, n| {
                answer(&picked, Response::Index(n.max(0) as u16));
                if let Some(dialog) = dialog {
                    dialog.dismiss();
                }
            });
            let cancel = DialogInterface_OnCancelListener::from_fn_local(env, move |_, _| {
                answer(&reply, Response::Nothing)
            });
            let builder = AlertDialog_Builder::new(env, crate::typography::themed(env, context));
            if !title.is_empty() {
                builder.set_title_char_sequence(&*title);
            }
            match selected {
                Some(n) => builder
                    .set_single_choice_items_char_sequence_array_int_on_click_listener(
                        list,
                        n.into(),
                        click,
                    ),
                None => builder.set_items_char_sequence_array_on_click_listener(list, click),
            };
            builder.set_on_cancel_listener(cancel);
            builder.show();
        }
        Request::PickDate(date) => {
            let picked = reply.clone();
            let set = DatePickerDialog_OnDateSetListener::from_fn_local(
                env,
                move |_, _, year, month, day| {
                    let date = Date::new(year, month as u8 + 1, day as u8);
                    answer(&picked, Response::Date(date));
                },
            );
            let dialog = DatePickerDialog::new_context_on_date_set_listener_int_int_int(
                env,
                crate::typography::themed(env, context),
                set,
                date.year,
                i32::from(date.month) - 1,
                date.day.into(),
            );
            dialog.set_on_cancel_listener(cancelled(env, reply));
            dialog.show();
        }
        Request::PickTime(minutes) => {
            let picked = reply.clone();
            let set = TimePickerDialog_OnTimeSetListener::from_fn_local(
                env,
                move |_, _, hour, minute| {
                    answer(&picked, Response::Minutes((hour * 60 + minute) as u16));
                },
            );
            let dialog = TimePickerDialog::new_context_on_time_set_listener_int_int_boolean(
                env,
                crate::typography::themed(env, context),
                set,
                i32::from(minutes) / 60,
                i32::from(minutes) % 60,
                true,
            );
            dialog.set_on_cancel_listener(cancelled(env, reply));
            dialog.show();
        }
        Request::Toast(text) => {
            let toast = Toast::make_text_context_char_sequence_int(
                env,
                context,
                &*text,
                Toast::LENGTH_SHORT,
            );
            if let Some(toast) = toast {
                toast.show();
            }
            answer(&reply, Response::Done);
        }
        Request::Notify { title, body } => {
            permitted(env, context, activity, reply, move |env, context| {
                notify(env, context, None, &title, &body, None).is_some()
            });
        }
        Request::Notice {
            id,
            title,
            body,
            link,
            after_ms,
        } => {
            permitted(env, context, activity, reply, move |env, context| {
                if after_ms == 0 {
                    return notify(env, context, Some(&id), &title, &body, link.as_deref())
                        .is_some();
                }
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |time| time.as_millis() as u64);
                let at = i64::try_from(now.saturating_add(after_ms)).unwrap_or(i64::MAX);
                let sent =
                    crate::system::notice(env, context, "dev.rnkit.notice.PLAN", &id, |intent| {
                        intent.put_extra_string_string("title", &*title);
                        intent.put_extra_string_string("body", &*body);
                        intent.put_extra_string_string("link", link.as_deref().unwrap_or_default());
                        intent.put_extra_string_long("at", at);
                    });
                if !sent {
                    eprintln!(
                        "rnkit: add scheduled_notifications = true to [package.metadata.rnkit.permissions] in Cargo.toml"
                    );
                }
                sent
            });
        }
        Request::CancelNotice(id) => {
            crate::system::notice(env, context, "dev.rnkit.notice.CANCEL", &id, |_| {});
            if let Some(manager) =
                service::<NotificationManager>(context, Context::NOTIFICATION_SERVICE)
            {
                manager.cancel_string_int(&*id, 0);
            }
            answer(&reply, Response::Done);
        }
        Request::Splash { keep } => {
            let done = if keep {
                activity.is_some_and(crate::system::keep_splash)
            } else {
                crate::system::hide_splash(env);
                true
            };
            answer(
                &reply,
                if done {
                    Response::Done
                } else {
                    Response::Unsupported
                },
            );
        }
        Request::Settings => {
            let Some(package) = context.get_package_name() else {
                return answer(&reply, Response::Unsupported);
            };
            let page = Uri::from_parts(env, "package", package, Null);
            let intent =
                Intent::new_string_uri(env, "android.settings.APPLICATION_DETAILS_SETTINGS", page);
            context.start_activity(intent);
            answer(&reply, Response::Done);
        }
        Request::Awake(on) => {
            let Some(window) = activity.and_then(|activity| activity.get_window()) else {
                return answer(&reply, Response::Unsupported);
            };
            if on {
                window.add_flags(WindowManager_LayoutParams::FLAG_KEEP_SCREEN_ON);
            } else {
                window.clear_flags(WindowManager_LayoutParams::FLAG_KEEP_SCREEN_ON);
            }
            answer(&reply, Response::Done);
        }
        Request::Connection(known) => {
            if crate::system::watch_network(env, context) {
                rnkit_platform::device::network::wait(
                    known,
                    Box::new(move |response| answer(&reply, response)),
                );
            } else {
                answer(&reply, Response::Unsupported);
            }
        }
        Request::Allowed(permission) => {
            let Some(names) = names(env, permission) else {
                return answer(&reply, Response::Done);
            };
            let has = |name: &&str| {
                context.check_self_permission(*name) == PackageManager::PERMISSION_GRANTED
            };
            let response = if names.iter().any(has) {
                Response::Done
            } else if !names.iter().any(|name| names_permission(context, name)) {
                Response::Unsupported
            } else {
                // Android asks twice at most. In between it wants a reason
                // shown, and before the first time nothing was asked.
                let again = activity.is_some_and(|activity| {
                    names
                        .iter()
                        .any(|name| activity.should_show_request_permission_rationale(*name))
                });
                let asked = preferences(context)
                    .is_some_and(|p| p.get_boolean(&*format!("asked.{}", names[0]), false));
                if asked && !again {
                    Response::Denied
                } else {
                    Response::Nothing
                }
            };
            answer(&reply, response);
        }
        Request::PickFile { types, copy } => {
            let intent = Intent::new_string(env, Intent::ACTION_OPEN_DOCUMENT);
            intent.add_category(Intent::CATEGORY_OPENABLE);
            intent.set_type("*/*");
            if let Some(kinds) = kinds(env, &types) {
                if let [only] = &*kinds {
                    intent.set_type(&**only);
                } else {
                    let list = ObjectArray::<JavaString>::new(env, kinds.len());
                    for (n, kind) in kinds.iter().enumerate() {
                        list.set(n, &**kind);
                    }
                    intent.put_extra_string_string_array(Intent::EXTRA_MIME_TYPES, list);
                }
            }
            visit(
                activity,
                intent,
                reply,
                move |activity, ok, intent, reply| {
                    let uri = intent.filter(|_| ok).and_then(|intent| intent.get_data());
                    let reply: Reply = Box::new(move |response| answer(&reply, response));
                    match uri {
                        Some(uri) => collect(activity, uri, copy, reply),
                        None => reply(Response::Nothing),
                    }
                },
            );
        }
        // An app that names the camera permission needs it for the camera app
        // as well. Others open that app without asking.
        Request::TakePhoto
            if context.check_self_permission("android.permission.CAMERA")
                != PackageManager::PERMISSION_GRANTED
                && names_permission(context, "android.permission.CAMERA") =>
        {
            let next = reply.clone();
            allow(
                env,
                context,
                activity,
                &["android.permission.CAMERA"],
                move |env, activity, ok| {
                    let opened: Result<(), Exception> = catch(|| {
                        if ok {
                            run(env, activity.upcast(), Request::TakePhoto, next.clone());
                        }
                    });
                    if !ok || opened.is_err() {
                        answer(&next, Response::Denied);
                    }
                },
            );
        }
        Request::TakePhoto => {
            let intent = Intent::new_string(env, "android.media.action.IMAGE_CAPTURE");
            // Without a shared file the camera returns a small picture.
            screen(activity, intent, reply, |activity, ok, intent| {
                #[allow(deprecated)] // The typed call needs API 33.
                let picture = intent
                    .filter(|_| ok)
                    .and_then(|intent| intent.get_extras())
                    .and_then(|extras| extras.get_parcelable("data"))
                    .and_then(|data| data.as_any().cast::<Bitmap>());
                let Some(picture) = picture else {
                    return Response::Nothing;
                };
                let out = ByteArrayOutputStream::new(activity.env());
                picture.compress(Bitmap_CompressFormat::jpeg(activity.env()), 90, out);
                Response::File {
                    name: "photo.jpg".into(),
                    bytes: out.to_byte_array().map_or_else(Vec::new, unsigned),
                }
            });
        }
        Request::Allow(permission) => {
            let Some(names) = names(env, permission) else {
                return answer(&reply, Response::Done);
            };
            allow(env, context, activity, names, move |_, _, ok| {
                answer(&reply, if ok { Response::Done } else { Response::Denied })
            });
        }
        Request::Locate => allow(
            env,
            context,
            activity,
            &LOCATION,
            move |env, activity, ok| {
                if ok {
                    locate(env, activity.upcast(), reply)
                } else {
                    answer(&reply, Response::Denied)
                }
            },
        ),
        Request::Appearance { dark } => {
            crate::typography::DARK.set(Some(dark));
            answer(&reply, Response::Done);
        }
        // The kit keeps the time itself and never asks a platform to wait.
        Request::Wait(_) | Request::Hush(_) => answer(&reply, Response::Unsupported),
        Request::StatusBar { light, hidden } => {
            let Some(window) = activity.and_then(|activity| activity.get_window()) else {
                return answer(&reply, Response::Unsupported);
            };
            // Without a choice the letters follow the appearance: dark
            // letters on a light screen. The app can have chosen one itself.
            let dark_letters = !light.unwrap_or_else(|| {
                crate::typography::DARK.get().unwrap_or_else(|| {
                    context
                        .get_resources()
                        .and_then(|resources| resources.get_configuration())
                        .is_some_and(|config| {
                            config.ui_mode() & Configuration::UI_MODE_NIGHT_MASK
                                == Configuration::UI_MODE_NIGHT_YES
                        })
                })
            });
            if Build_VERSION::sdk_int(env) >= 30 {
                let Some(bars) = window.get_insets_controller() else {
                    return answer(&reply, Response::Unsupported);
                };
                let letters = WindowInsetsController::APPEARANCE_LIGHT_STATUS_BARS;
                bars.set_system_bars_appearance(if dark_letters { letters } else { 0 }, letters);
                let bar = WindowInsets_Type::status_bars(env);
                if hidden {
                    // A swipe from the edge shows the bar for a moment.
                    bars.set_system_bars_behavior(
                        WindowInsetsController::BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE,
                    );
                    bars.hide(bar);
                } else {
                    bars.show(bar);
                }
            } else {
                let view = window.get_decor_view();
                #[allow(deprecated)] // The way before WindowInsetsController.
                {
                    let both =
                        View::SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | View::SYSTEM_UI_FLAG_FULLSCREEN;
                    let mut flags = view.get_system_ui_visibility() & !both;
                    if dark_letters {
                        flags |= View::SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
                    }
                    if hidden {
                        flags |= View::SYSTEM_UI_FLAG_FULLSCREEN;
                    }
                    view.set_system_ui_visibility(flags);
                }
            }
            answer(&reply, Response::Done);
        }
        Request::Haptic { selection } => {
            let effect = if selection {
                HapticFeedbackConstants::CLOCK_TICK
            } else {
                HapticFeedbackConstants::KEYBOARD_TAP
            };
            // Android stays still when touch feedback is off in its settings.
            let played = activity
                .and_then(|activity| activity.get_window())
                .map(|window| window.get_decor_view())
                .is_some_and(|view| view.perform_haptic_feedback_int(effect));
            let response = if played {
                Response::Done
            } else {
                Response::Unsupported
            };
            answer(&reply, response);
        }
        Request::Authenticate(reason) => {
            #[allow(deprecated)] // Its successor needs an abstract callback class.
            let intent = service::<KeyguardManager>(context, Context::KEYGUARD_SERVICE)
                .and_then(|lock| lock.create_confirm_device_credential_intent(&*reason, Null));
            // No intent means that the device has no lock.
            let Some(intent) = intent else {
                return answer(&reply, Response::Unsupported);
            };
            screen(activity, intent, reply, |_, ok, _| {
                if ok { Response::Done } else { Response::Denied }
            });
        }
    }
}

const NOTIFICATIONS: &str = "android.permission.POST_NOTIFICATIONS";
const LOCATION: [&str; 2] = [
    "android.permission.ACCESS_FINE_LOCATION",
    "android.permission.ACCESS_COARSE_LOCATION",
];

/// None where Android does not ask for it.
fn names(env: Env<'_>, permission: Permission) -> Option<&'static [&'static str]> {
    let new = Build_VERSION::sdk_int(env) >= 33;
    Some(match permission {
        Permission::Notifications if !new => return None,
        Permission::Notifications => &[NOTIFICATIONS],
        Permission::Location => &LOCATION,
        Permission::Camera => &["android.permission.CAMERA"],
        Permission::Microphone => &["android.permission.RECORD_AUDIO"],
        Permission::Photos if new => &[
            "android.permission.READ_MEDIA_IMAGES",
            "android.permission.READ_MEDIA_VIDEO",
        ],
        Permission::Photos => &["android.permission.READ_EXTERNAL_STORAGE"],
        _ => return None,
    })
}

/// Ask for notifications where Android wants that, then show one.
fn permitted(
    env: Env<'_>,
    context: &Context,
    activity: Option<&Activity>,
    reply: Once,
    show: impl for<'a> FnOnce(Env<'a>, &'a Context) -> bool + 'static,
) {
    let response = |shown| {
        if shown {
            Response::Done
        } else {
            Response::Unsupported
        }
    };
    if Build_VERSION::sdk_int(env) < 33 {
        return attach(|env| {
            let context = context.global();
            answer(&reply, response(show(env, context.get(env))))
        });
    }
    allow(
        env,
        context,
        activity,
        &[NOTIFICATIONS],
        move |env, activity, ok| {
            answer(
                &reply,
                if ok {
                    response(show(env, activity.upcast()))
                } else {
                    Response::Denied
                },
            )
        },
    );
}

fn cancelled(env: Env<'_>, reply: Once) -> &DialogInterface_OnCancelListener {
    DialogInterface_OnCancelListener::from_fn_local(env, move |_, _: Option<&DialogInterface>| {
        answer(&reply, Response::Nothing)
    })
}

fn screen(
    activity: Option<&Activity>,
    intent: &Intent,
    reply: Once,
    read: impl for<'a> FnOnce(&'a Activity, bool, Option<&'a Intent>) -> Response + 'static,
) {
    visit(activity, intent, reply, |activity, ok, intent, reply| {
        answer(&reply, read(activity, ok, intent))
    });
}
/// Open a screen of another app. `done` answers when it has what is asked.
fn visit(
    activity: Option<&Activity>,
    intent: &Intent,
    reply: Once,
    done: impl for<'a> FnOnce(&'a Activity, bool, Option<&'a Intent>, Once) + 'static,
) {
    let Some(activity) = activity else {
        return answer(&reply, Response::Unsupported);
    };
    let code = code();
    #[allow(deprecated)] // Of the fragment, as in `asks`.
    match asks(activity) {
        Some(fragment) => fragment.start_activity_for_result(intent, code),
        None => activity.start_activity_for_result(intent, code),
    }
    let run: Screen = Box::new(move |_, activity, ok, intent| {
        done(activity, ok, intent, reply);
    });
    SCREENS.with_borrow_mut(|all| all.insert(code, run));
}

fn names_permission(context: &Context, name: &str) -> bool {
    let all = context.get_package_manager().and_then(|manager| {
        let package = context.get_package_name()?;
        let info = manager.get_package_info(package, PackageManager::GET_PERMISSIONS);
        info.ok().flatten()?.requested_permissions()
    });
    all.is_some_and(|all| {
        (0..all.len()).any(|n| all.get(n).is_some_and(|one| one.to_string() == name))
    })
}

fn allow(
    env: Env<'_>,
    context: &Context,
    activity: Option<&Activity>,
    names: &[&str],
    then: impl for<'a> FnOnce(Env<'a>, &'a Activity, bool) + 'static,
) {
    let Some(activity) = activity else { return };
    let has =
        |name: &&str| context.check_self_permission(*name) == PackageManager::PERMISSION_GRANTED;
    if names.iter().any(has) {
        return then(env, activity, true);
    }
    let list = ObjectArray::<JavaString>::new(env, names.len());
    for (index, name) in names.iter().enumerate() {
        list.set(index, *name);
    }
    if let Some(edit) = preferences(context).and_then(|p| p.edit()) {
        edit.put_boolean(&*format!("asked.{}", names[0]), true);
        edit.apply();
    }
    let code = code();
    GRANTS.with_borrow_mut(|all| all.insert(code, Box::new(then) as Granted));
    // A permission that the manifest does not name is refused at once.
    #[allow(deprecated)] // Of the fragment, as in `asks`.
    match asks(activity) {
        Some(fragment) => fragment.request_permissions(list, code),
        None => activity.request_permissions(list, code),
    }
}

/// One with an identifier replaces an earlier one that has the same.
fn notify(
    env: Env<'_>,
    context: &Context,
    id: Option<&str>,
    title: &str,
    body: &str,
    link: Option<&str>,
) -> Option<()> {
    const CHANNEL: &str = "rnkit";
    let manager = service::<NotificationManager>(context, Context::NOTIFICATION_SERVICE)?;
    let info = context.get_application_info()?;
    let label = context
        .get_package_manager()
        .map_or_else(String::new, |manager| {
            manager.get_application_label(info).to_string()
        });
    manager.create_notification_channel(NotificationChannel::new(
        env,
        CHANNEL,
        &*label,
        NotificationManager::IMPORTANCE_DEFAULT,
    ));
    // Android paints this one in a single color, so an app can name another.
    let small = || {
        let info = context
            .get_package_manager()?
            .get_application_info(context.get_package_name()?, PackageManager::GET_META_DATA)
            .ok()?;
        let icon = info
            .meta_data()?
            .get_int_string("dev.rnkit.notification_icon");
        (icon != 0).then_some(icon)
    };
    let icon = match small().unwrap_or_else(|| info.icon()) {
        0 => 0x0108_0093, // android.R.drawable.sym_def_app_icon
        icon => icon,
    };
    let builder = Notification_Builder::new_context_string(env, context, CHANNEL);
    builder.set_small_icon_int(icon);
    builder.set_content_title(title);
    builder.set_content_text(body);
    builder.set_auto_cancel(true);
    let number = code();
    if let Some(open) = crate::system::launch(env, context, link) {
        let flags = PendingIntent::FLAG_UPDATE_CURRENT | PendingIntent::FLAG_IMMUTABLE;
        builder.set_content_intent(PendingIntent::get_activity(
            env, context, number, open, flags,
        ));
    }
    match id {
        Some(id) => manager.notify_string_int_notification(id, 0, builder.build()),
        None => manager.notify_int_notification(number, builder.build()),
    }
    Some(())
}

fn locate(env: Env<'_>, context: &Context, reply: Once) {
    let Some(manager) = service::<LocationManager>(context, Context::LOCATION_SERVICE) else {
        return answer(&reply, Response::Unsupported);
    };
    let provider = ["fused", "network", "gps"]
        .into_iter()
        .find(|name| catch(|| manager.is_provider_enabled(*name)).unwrap_or(false));
    let Some(provider) = provider else {
        return answer(&reply, Response::Nothing);
    };
    fn point(place: Option<&Location>) -> Response {
        place.map_or(Response::Nothing, |place| Response::Point {
            latitude: place.get_latitude(),
            longitude: place.get_longitude(),
        })
    }
    if Build_VERSION::sdk_int(env) < 30 {
        return answer(&reply, point(manager.get_last_known_location(provider)));
    }
    let Some(executor) = context.get_main_executor() else {
        return answer(&reply, Response::Unsupported);
    };
    let found = Consumer::from_fn_local(env, move |_, place| {
        answer(
            &reply,
            point(place.and_then(|p| p.as_any().cast::<Location>())),
        )
    });
    manager.get_current_location(provider, Null, executor, found);
}

fn unsigned(bytes: &PrimitiveArray<i8>) -> Vec<u8> {
    bytes.to_vec().into_iter().map(|b| b as u8).collect()
}

/// The bytes of a stream of Java.
struct Stream(Global<InputStream>);
impl Read for Stream {
    fn read(&mut self, to: &mut [u8]) -> io::Result<usize> {
        attach(|env| {
            let part = PrimitiveArray::<i8>::new(env, to.len().min(256 * 1024));
            let read = self.0.get(env).read_byte_array(part);
            let n = read.map_err(|e| io::Error::other(format!("{e:?}")))?;
            // The end is -1.
            let n = usize::try_from(n).unwrap_or(0);
            let mut bytes = vec![0_i8; n];
            part.read(0, &mut bytes);
            for (to, from) in to.iter_mut().zip(bytes) {
                *to = from as u8
            }
            Ok(n)
        })
    }
}
impl Drop for Stream {
    fn drop(&mut self) {
        attach(|env| {
            let _ = self.0.get(env).close();
        })
    }
}

fn name_of(resolver: &ContentResolver, uri: &Uri) -> String {
    let name = catch(|| {
        let rows =
            resolver.query_uri_string_array_bundle_cancellation_signal(uri, Null, Null, Null)?;
        let name = rows.move_to_first().then(|| {
            let column = rows.get_column_index("_display_name");
            (column >= 0).then(|| rows.get_string(column)).flatten()
        });
        let name = name.flatten().map(|name| name.to_string());
        rows.close();
        name
    });
    name.ok()
        .flatten()
        .or_else(|| uri.get_last_path_segment().map(|name| name.to_string()))
        .unwrap_or_default()
}

/// Read what the person picked on a thread. Other apps can fetch it from
/// their servers first.
fn collect(activity: &Activity, uri: &Uri, copy: bool, reply: Reply) {
    let folder = activity
        .get_cache_dir()
        .and_then(|dir| dir.get_absolute_path())
        .map(|path| PathBuf::from(path.to_string()).join("rnkit-files"));
    let Some(resolver) = activity.get_content_resolver().map(Reference::global) else {
        return reply(Response::Unsupported);
    };
    if copy && folder.is_none() {
        return reply(Response::Unsupported);
    }
    let folder = folder.filter(|_| copy);
    let uri = uri.global();
    let work = move || {
        let opened = attach(|env| {
            let (resolver, uri) = (resolver.get(env), uri.get(env));
            // The file itself is much faster. A part of one is only a stream.
            let file = catch(|| resolver.open_file_descriptor(uri, "r").ok().flatten())
                .ok()
                .flatten()
                .and_then(|file| file.into_file())
                .map(Source::Open);
            let from = file.or_else(|| {
                let stream = catch(|| resolver.open_input_stream(uri).ok().flatten());
                let stream = stream.ok().flatten()?.global();
                Some(Source::Stream(Box::new(Stream(stream))))
            });
            Some((name_of(resolver, uri), from?))
        });
        opened.map_or(Response::Unsupported, |(name, from)| {
            files::collect(name, from, folder.as_deref())
        })
    };
    files::elsewhere(work, reply)
}

/// The kinds of file for the picker. Without a name for one of them the
/// picker shows every file, since it would hide those that are meant.
fn kinds(env: Env<'_>, types: &[String]) -> Option<Vec<String>> {
    let names = MimeTypeMap::get_singleton(env)?;
    let kind = |name: &String| {
        if name.contains('/') {
            return Some(name.clone());
        }
        let kind = names.get_mime_type_from_extension(&*name.to_lowercase())?;
        Some(kind.to_string())
    };
    (!types.is_empty())
        .then(|| types.iter().map(kind).collect())
        .flatten()
}
