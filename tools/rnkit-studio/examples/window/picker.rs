//! Isolated host for the import workflow. Only this smoke-test process
//! installs a fixture picker. Never select a real user file.
use super::{silence, viewport::Snapshot};
use anyhow::{Result, ensure};
use objc2_app_kit::NSWindow;
use rnkit_platform::device::{self, Request, Response};
use std::{cell::RefCell, path::Path};
use tempfile::TempDir;

thread_local! {
    static NEXT: RefCell<Option<Response>> = const { RefCell::new(None) };
}

fn supply(response: Response) {
    NEXT.with_borrow_mut(|r| *r = Some(response));
    device::install(|request, reply| match request {
        Request::PickFile { types, copy: true }
            if types == ["png", "jpg", "jpeg", "webp", "glb", "wav", "ogg"] =>
        {
            reply(
                NEXT.with_borrow_mut(Option::take)
                    .unwrap_or(Response::Nothing),
            );
        }
        _ => reply(Response::Unsupported),
    });
}

enum Step {
    Native,
    WaitNative,
    Cancel,
    Select,
    Wait,
    Done,
}
pub struct Picker {
    dir: TempDir,
    step: Step,
}
impl Picker {
    pub fn new(native: bool) -> Result<Self> {
        let dir = tempfile::tempdir()?;
        silence::write(dir.path())?;
        Ok(Self {
            dir,
            step: if native { Step::Native } else { Step::Cancel },
        })
    }
    /// Some(true) asks the existing hit test to click Add asset. Some(false)
    /// waits for an asynchronous result. None resumes inspector checks.
    pub fn advance(
        &mut self,
        window: &NSWindow,
        s: &Snapshot,
        root: &Path,
    ) -> Result<Option<bool>> {
        let list = root.join("assets.json");
        match self.step {
            Step::Native => {
                self.step = Step::WaitNative;
                Ok(Some(true))
            }
            Step::WaitNative => {
                let Some(sheet) = window.attachedSheet() else {
                    return Ok(Some(false));
                };
                window.endSheet_returnCode(&sheet, 0);
                println!("Cancelled the Studio window's native picker sheet.");
                self.step = Step::Cancel;
                Ok(Some(false))
            }
            Step::Cancel => {
                if window.attachedSheet().is_some() {
                    return Ok(Some(false));
                }
                ensure!(
                    !list.exists() && !s.importing,
                    "Picker cancellation created an asset"
                );
                supply(Response::Nothing);
                self.step = Step::Select;
                Ok(Some(true))
            }
            Step::Select => {
                ensure!(
                    NEXT.with_borrow(Option::is_none),
                    "Add asset did not request a WAV/Ogg copy"
                );
                ensure!(
                    !list.exists() && !s.importing && s.library.clips.is_empty(),
                    "Cancelled picker changed project"
                );
                let file = self.dir.path().join("silent.wav");
                supply(Response::Copy {
                    name: "Picked Bell.wav".into(),
                    size: file.metadata()?.len(),
                    path: file.to_string_lossy().to_string(),
                });
                self.step = Step::Wait;
                Ok(Some(true))
            }
            Step::Wait => {
                if s.importing || s.library.clips.is_empty() {
                    return Ok(Some(false));
                }
                ensure!(
                    s.library.clips == ["audio.picked-bell"] && list.is_file() && !s.dirty,
                    "Adding a clip altered the scene or library incorrectly"
                );
                println!(
                    "Passed picker cancellation, fixture copy, validation and library reload."
                );
                self.step = Step::Done;
                Ok(None)
            }
            Step::Done => Ok(None),
        }
    }
}
