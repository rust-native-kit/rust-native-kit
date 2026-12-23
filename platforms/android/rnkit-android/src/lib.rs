//! Two ways to show a screen on Android. [`open`] creates the views in Rust,
//! through the bindings of the platform, and is the one that can lend them
//! to an app. [`send`] passes the same commands to views that Kotlin creates.
//!
//! [`open`] needs the root view of an Activity. [`activity`] makes the
//! Activity too, as a class that Rust writes, so that the application has no
//! Kotlin of its own.
#![cfg(target_os = "android")]
use jni::{
    JNIEnv,
    errors::Result,
    objects::{JObject, JValue},
};
use rnkit_renderer::commands::{Command, encode, wire_layout};

mod accessibility;
#[cfg(all(debug_assertions, not(doctest)))]
mod tools;
pub use rnkit_android_image::image_cache;
mod activity;
#[cfg(feature = "canvas")]
mod canvas;
mod device;
mod dialog;
mod drawer;
mod environment;
#[cfg(feature = "folds")]
mod folds;
mod host;
mod system;
#[doc(hidden)]
#[cfg(feature = "ota")]
pub use host::ota_directory;
mod bounds;
mod input;
mod level;
mod motion;
mod outside;
mod pages;
mod pointer;
mod predictive;
mod press;
mod refresh;
pub mod storage;
pub use press::request_click_feedback;
mod typography;
mod views;
pub use activity::activity;
pub use device::with_context;
pub use host::{close, disconnect, open, open_url, system_back};
pub use pointer::{PointerBinding, watch_pointer};
/// The bindings that the view types in this crate come from.
pub use rnkit_android_sdk as sdk;
pub use views::{NativeExt, Views, native, native_with_cleanup};

pub fn send(
    env: &mut JNIEnv<'_>,
    target: &JObject<'_>,
    ops: &[Command],
    packed: bool,
) -> Result<()> {
    if ops.is_empty() {
        return Ok(());
    }
    if packed {
        let bytes = env.auto_local(env.byte_array_from_slice(&encode(ops))?);
        env.call_method(target, "applyPacked", "([B)V", &[JValue::Object(&bytes)])?;
        return Ok(());
    }
    for op in ops {
        let id = JValue::Long(op.id() as i64);
        match op {
            Command::Create(_, parent, kind, layout) => {
                env.call_method(
                    target,
                    "create",
                    "(IJJJJ)V",
                    &[
                        JValue::Int(
                            (if op.opcode() >= 16 {
                                (i32::from(op.opcode()) << 12) | 15
                            } else {
                                i32::from(op.opcode())
                            }) | (i32::from(layout.flags()) << 4)
                                | (i32::from(layout.fill_bits()) << 20),
                        ),
                        id,
                        JValue::Long(*parent as i64),
                        JValue::Long(wire_layout(kind, *layout) as i64),
                        JValue::Long(layout.child_word() as i64),
                    ],
                )?;
                if let rnkit_renderer::Kind::TextField(hint)
                | rnkit_renderer::Kind::TextArea(hint)
                | rnkit_renderer::Kind::SecretField(hint) = kind
                {
                    let string = env.auto_local(env.new_string(hint.as_ref())?);
                    env.call_method(
                        target,
                        "setHint",
                        "(JLjava/lang/String;)V",
                        &[id, JValue::Object(&string)],
                    )?;
                }
            }
            Command::Scroll(_, destination) => {
                env.call_method(
                    target,
                    "jump",
                    "(JJ)V",
                    &[id, JValue::Long(destination.wire())],
                )?;
            }
            Command::Translate(_, point) => {
                env.call_method(
                    target,
                    "translate",
                    "(JFF)V",
                    &[id, JValue::Float(point.x()), JValue::Float(point.y())],
                )?;
            }
            Command::Paint(_, paint) => {
                env.call_method(
                    target,
                    "setPaint",
                    "(JIII)V",
                    &[
                        id,
                        JValue::Int(paint.background.map_or(0, |c| c.argb()) as i32),
                        JValue::Int(paint.foreground.map_or(0, |c| c.argb()) as i32),
                        JValue::Int(paint.radius.into()),
                    ],
                )?;
            }
            Command::Text(_, value) => {
                let string = env.auto_local(env.new_string(value.as_ref())?);
                env.call_method(
                    target,
                    "setText",
                    "(JLjava/lang/String;)V",
                    &[id, JValue::Object(&string)],
                )?;
            }
            Command::Accessibility(_, settings) => {
                let mut strings = Vec::with_capacity(3);
                for text in [&settings.label, &settings.hint, &settings.identifier] {
                    let value = match text {
                        Some(s) => JObject::from(env.new_string(s)?),
                        None => JObject::null(),
                    };
                    strings.push(env.auto_local(value));
                }
                env.call_method(
                    target,
                    "accessibility",
                    "(JILjava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                    &[
                        id,
                        JValue::Int(settings.flags().into()),
                        JValue::Object(&strings[0]),
                        JValue::Object(&strings[1]),
                        JValue::Object(&strings[2]),
                    ],
                )?;
            }
            Command::Content(_, settings) => {
                env.call_method(
                    target,
                    "contentLayout",
                    "(JJI)V",
                    &[
                        id,
                        JValue::Long(settings.padding.word() as i64),
                        JValue::Int(settings.align as i32 | i32::from(settings.gap) << 8),
                    ],
                )?;
            }
            Command::Decoration(_, layers) => {
                let [colors, edge, options] = layers.wire();
                env.call_method(
                    target,
                    "decorate",
                    "(JJJJ)V",
                    &[
                        id,
                        JValue::Long(colors as i64),
                        JValue::Long(edge as i64),
                        JValue::Long(options as i64),
                    ],
                )?;
            }
            // The views that Kotlin makes keep the font of the system. An app
            // from `rnkit init` makes its views in Rust.
            Command::Font(..) => {}
            // The views that Kotlin makes have no pull to load again. An app
            // from `rnkit init` makes its views in Rust.
            Command::Refreshing(..) | Command::Around(..) => {}
            Command::Typography(_, style) => {
                env.call_method(
                    target,
                    "typography",
                    "(JJ)V",
                    &[id, JValue::Long(style.wire() as i64)],
                )?;
            }
            Command::Field(_, action) => {
                env.call_method(
                    target,
                    "fieldCommand",
                    "(JI)V",
                    &[id, JValue::Int(action.code().into())],
                )?;
            }
            Command::Level(_, n) => {
                env.call_method(target, "setLevel", "(JI)V", &[id, JValue::Int((*n).into())])?;
            }
            Command::Enabled(_, enabled) => {
                env.call_method(
                    target,
                    "setEnabled",
                    "(JZ)V",
                    &[id, JValue::Bool((*enabled).into())],
                )?;
            }
            Command::Show(_) => {
                env.call_method(target, "showPresentation", "(J)V", &[id])?;
            }
            Command::Remove(_) => {
                env.call_method(target, "remove", "(J)V", &[id])?;
            }
            // Panics: Kotlin cannot run a closure over a view.
            Command::Configure(..) => drop(op.opcode()),
        }
    }
    Ok(())
}
