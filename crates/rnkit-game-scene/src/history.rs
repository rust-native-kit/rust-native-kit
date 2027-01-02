//! Transactional editor state. Only successful edits move selection or
//! replace the redo chain. Play mode receives a separate editable document.
use crate::{Edit, NodeId, SceneDocument, SceneError, SceneResult};
use std::{collections::VecDeque, path::Path};

#[derive(Clone, Copy, Debug)]
pub struct HistoryBudget {
    pub commands: usize,
    /// Sum of encoded snapshot sizes. In-memory container overhead is extra.
    pub bytes: usize,
}
impl Default for HistoryBudget {
    fn default() -> Self {
        Self {
            commands: 128,
            bytes: 32 * 1024 * 1024,
        }
    }
}
struct Snapshot {
    scene: SceneDocument,
    selected: Option<NodeId>,
    revision: u64,
    bytes: usize,
}
struct Change {
    label: String,
    state: Snapshot,
}
pub struct SceneHistory {
    current: Snapshot,
    undo: VecDeque<Change>,
    redo: VecDeque<Change>,
    budget: HistoryBudget,
    used: usize,
    saved: Option<(u64, u64)>,
    source: Option<(std::path::PathBuf, Vec<u8>)>,
    serial: u64,
    play: Option<SceneDocument>,
}
impl SceneHistory {
    /// Start from an unsaved document, such as a freshly created template.
    pub fn new(scene: SceneDocument) -> SceneResult<Self> {
        let bytes = scene.encoded_len()?;
        Ok(Self {
            current: Snapshot {
                scene,
                selected: None,
                revision: 0,
                bytes,
            },
            undo: VecDeque::new(),
            redo: VecDeque::new(),
            budget: HistoryBudget::default(),
            used: 0,
            saved: None,
            source: None,
            serial: 0,
            play: None,
        })
    }
    pub fn open(path: impl AsRef<Path>) -> SceneResult<Self> {
        let file =
            std::path::absolute(path.as_ref()).map_err(|e| SceneError::File(e.to_string()))?;
        let bytes = rnkit_game_save::read_bounded(&file, crate::MAX_SCENE_BYTES)
            .map_err(|e| SceneError::File(format!("{} ({e})", file.display())))?;
        let mut doc = Self::new(SceneDocument::parse(&bytes)?)?;
        doc.source = Some((file, bytes));
        doc.saved = Some(doc.identity());
        Ok(doc)
    }
    pub fn set_budget(&mut self, budget: HistoryBudget) {
        self.budget = budget;
        self.trim(false);
    }
    pub fn scene(&self) -> &SceneDocument {
        &self.current.scene
    }
    pub fn revision(&self) -> u64 {
        self.current.revision
    }
    pub fn selected(&self) -> Option<NodeId> {
        self.current.selected
    }
    pub fn select(&mut self, id: Option<NodeId>) -> SceneResult<()> {
        self.ensure_editable()?;
        if let Some(id) = id {
            self.current.scene.node(id)?;
        }
        self.current.selected = id;
        Ok(())
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.back().map(|v| v.label.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.redo.back().map(|v| v.label.as_str())
    }
    pub fn history_bytes(&self) -> usize {
        self.used
    }
    fn identity(&self) -> (u64, u64) {
        (self.current.revision, self.current.scene.next_id)
    }
    pub fn dirty(&self) -> bool {
        self.saved != Some(self.identity())
    }
    fn ensure_editable(&self) -> SceneResult<()> {
        if self.play.is_some() {
            Err(SceneError::EditingDuringPlay)
        } else {
            Ok(())
        }
    }
    /// Compare the original bytes while holding the scene file lock. Saving
    /// an untitled document or saving as a new name requires a fresh path.
    pub fn save(&mut self, path: impl AsRef<Path>) -> SceneResult<()> {
        self.ensure_editable()?;
        let path =
            std::path::absolute(path.as_ref()).map_err(|e| SceneError::File(e.to_string()))?;
        let bytes = self.current.scene.bytes()?;
        let expected = self
            .source
            .as_ref()
            .filter(|(p, _)| *p == path)
            .map(|(_, b)| b.as_slice());
        rnkit_game_save::checked_replace_if(&path, &bytes, crate::MAX_SCENE_BYTES, expected, |b| {
            SceneDocument::parse(b)
                .map(|_| ())
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
        })
        .map_err(|e| SceneError::File(format!("{} ({e})", path.display())))?;
        self.source = Some((path, bytes));
        self.saved = Some(self.identity());
        Ok(())
    }
    /// Restore an autosave without discarding the original version on disk.
    /// Recovered changes participate in ordinary undo and cannot recycle IDs.
    pub fn restore(&mut self, mut recovery: SceneDocument) -> SceneResult<()> {
        self.ensure_editable()?;
        recovery.next_id = recovery.next_id.max(self.current.scene.next_id);
        self.edit("Recover scene", |edit| {
            edit.doc = recovery;
            edit.select(None);
            Ok(())
        })
    }
    pub fn edit<T>(
        &mut self,
        label: impl Into<String>,
        f: impl FnOnce(&mut Edit) -> SceneResult<T>,
    ) -> SceneResult<T> {
        self.ensure_editable()?;
        let label = label.into();
        if label.len() > 256 {
            return Err(SceneError::Name);
        }
        let (scene, selected, result, bytes) =
            self.current.scene.modified(self.current.selected, f)?;
        if self.current.scene == scene {
            self.current.selected = selected;
            return Ok(result);
        }
        self.serial = self.serial.checked_add(1).ok_or(SceneError::InvalidIds)?;
        let next = Snapshot {
            scene,
            selected,
            bytes,
            revision: self.serial,
        };
        let state = std::mem::replace(&mut self.current, next);
        for r in self.redo.drain(..) {
            self.used -= r.state.bytes;
        }
        self.used += state.bytes;
        self.undo.push_back(Change { label, state });
        self.trim(false);
        Ok(result)
    }
    fn trim(&mut self, preserve_redo: bool) {
        while self.used > self.budget.bytes
            || self.undo.len() + self.redo.len() > self.budget.commands
        {
            let item = if preserve_redo {
                self.undo.pop_front().or_else(|| self.redo.pop_front())
            } else {
                self.redo.pop_front().or_else(|| self.undo.pop_front())
            };
            let Some(item) = item else {
                break;
            };
            self.used -= item.state.bytes;
        }
    }
    pub fn undo(&mut self) -> SceneResult<()> {
        self.swap(false)
    }
    pub fn redo(&mut self) -> SceneResult<()> {
        self.swap(true)
    }
    fn swap(&mut self, redo: bool) -> SceneResult<()> {
        self.ensure_editable()?;
        let (source, dest) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let Some(mut change) = source.pop_back() else {
            return Err(SceneError::EmptyHistory);
        };
        self.used -= change.state.bytes;
        // A branch made after an undo must not reuse an abandoned NodeId.
        let previous = change.state.scene.next_id;
        let next = previous.max(self.current.scene.next_id);
        if next != previous {
            change.state.scene.next_id = next;
            change.state.bytes += (next.ilog10() - previous.ilog10()) as usize;
        }
        std::mem::swap(&mut self.current, &mut change.state);
        self.used += change.state.bytes;
        dest.push_back(change);
        self.trim(!redo);
        Ok(())
    }

    /// Repeated requests to play are idempotent. The source document,
    /// selection, history and dirty bit remain intact through stop.
    pub fn start_play(&mut self) -> &mut SceneDocument {
        self.play.get_or_insert_with(|| self.current.scene.clone())
    }
    pub fn playing(&self) -> Option<&SceneDocument> {
        self.play.as_ref()
    }
    pub fn stop_play(&mut self) {
        self.play = None;
    }
}
