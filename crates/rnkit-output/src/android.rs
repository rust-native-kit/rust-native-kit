//! The print manager takes the file, a provider lends pictures to the
//! clipboard, and `PixelCopy` reads the window with all that is drawn in it.
use crate::{OutputError, Picture, slot::slot};
use rnkit_android_sdk::{
    Env, Global, ObjectArray, PrimitiveArray, Reference,
    android::{
        app::Activity,
        content::{ClipData, ClipboardManager, Context},
        graphics::{
            Bitmap, Bitmap_CompressFormat, Bitmap_Config, BitmapFactory, BitmapFactory_Options,
            pdf::PdfRenderer,
        },
        net::Uri,
        os::{CancellationSignal, Handler, Looper, ParcelFileDescriptor},
        print::{
            PageRange, PrintDocumentAdapter, PrintDocumentAdapter_WriteResultCallback,
            PrintDocumentInfo, PrintDocumentInfo_Builder, PrintManager,
        },
        view::{PixelCopy, PixelCopy_OnPixelCopyFinishedListener as Copied},
    },
    attach, extend_local,
    java::{io::ByteArrayOutputStream, lang::Runnable},
};
use rust_native::android::with_context;
use std::{
    cell::Cell,
    fs::File,
    io::{Read, Write},
    os::fd::{FromRawFd, IntoRawFd},
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicU32, Ordering},
    thread,
    time::{Duration, SystemTime},
};

const AUTHORITY: &str = ".rnkit.pictures";
/// The most pixels on a side that a picture of the clipboard keeps.
const MOST: i32 = 4096;

fn failed(why: &str) -> OutputError {
    OutputError::Failed(why.into())
}
fn with_activity<T>(read: impl FnOnce(&Activity) -> T) -> Result<T, OutputError> {
    let read = |context: &Context| {
        let activity = context.as_any().cast::<Activity>()?;
        (!activity.is_finishing() && !activity.is_destroyed()).then(|| read(activity))
    };
    with_context(read).flatten().ok_or(OutputError::Unsupported)
}
/// Do something on another thread, so that the screen goes on.
async fn away<T: Send + 'static>(
    run: impl FnOnce() -> Result<T, OutputError> + Send + 'static,
) -> Result<T, OutputError> {
    let (tell, hear) = slot();
    thread::Builder::new()
        .name("rnkit-output".into())
        .spawn(move || tell.tell(run()))
        .map_err(|e| failed(&e.to_string()))?;
    hear.await.unwrap_or(Err(OutputError::Unsupported))
}

// ----- the printer

fn pages(env: Env<'_>, file: File) -> Option<i32> {
    let file = ParcelFileDescriptor::adopt_fd(env, file.into_raw_fd())?;
    // It says no to a file with a password, which can still be printed.
    let Ok(document) = PdfRenderer::new(env, file) else {
        let _ = file.close();
        return None;
    };
    let pages = document.get_page_count();
    document.close();
    Some(pages)
}
/// Give the whole file to the printer. The system takes the pages it wants out
/// of it.
fn hand_over(from: &Path, to: File, stop: &Global<CancellationSignal>) -> std::io::Result<bool> {
    let (mut from, mut to) = (File::open(from)?, to);
    let mut part = vec![0; 1 << 16];
    loop {
        if attach(|env| stop.get(env).is_canceled()) {
            return Ok(false);
        }
        match from.read(&mut part)? {
            0 => return Ok(true),
            n => to.write_all(&part[..n])?,
        }
    }
}
fn write(path: PathBuf, to: File, stop: Global<CancellationSignal>, tell: Global<Answer>) {
    let written = hand_over(&path, to, &stop);
    attach(|env| {
        let tell = tell.get(env);
        match written {
            Ok(true) => {
                let all = ObjectArray::<PageRange>::new(env, 1);
                all.set(0, PageRange::all_pages(env));
                tell.on_write_finished(all);
            }
            Ok(false) => tell.on_write_cancelled(),
            Err(why) => tell.on_write_failed(why.to_string().as_str()),
        }
    });
}
type Answer = PrintDocumentAdapter_WriteResultCallback;
struct Job {
    name: String,
    path: PathBuf,
    pages: i32,
    /// Answers when the system is done with the file.
    done: Cell<Option<Box<dyn FnOnce()>>>,
}
fn adapter<'env>(env: Env<'env>, job: Job) -> &'env PrintDocumentAdapter {
    let class = extend_local::<PrintDocumentAdapter, Job>(env, |class| {
        class.on_layout(|job, this, old, new, stop, tell, _| {
            let Some(tell) = tell else { return };
            if stop.is_some_and(CancellationSignal::is_canceled) {
                return tell.on_layout_cancelled();
            }
            let info = PrintDocumentInfo_Builder::new(this.env(), job.name.as_str())
                .set_content_type(PrintDocumentInfo::CONTENT_TYPE_DOCUMENT)
                .set_page_count(job.pages)
                .build();
            let same = match (old, new) {
                (Some(old), Some(new)) => new.equals(old),
                _ => false,
            };
            tell.on_layout_finished(info, !same);
        });
        class.on_write(|job, _, _, to, stop, tell| {
            let (Some(to), Some(stop), Some(tell)) = (to, stop, tell) else {
                return;
            };
            // SAFETY: The descriptor is ours from here on, and is closed with the file.
            let to = unsafe { File::from_raw_fd(to.detach_fd()) };
            let (path, stop, tell) = (job.path.clone(), stop.global(), tell.global());
            thread::spawn(move || write(path, to, stop, tell));
        });
        class.on_finish(|job, _| {
            if let Some(done) = job.done.take() {
                done();
            }
        });
    });
    class.new(env, job)
}
pub(crate) async fn print(name: String, path: String) -> Result<(), OutputError> {
    let path = PathBuf::from(path);
    let there = path.clone();
    let pages = away(move || {
        let file = File::open(&there).map_err(|e| failed(&e.to_string()))?;
        Ok(attach(|env| pages(env, file)))
    });
    let pages = pages.await?;
    let (tell, done) = slot();
    with_activity(|activity| {
        let env = activity.env();
        let manager = activity.get_system_service(Context::PRINT_SERVICE);
        let manager = manager.and_then(|m| m.as_any().cast::<PrintManager>());
        let manager = manager.ok_or(OutputError::Unsupported)?;
        let job = Job {
            name: name.clone(),
            path,
            pages: pages.unwrap_or(PrintDocumentInfo::PAGE_COUNT_UNKNOWN),
            done: Cell::new(Some(Box::new(move || tell.tell(())))),
        };
        manager.print(name.as_str(), adapter(env, job), rnkit_android_sdk::Null);
        Ok(())
    })??;
    done.await.ok_or(OutputError::Unsupported)
}

// ----- the clipboard

fn clipboard(context: &Context) -> Option<&ClipboardManager> {
    let board = context.get_system_service(Context::CLIPBOARD_SERVICE)?;
    board.as_any().cast::<ClipboardManager>()
}
fn authority(context: &Context) -> Option<String> {
    Some(context.get_package_name()?.to_string() + AUTHORITY)
}

/// Pictures stay for a day, since nobody tells when the clipboard is done.
fn keep(folder: &Path, png: &[u8]) -> std::io::Result<String> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    const DAY: Duration = Duration::from_secs(24 * 60 * 60);
    std::fs::create_dir_all(folder)?;
    for old in std::fs::read_dir(folder)?.flatten() {
        let age = old.metadata().and_then(|data| data.modified());
        let age = age.ok().and_then(|time| time.elapsed().ok());
        if age.is_some_and(|age| age > DAY) {
            let _ = std::fs::remove_file(old.path());
        }
    }
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let now = now.unwrap_or_default().as_millis();
    let name = format!("{now}-{}.png", NEXT.fetch_add(1, Ordering::Relaxed));
    std::fs::write(folder.join(&name), png)?;
    Ok(name)
}
pub(crate) async fn copy(png: Vec<u8>, _: f32) -> Result<(), OutputError> {
    let place = with_context(|context| {
        let authority = authority(context)?;
        // An app that another tool built may have no such provider.
        context
            .get_package_manager()?
            .resolve_content_provider(authority.as_str(), 0)?;
        let cache = context.get_cache_dir()?.get_absolute_path()?;
        Some((
            authority,
            Path::new(&cache.to_string()).join("rnkit-pictures"),
        ))
    });
    let (authority, folder) = place.flatten().ok_or(OutputError::Unsupported)?;
    let name = away(move || keep(&folder, &png).map_err(|e| failed(&e.to_string()))).await?;
    let copied = with_context(|context| {
        let env = context.env();
        let uri = Uri::parse(env, format!("content://{authority}/{name}").as_str())?;
        let clip = ClipData::new_uri(env, context.get_content_resolver(), "PNG", uri)?;
        clipboard(context)?.set_primary_clip(clip);
        Some(())
    });
    copied.flatten().ok_or(OutputError::Unsupported)
}
pub(crate) async fn paste() -> Result<Option<Picture>, OutputError> {
    let there = with_context(|context| {
        let clip = clipboard(context)?.get_primary_clip()?;
        let uri = (clip.get_item_count() > 0)
            .then(|| clip.get_item_at(0))
            .flatten()?
            .get_uri()?;
        if uri.get_scheme()?.to_string() != "content" {
            return None;
        }
        let resolver = context.get_content_resolver()?;
        // It can be a file of any kind.
        let kind = resolver.get_type(uri)?.to_string();
        let own = uri.get_authority().map(|a| a.to_string()) == authority(context);
        kind.starts_with("image/")
            .then(|| (resolver.global(), uri.global(), own))
    });
    let Some((resolver, uri, own)) = there.flatten() else {
        return Ok(None);
    };
    let picture = away(move || {
        attach(|env| {
            let file = resolver
                .get(env)
                .open_file_descriptor(uri.get(env), "r")
                .map_err(|e| failed(&e.to_string()))?
                .ok_or_else(|| failed("the picture is gone"))?;
            // SAFETY: The descriptor is ours from here on, and is closed with the file.
            let mut file = unsafe { File::from_raw_fd(file.detach_fd()) };
            let mut data = Vec::new();
            file.read_to_end(&mut data)
                .map_err(|e| failed(&e.to_string()))?;
            let map = read(env, &data).ok_or_else(|| failed("the picture cannot be read"))?;
            write_png(env, map, own)
        })
    });
    picture.await.map(Some)
}
fn read<'a>(env: Env<'a>, data: &[u8]) -> Option<&'a Bitmap> {
    let bytes = PrimitiveArray::<i8>::new(env, data.len());
    // SAFETY: Both are bytes; Java only gives theirs a sign.
    bytes.write(0, unsafe {
        std::slice::from_raw_parts(data.as_ptr().cast(), data.len())
    });
    let options = BitmapFactory_Options::new(env);
    let long = data.len() as i32;
    let read = || {
        BitmapFactory::decode_byte_array_byte_array_int_int_options(env, bytes, 0, long, options)
    };
    options.set_in_just_decode_bounds(true);
    read();
    let longest = options.out_width().max(options.out_height());
    if longest <= 0 {
        return None;
    }
    options.set_in_just_decode_bounds(false);
    let mut less = 1;
    while longest / less > MOST {
        less *= 2;
    }
    options.set_in_sample_size(less);
    options.set_in_scaled(false);
    read()
}
/// The bitmap is gone after this.
fn write_png(env: Env<'_>, map: &Bitmap, own: bool) -> Result<Picture, OutputError> {
    let (width, height) = (map.get_width() as u32, map.get_height() as u32);
    let to = ByteArrayOutputStream::new(env);
    let written = map.compress(Bitmap_CompressFormat::png(env), 100, to);
    map.recycle();
    let bytes = written.then(|| to.to_byte_array()).flatten();
    let bytes = bytes.ok_or_else(|| failed("the picture could not be written"))?;
    let png = bytes.to_vec().into_iter().map(|b| b as u8).collect();
    Ok(Picture {
        png,
        width,
        height,
        own,
    })
}

// ----- the screen

pub(crate) async fn screen() -> Result<Picture, OutputError> {
    let (tell, frames) = slot();
    with_activity(|activity| {
        let window = activity.get_window().ok_or(OutputError::Unsupported)?;
        let decor = window.get_decor_view();
        // A menu that asked for it goes first, and with the second frame the
        // window is drawn without it.
        let tell = Rc::new(tell);
        let first = Runnable::from_fn_local(decor.env(), {
            let decor = decor.global();
            move |this| {
                let tell = tell.clone();
                let second = Runnable::from_fn_local(this.env(), move |_| tell.tell(()));
                decor.get(this.env()).post_on_animation(second);
            }
        });
        decor.post_on_animation(first);
        Ok(())
    })??;
    frames.await.ok_or(OutputError::Unsupported)?;
    let (tell, copied) = slot();
    let map = with_activity(|activity| {
        let env = activity.env();
        let window = activity.get_window().ok_or(OutputError::Unsupported)?;
        let decor = window.get_decor_view();
        let (width, height) = (decor.get_width(), decor.get_height());
        let looper = Looper::get_main_looper(env).ok_or(OutputError::Unsupported)?;
        if width <= 0 || height <= 0 {
            return Err(OutputError::Unsupported);
        }
        let map =
            Bitmap::create_bitmap_int_int_config(env, width, height, Bitmap_Config::argb_8888(env));
        let heard = Copied::from_fn_local(env, move |_, result| {
            tell.tell(result == PixelCopy::SUCCESS)
        });
        let handler = Handler::new_looper(env, looper);
        PixelCopy::request_window_bitmap_on_pixel_copy_finished_listener_handler(
            env, window, map, heard, handler,
        );
        Ok(map.global())
    })??;
    if copied.await != Some(true) {
        return Err(failed("the screen could not be read"));
    }
    away(move || attach(|env| write_png(env, map.get(env), false))).await
}
