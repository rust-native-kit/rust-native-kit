//! User-initiated recording of logical controls, at the game tick boundary.
//! No window hooks, raw keys, commands or persistent device identifiers.
use super::*;
use crate::{
    InputScript,
    inspect::{
        InputStep, PointerPhase, RecordedControls, RecordedDevice, RecordedViewport, ScriptPointer,
    },
    ui::Hud,
};
use std::io;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RecordingStatus {
    /// Complete fixed ticks collected. Stays constant after an interruption.
    pub ticks: u32,
    pub steps: usize,
    pub contacts: usize,
    /// Compact JSON bytes of the captured changes, including held touches.
    pub bytes: usize,
    /// Last complete tick with no held touches. Can be zero after interruption.
    pub recoverable_ticks: u32,
    /// An interrupted take cannot be exported as a successful recording.
    pub error: Option<&'static str>,
}

#[derive(Default)]
pub(super) struct Recorder {
    steps: Vec<InputStep>,
    controls: Vec<RecordedControls>,
    held: [Option<u64>; InputScript::MAX_POINTERS],
    layout: Option<RecordedViewport>,
    status: RecordingStatus,
    budget: crate::inspect::RecordingSize,
    recoverable_steps: usize,
}
type Checked<T> = Result<T, &'static str>;

impl Recorder {
    fn contact(&mut self, hud: Hud, event: PointerEvent) -> Checked<ScriptPointer> {
        let before = self.held.iter().position(|v| *v == Some(event.id));
        let (id, phase) = match event.phase {
            Contact::Down => {
                if before.is_some() {
                    return Err(
                        "A second touch started before the first ended. Restart recording.",
                    );
                }
                let id = self
                    .held
                    .iter()
                    .position(Option::is_none)
                    .ok_or("Use up to 16 simultaneous touches.")?;
                self.held[id] = Some(event.id);
                (id, PointerPhase::Down)
            }
            phase => {
                let id = before
                    .ok_or("A touch was already in progress. Release it and restart recording.")?;
                if phase == Contact::Move {
                    (id, PointerPhase::Move)
                } else {
                    self.held[id] = None;
                    (
                        id,
                        if phase == Contact::Up {
                            PointerPhase::Up
                        } else {
                            PointerPhase::Cancel
                        },
                    )
                }
            }
        };
        Ok(ScriptPointer {
            id: id as u8,
            phase,
            at: Self::anchor(hud, event.position)?,
        })
    }

    fn anchor(hud: Hud, p: Vec2) -> Checked<[f32; 2]> {
        if !p.cmpge(hud.safe.min).all() || !p.cmplt(hud.safe.max).all() {
            return Err("Touch went outside the safe area. Keep the gesture inside the game.");
        }
        // Anchor each component to its nearer safe edge, just as authored
        // negative coordinates do. Never persist the host's pointer ID.
        let a = p - hud.safe.min;
        let b = p - hud.safe.max;
        Ok(Vec2::select(a.cmple(-b), a, b).to_array())
    }

    pub(super) fn sample<S: GameScene>(&mut self, game: &SceneRunner<S>, input: Input) {
        if self.status.error.is_some() {
            return;
        }
        match self.push(game, input) {
            Ok(()) => {
                self.status.ticks += 1;
                self.status.steps = self.steps.len();
                self.status.contacts = self.held.iter().flatten().count();
                if self.status.contacts == 0 {
                    self.recoverable_steps = self.status.steps;
                    self.status.recoverable_ticks = self.status.ticks;
                }
            }
            Err(reason) => self.status.error = Some(reason),
        }
    }

    fn push<S: GameScene>(&mut self, game: &SceneRunner<S>, input: Input) -> Checked<()> {
        if self.status.ticks >= InputScript::MAX_TICKS {
            return Err("Recording reached 120,000 ticks. Start a shorter take.");
        }
        if game.pointers.stats() != PointerStats::default() {
            return Err("Pointer events were dropped. Try a shorter, slower gesture.");
        }
        if game.resumed {
            self.held.fill(None);
        }
        let events = game.pointers.events();
        let mut pointers = Vec::new();
        let mut taps = Vec::new();
        let i = game.insets;
        let viewport = (game.size != Vec2::ZERO).then_some(RecordedViewport {
            size: game.size.to_array(),
            insets: [i.left, i.top, i.right, i.bottom],
        });
        if self.status.ticks == 0 {
            self.layout = viewport;
        } else if self.layout != viewport {
            return Err("Game area changed. Keep it the same size while recording.");
        }
        if !events.is_empty() || !game.taps.is_empty() {
            if events.len() > InputScript::MAX_POINTERS {
                return Err("More than 16 pointer events in one tick. Try a slower gesture.");
            }
            let hud = Hud::new(game.size, game.insets, 1.)
                .ok_or("Set the game viewport before recording a touch.")?;
            if game.taps.len() > InputScript::MAX_POINTERS {
                return Err("More than 16 taps in a tick. Try a slower gesture.");
            }
            if game.taps.iter().copied().ne(events
                .iter()
                .filter(|p| p.phase == Contact::Down)
                .map(|p| p.position))
            {
                for &tap in &game.taps {
                    taps.push(Self::anchor(hud, tap)?);
                }
            }
            pointers.reserve_exact(events.len());
            for &event in events {
                pointers.push(self.contact(hud, event)?);
            }
        }
        let direction_pointer = game
            .direction_pointer
            .map(|id| {
                self.held
                    .iter()
                    .position(|v| *v == Some(id))
                    .map(|v| v as u8)
                    .ok_or("The movement touch could not be matched. Release and try again.")
            })
            .transpose()?;
        let a = game.actions;
        let frame = RecordedControls {
            down: a.down,
            presses: a.presses,
            releases: a.releases,
            mouse: a.mouse.to_array(),
            scroll: a.scroll.to_array(),
            look: a.look.to_array(),
            resumed: game.resumed,
            device: game.device_input.map(|d| RecordedDevice {
                direction: d.direction.to_array(),
                action: d.action,
                secondary: d.secondary,
                reset: d.reset,
            }),
            direction_pointer,
            taps,
        };
        let direction = input.direction.to_array();
        if !input.action
            && !input.secondary
            && !input.reset
            && pointers.is_empty()
            && let (Some(step), Some(previous)) = (self.steps.last_mut(), self.controls.last())
            && step.direction == direction
            && previous.held() == frame
        {
            self.status.bytes = self.budget.hold()?;
            step.ticks += 1;
            return Ok(());
        }
        if self.steps.len() >= InputScript::MAX_RECORDING_STEPS {
            return Err("Recording reached 512 input changes. Start a shorter take.");
        }
        let step = InputStep {
            ticks: 1,
            direction,
            action: input.action,
            secondary: input.secondary,
            reset: input.reset,
            pointers,
        };
        self.status.bytes = self
            .budget
            .push(S::TICK_RATE.hz(), self.layout, &step, &frame)?;
        self.steps.push(step);
        self.controls.push(frame);
        Ok(())
    }
}

impl<S: GameScene> SceneRunner<S> {
    /// Record the fixed-tick input read by this scene, starting at tick zero.
    /// No file is written until the application explicitly saves the script.
    pub fn start_recording(&mut self) -> io::Result<()> {
        if self.recording.is_some() || self.replay.is_some() {
            return Err(io::Error::other(
                "End the active recording or replay first.",
            ));
        }
        if self.tick != 0 {
            return Err(io::Error::other(
                "Start recording on a new scene before its first tick.",
            ));
        }
        self.recording = Some(Box::default());
        Ok(())
    }

    pub fn recording_status(&self) -> Option<RecordingStatus> {
        self.recording.as_deref().map(|r| r.status)
    }

    /// Finish a complete recording. An empty take, held touch or error leaves
    /// the recording in place. Release the touch and retry, or cancel.
    /// This validates the encoded size. Call outside measured update loops.
    pub fn finish_recording(&mut self) -> io::Result<InputScript> {
        let script = self.recording_snapshot()?;
        self.recording = None;
        Ok(script)
    }

    /// Validate a copy without ending the take. Useful for a paused editor.
    pub fn recording_snapshot(&self) -> io::Result<InputScript> {
        let r = self
            .recording
            .as_ref()
            .ok_or_else(|| io::Error::other("No active input recording."))?;
        if let Some(reason) = r.status.error {
            return Err(io::Error::other(reason));
        }
        if r.status.ticks == 0 {
            return Err(io::Error::other("Wait for a game tick before saving."));
        }
        if r.status.contacts > 0 {
            return Err(io::Error::other(
                "Release every touch or mouse button before saving.",
            ));
        }
        InputScript::from_recording_in(
            S::TICK_RATE.hz(),
            r.steps.clone(),
            r.controls.clone(),
            r.layout,
        )
    }
    /// Explicitly recover the completed part of an interrupted take. Never
    /// invent a release for an unfinished contact. This preserves the error
    /// on the active recorder and does not assert a complete run.
    pub fn recording_prefix(&self) -> io::Result<InputScript> {
        let r = self
            .recording
            .as_ref()
            .ok_or_else(|| io::Error::other("No active input recording."))?;
        if r.status.error.is_none() {
            return self.recording_snapshot();
        }
        let n = r.recoverable_steps;
        if n == 0 {
            return Err(io::Error::other(
                "No complete ticks before the interruption.",
            ));
        }
        InputScript::from_recording_in(
            S::TICK_RATE.hz(),
            r.steps[..n].to_vec(),
            r.controls[..n].to_vec(),
            r.layout,
        )
    }
    /// Discard this take without affecting the game or live input.
    pub fn cancel_recording(&mut self) {
        self.recording = None;
    }
}

#[cfg(test)]
mod tests;
