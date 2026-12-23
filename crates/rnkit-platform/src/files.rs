//! Files that a person picks. They can be of any size, so a thread reads them
//! and the screen stays alive meanwhile.
use crate::device::{Reply, Response};
use rnkit_dispatch::Subscription;
use std::{
    cell::{Cell, RefCell},
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, SystemTime},
};

/// Work on a thread and answer on this one.
pub fn elsewhere(work: impl FnOnce() -> Response + Send + 'static, reply: Reply) {
    let result = Arc::new(Mutex::new(None));
    let signal = Rc::new(RefCell::new(None::<Subscription>));
    let (done, own) = (result.clone(), signal.clone());
    let reply = Cell::new(Some(reply));
    let subscription = Subscription::new(move || {
        let response = done.lock().ok().and_then(|mut done| done.take());
        // It holds itself until the answer is there.
        drop(own.take());
        if let Some(reply) = reply.take() {
            reply(response.unwrap_or(Response::Unsupported))
        }
    });
    let waker = subscription.waker();
    signal.replace(Some(subscription));
    /// Tells of the end also when the work panics.
    struct Told(std::task::Waker);
    impl Drop for Told {
        fn drop(&mut self) {
            self.0.wake_by_ref()
        }
    }
    std::thread::spawn(move || {
        let _told = Told(waker);
        let response = work();
        if let Ok(mut result) = result.lock() {
            *result = Some(response)
        }
    });
}

/// Where the contents of a picked file come from.
pub enum Source {
    /// A file of the person, which stays as it is.
    Path(PathBuf),
    /// A copy that the system made for the app.
    Copy(PathBuf),
    Open(File),
    Stream(Box<dyn Read + Send>),
}

/// The contents, or with a folder for it a copy whose path the app gets.
pub fn collect(name: String, from: Source, folder: Option<&Path>) -> Response {
    let taken = match folder {
        Some(folder) => copy(&name, from, folder).map(|(path, size)| Response::Copy {
            name,
            path: path.to_string_lossy().into_owned(),
            size,
        }),
        None => read(from).map(|bytes| Response::File { name, bytes }),
    };
    taken.unwrap_or_else(|error| {
        eprintln!("rnkit: the picked file could not be read: {error}");
        Response::Unsupported
    })
}

fn read(from: Source) -> io::Result<Vec<u8>> {
    match from {
        Source::Path(path) => fs::read(path),
        Source::Copy(path) => {
            let bytes = fs::read(&path);
            let _ = fs::remove_file(path);
            bytes
        }
        Source::Open(mut file) => {
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)?;
            Ok(bytes)
        }
        Source::Stream(mut stream) => {
            let mut bytes = Vec::new();
            stream.read_to_end(&mut bytes)?;
            Ok(bytes)
        }
    }
}

fn copy(name: &str, from: Source, folder: &Path) -> io::Result<(PathBuf, u64)> {
    sweep(folder);
    let folder = own_folder(folder)?;
    let to = folder.join(plain(name));
    let done = match from {
        Source::Path(path) => fs::copy(path, &to),
        Source::Copy(path) => {
            fs::rename(&path, &to).and_then(|()| fs::metadata(&to).map(|about| about.len()))
        }
        Source::Open(mut file) => File::create(&to).and_then(|mut to| io::copy(&mut file, &mut to)),
        Source::Stream(mut stream) => {
            File::create(&to).and_then(|mut to| io::copy(&mut stream, &mut to))
        }
    };
    match done {
        Ok(size) => Ok((to, size)),
        Err(error) => {
            let _ = fs::remove_dir_all(folder);
            Err(error)
        }
    }
}

/// Two files of one name get a folder each.
fn own_folder(folder: &Path) -> io::Result<PathBuf> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    fs::create_dir_all(folder)?;
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let now = now.map_or(0, |now| now.as_nanos());
    loop {
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let own = folder.join(format!("{now:x}-{next}"));
        match fs::create_dir(&own) {
            Ok(()) => return Ok(own),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
}

/// Nobody needs a copy of yesterday any more. The app moves what it keeps.
fn sweep(folder: &Path) {
    const DAY: Duration = Duration::from_secs(24 * 60 * 60);
    for old in fs::read_dir(folder).into_iter().flatten().flatten() {
        let changed = old.metadata().and_then(|about| about.modified());
        if changed.is_ok_and(|then| then.elapsed().is_ok_and(|age| age > DAY)) {
            let _ = fs::remove_dir_all(old.path());
        }
    }
}

/// Another app chooses the name, so it must not lead out of the folder.
fn plain(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    match name.trim() {
        "" | "." | ".." => "file".into(),
        name => name.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("rnkit-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_file_of_any_size_arrives_whole_on_the_thread_that_asked() {
        let folder = folder("large");
        let path = folder.join("large.bin");
        let bytes: Vec<u8> = (0..20_000_000u32).map(|n| n as u8).collect();
        fs::write(&path, &bytes).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let asked = std::thread::current().id();
        let from = path.clone();
        elsewhere(
            move || collect("large.bin".into(), Source::Path(from), None),
            Box::new(move |answer| tx.send((std::thread::current().id(), answer)).unwrap()),
        );
        let started = std::time::Instant::now();
        let (thread, answer) = loop {
            rnkit_dispatch::drain();
            if let Ok(answer) = rx.try_recv() {
                break answer;
            }
            assert!(started.elapsed().as_secs() < 20, "the file never came");
            std::thread::sleep(Duration::from_millis(2));
        };
        assert_eq!(thread, asked);
        let Response::File { name, bytes: got } = answer else {
            panic!("no file")
        };
        assert!(name == "large.bin" && got == bytes);
        assert!(path.exists(), "the file of the person stays");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_copy_keeps_its_name_and_never_leaves_the_folder() {
        let folder = folder("copy");
        let all = folder.join("copies");
        let take = |name: &str, from| collect(name.into(), from, Some(&all));
        let Response::Copy { name, path, size } =
            take("표 1.xlsx", Source::Stream(Box::new(&b"abc"[..])))
        else {
            panic!("no copy")
        };
        assert_eq!((&*name, size), ("표 1.xlsx", 3));
        assert_eq!(Path::new(&path).file_name().unwrap(), "표 1.xlsx");
        assert_eq!(fs::read(&path).unwrap(), b"abc");
        // The copy of the system moves, and the same name stands beside.
        let own = folder.join("inbox");
        fs::write(&own, b"new").unwrap();
        let Response::Copy { path: next, .. } = take("표 1.xlsx", Source::Copy(own.clone()))
        else {
            panic!("no copy")
        };
        assert!(next != path && !own.exists());
        assert_eq!(fs::read(&path).unwrap(), b"abc");
        for bad in ["../../out", "..", "", "a/b"] {
            let Response::Copy { path, .. } = take(bad, Source::Stream(Box::new(io::empty())))
            else {
                panic!("no copy")
            };
            let path = Path::new(&path);
            assert_eq!(path.parent().unwrap().parent().unwrap(), all);
        }
        // What cannot be read leaves nothing behind.
        let before = fs::read_dir(&all).unwrap().count();
        let missing = take("x", Source::Path(folder.join("missing")));
        assert_eq!(missing, Response::Unsupported);
        assert_eq!(fs::read_dir(&all).unwrap().count(), before);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_panic_is_an_answer_too() {
        let (tx, rx) = std::sync::mpsc::channel();
        elsewhere(
            || panic!("expected by the test"),
            Box::new(move |answer| tx.send(answer).unwrap()),
        );
        let started = std::time::Instant::now();
        while started.elapsed().as_secs() < 5 {
            rnkit_dispatch::drain();
            if let Ok(answer) = rx.try_recv() {
                return assert_eq!(answer, Response::Unsupported);
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        panic!("no answer")
    }
}
