//! Bounded fixed-tick input. This module is shared by the command-line
//! tools and the runtime and never needs a renderer or a device.
use super::{CaptureRequest, RecordedControls, RecordedViewport, Trace};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, io, path::Path};

fn invalid(reason: impl ToString) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason.to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PointerPhase {
    Down,
    Move,
    Up,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptPointer {
    pub id: u8,
    pub phase: PointerPhase,
    /// Logical safe-area coordinates. Negative components count from
    /// the far edge, e.g. [-50, -50] for the lower right.
    pub at: [f32; 2],
}

fn centered(v: &[f32; 2]) -> bool {
    *v == [0., 0.]
}

/// Hold the direction throughout this step. Edges and contacts occur once,
/// at the start. Omitted input returns to neutral.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputStep {
    pub ticks: u32,
    #[serde(default, skip_serializing_if = "centered")]
    pub direction: [f32; 2],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub action: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub secondary: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reset: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pointers: Vec<ScriptPointer>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    hz: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    repeat: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    viewport: Option<RecordedViewport>,
    steps: Vec<InputStep>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    recording: Vec<RecordedControls>,
}

/// Track the exact compact JSON budget for an in-progress v2 recording.
/// Counting a new step takes linear time in that step only. Holding an
/// unchanged step only checks for a change in the number of decimal digits.
#[derive(Clone, Copy, Default, Debug)]
pub struct RecordingSize {
    bytes: usize,
    last_ticks: u32,
}

#[derive(Default)]
struct ByteCount(usize);
impl io::Write for ByteCount {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 += bytes.len();
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl RecordingSize {
    /// Append one change without allocating a temporary buffer or
    /// serializing earlier ticks. Leave the previous count on error.
    pub fn push(
        &mut self,
        hz: u32,
        viewport: Option<RecordedViewport>,
        step: &InputStep,
        frame: &RecordedControls,
    ) -> Result<usize, &'static str> {
        if !frame.valid()
            || !step
                .direction
                .into_iter()
                .all(|n| (-1.0..=1.0).contains(&n))
            || step.direction[0] * step.direction[0] + step.direction[1] * step.direction[1]
                > 1.00001
        {
            return Err("Input outside recording range. Check movement and pointer deltas.");
        }
        let mut count = ByteCount(self.bytes);
        if self.bytes == 0 {
            if viewport.is_some_and(|v| !v.valid()) {
                return Err("Game area exceeds 65536 points. Use a smaller viewport.");
            }
            let header = Document {
                version: 2,
                hz,
                repeat: false,
                viewport,
                steps: Vec::new(),
                recording: Vec::new(),
            };
            serde_json::to_writer(&mut count, &header).map_err(|_| "Invalid recording header.")?;
            // serde omits this field until there is at least one change.
            count.0 += br#","recording":[]"#.len();
        } else {
            count.0 += 2; // one comma in each array
        }
        serde_json::to_writer(&mut count, step).map_err(|_| "Invalid recording step.")?;
        serde_json::to_writer(&mut count, frame).map_err(|_| "Invalid game actions.")?;
        self.commit(count.0, step.ticks)
    }
    /// Extend the latest step by one fixed tick.
    pub fn hold(&mut self) -> Result<usize, &'static str> {
        if self.last_ticks == 0 || self.last_ticks >= InputScript::MAX_TICKS {
            return Err("Cannot extend this input step.");
        }
        let next = self.last_ticks + 1;
        let extra = usize::from(matches!(next, 10 | 100 | 1000 | 10000 | 100000));
        self.commit(self.bytes + extra, next)
    }
    fn commit(&mut self, bytes: usize, ticks: u32) -> Result<usize, &'static str> {
        if bytes > InputScript::MAX_RECORDING_BYTES {
            return Err("Recording reached 24 KiB. Start another take.");
        }
        self.bytes = bytes;
        self.last_ticks = ticks;
        Ok(bytes)
    }
}

/// Validated and immutable. Use [Self::parse] for embedded input and
/// [Self::open] to load a short development script from disk.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(transparent)]
pub struct InputScript {
    doc: Document,
    #[serde(skip)]
    ticks: u32,
}

impl InputScript {
    /// Authored v1 documents retain their original size and step limits.
    pub const MAX_BYTES: usize = 3072;
    pub const MAX_RECORDING_BYTES: usize = 24 * 1024;
    pub const MAX_RECORDING_STEPS: usize = 512;
    pub const MAX_TICKS: u32 = 120_000;
    pub const MAX_STEPS: usize = 64;
    pub const MAX_POINTERS: usize = 16;

    pub fn hz(&self) -> u32 {
        self.doc.hz
    }
    pub fn ticks(&self) -> u32 {
        self.ticks
    }
    pub fn repeats(&self) -> bool {
        self.doc.repeat
    }
    pub fn steps(&self) -> &[InputStep] {
        &self.doc.steps
    }
    /// True for recorded input with separate device and logical action state.
    pub fn is_recording(&self) -> bool {
        self.doc.version == 2
    }
    /// Original logical size for headless replay. A native view keeps its own layout.
    pub fn viewport(&self) -> Option<RecordedViewport> {
        self.doc.viewport
    }
    pub fn controls(&self, step: usize) -> Option<&RecordedControls> {
        self.doc.recording.get(step)
    }

    /// Assemble and validate an exact, single-run recording from fixed ticks.
    /// Most applications call SceneRunner::start_recording instead.
    pub fn from_recording(
        hz: u32,
        steps: Vec<InputStep>,
        recording: Vec<RecordedControls>,
    ) -> io::Result<Self> {
        Self::from_recording_in(hz, steps, recording, None)
    }
    /// Build a recording whose simulation can restore its original layout.
    pub fn from_recording_in(
        hz: u32,
        steps: Vec<InputStep>,
        recording: Vec<RecordedControls>,
        viewport: Option<RecordedViewport>,
    ) -> io::Result<Self> {
        Self::validate(Document {
            version: 2,
            viewport,
            hz,
            repeat: false,
            steps,
            recording,
        })
    }
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let bytes = rnkit_game_save::read_bounded(path, Self::MAX_RECORDING_BYTES)?;
        Self::parse(&bytes)
    }
    pub fn parse(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() > Self::MAX_RECORDING_BYTES {
            return Err(invalid(
                "input recording exceeds 24 KiB. Record a shorter sequence.",
            ));
        }
        // Reject duplicate fields, including inside a pointer. Decode the
        // document again for serde's original line and column diagnostics.
        let raw = rnkit_game_save::unique_json(bytes).map_err(invalid)?;
        let doc: Document = serde_json::from_slice(bytes).map_err(invalid)?;
        if doc.version == 1 {
            if bytes.len() > Self::MAX_BYTES {
                return Err(invalid("input script exceeds 3072 bytes"));
            }
            if raw.get("viewport").is_some() {
                return Err(invalid("version 1 has no viewport field"));
            }
            if raw.get("recording").is_some() {
                return Err(invalid("version 1 has no recording field"));
            }
        }
        Self::validate(doc)
    }

    fn validate(doc: Document) -> io::Result<Self> {
        if !(1..=1_000_000_000).contains(&doc.hz) {
            return Err(invalid("use a positive simulation hz up to 1000000000"));
        }
        let (max_steps, max_bytes) = match doc.version {
            1 => (Self::MAX_STEPS, Self::MAX_BYTES),
            2 => {
                if doc.viewport.is_some_and(|v| !v.valid()) {
                    return Err(invalid(
                        "viewport needs dimensions up to 65536 and insets that leave a nonempty safe area",
                    ));
                }
                if doc.recording.len() != doc.steps.len() {
                    return Err(invalid("version 2 needs one recording entry per step"));
                }
                (Self::MAX_RECORDING_STEPS, Self::MAX_RECORDING_BYTES)
            }
            _ => return Err(invalid("use input script version 1 or recording version 2")),
        };
        if !(1..=max_steps).contains(&doc.steps.len()) {
            return Err(invalid(format!("expected 1 to {max_steps} input steps")));
        }
        let mut ticks = 0u32;
        let mut held = BTreeSet::new();
        for (i, step) in doc.steps.iter().enumerate() {
            if !(1..=Self::MAX_TICKS - ticks).contains(&step.ticks) {
                return Err(invalid(format!(
                    "steps[{i}].ticks must be positive and the cycle must fit in 120000 ticks"
                )));
            }
            ticks += step.ticks;
            if !step.direction.iter().all(|x| (-1.0..=1.0).contains(x)) {
                return Err(invalid(format!(
                    "steps[{i}].direction needs two axes in -1..=1"
                )));
            }
            let controls = doc.recording.get(i);
            if let Some(frame) = controls {
                if !frame.valid()
                    || step.direction[0] * step.direction[0] + step.direction[1] * step.direction[1]
                        > 1.00001
                {
                    return Err(invalid(format!(
                        "recording[{i}] needs normalized movement, axes in -1..=1 and finite deltas up to 65536."
                    )));
                }
                if frame.resumed {
                    held.clear();
                }
            }
            if step.pointers.len() > Self::MAX_POINTERS {
                return Err(invalid(format!(
                    "steps[{i}].pointers allows up to 16 events"
                )));
            }
            for (n, event) in step.pointers.iter().enumerate() {
                let id = event.id;
                let valid = match event.phase {
                    PointerPhase::Down => held.insert(id) && held.len() <= Self::MAX_POINTERS,
                    PointerPhase::Move => held.contains(&id),
                    PointerPhase::Up | PointerPhase::Cancel => held.remove(&id),
                };
                if !valid {
                    return Err(invalid(format!(
                        "steps[{i}].pointers[{n}] invalid {:?} for id {id}. Pair down with up or cancel, keeping at most 16 active touches.",
                        event.phase
                    )));
                }
                if !event.at.iter().all(|p| p.is_finite() && p.abs() <= 65536.) {
                    return Err(invalid(format!(
                        "steps[{i}].pointers[{n}].at exceeds 65536 logical points"
                    )));
                }
            }
            if let Some(id) = controls.and_then(|v| v.direction_pointer)
                && !held.contains(&id)
            {
                return Err(invalid(format!(
                    "recording[{i}] movement pointer {id} isn't down."
                )));
            }
        }
        if !held.is_empty() {
            return Err(invalid(format!(
                "finish these pointer IDs with up or cancel before the end of the script: {held:?}"
            )));
        }
        if serde_json::to_vec(&doc)?.len() > max_bytes {
            return Err(invalid(format!(
                "encoded script exceeds {max_bytes} bytes. Use a shorter input sequence."
            )));
        }
        Ok(Self { doc, ticks })
    }

    pub fn check_rate(&self, hz: u32) -> io::Result<()> {
        if hz != self.hz() {
            return Err(invalid(format!(
                "input script hz is {} but this game uses {hz} ticks/s. Match game.json simulation_hz, not the display rate.",
                self.hz()
            )));
        }
        Ok(())
    }
}

/// Input actually supplied to the measured game. Stops at the last measured
/// tick, before optional GPU readbacks. No wall-clock or personal input.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputReport {
    pub hz: u32,
    pub ticks: u64,
    pub movement_ticks: u64,
    pub actions: u64,
    pub secondary: u64,
    pub resets: u64,
    pub pointers: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl InputReport {
    /// One machine-readable record of a headless replay. Pass the game's
    /// final named counters to compare outcomes in CI or the RNKit CLI.
    pub fn encode_with_counters(&self, counters: &crate::Counters) -> io::Result<Vec<u8>> {
        #[derive(Serialize)]
        struct Replay<'a> {
            version: u8,
            input: &'a InputReport,
            counters: &'a crate::Counters,
        }
        Ok(serde_json::to_vec(&Replay {
            version: 1,
            input: self,
            counters,
        })?)
    }
}

impl InputScript {
    pub fn verify(&self, trace: &Trace) -> io::Result<()> {
        let r = trace.input.as_ref().ok_or_else(|| invalid(
            "the game did not run the input script. Mount a SceneRunner before attaching Capture and build with a matching rnkit-game SDK."
        ))?;
        if let Some(reason) = &r.error {
            return Err(invalid(reason));
        }
        self.check_rate(r.hz)?;
        let cycle = self.ticks() as u64;
        let last = trace.frames.last().map_or(0, |f| f.tick);
        if last < cycle {
            return Err(invalid(format!(
                "only {last} of {cycle} input ticks fit. Increase --frames or shorten the script."
            )));
        }
        let ticks = if self.repeats() { last } else { cycle };
        let mut expected = InputReport {
            hz: self.hz(),
            ticks,
            ..Default::default()
        };
        let mut start = 0;
        for step in self.steps() {
            let n = ticks / cycle + u64::from(start < ticks % cycle);
            if step.direction != [0., 0.] {
                let full = (ticks / cycle) * u64::from(step.ticks);
                let residue = (ticks % cycle)
                    .saturating_sub(start)
                    .min(u64::from(step.ticks));
                expected.movement_ticks += full + residue;
            }
            expected.actions += n * u64::from(step.action);
            expected.secondary += n * u64::from(step.secondary);
            expected.resets += n * u64::from(step.reset);
            expected.pointers = expected
                .pointers
                .checked_add(
                    n.checked_mul(step.pointers.len() as u64)
                        .ok_or_else(|| invalid("too many pointer events"))?,
                )
                .ok_or_else(|| invalid("pointer event count overflow"))?;
            start += u64::from(step.ticks);
        }
        if *r != expected {
            return Err(invalid(format!(
                "input counts differ at tick {last}. Expected {expected:?}, observed {r:?}"
            )));
        }
        Ok(())
    }
}

impl CaptureRequest {
    /// The original request (including verify_motion) still has its own
    /// 512-byte ceiling. Only a validated input document can use the rest.
    pub const MAX_SCRIPT_REQUEST: usize = 4096;
    pub const MAX_RECORDING_REQUEST: usize = InputScript::MAX_RECORDING_BYTES + 1024;
    fn request_limit(script: &InputScript) -> usize {
        if script.is_recording() {
            Self::MAX_RECORDING_REQUEST
        } else {
            Self::MAX_SCRIPT_REQUEST
        }
    }

    pub fn encode_with_input(
        &self,
        motion: bool,
        script: Option<&InputScript>,
    ) -> io::Result<String> {
        let base = self.encode_with_motion(motion)?;
        if Self::parse_with_motion(base.as_bytes()).is_none() {
            return Err(invalid("invalid capture settings"));
        }
        let Some(script) = script else {
            return Ok(base);
        };
        #[derive(Serialize)]
        struct WithScript<'a> {
            #[serde(flatten)]
            request: &'a CaptureRequest,
            #[serde(skip_serializing_if = "std::ops::Not::not")]
            verify_motion: bool,
            input_script: &'a InputScript,
        }
        let encoded = serde_json::to_string(&WithScript {
            request: self,
            verify_motion: motion,
            input_script: script,
        })?;
        if encoded.len() > Self::request_limit(script) {
            return Err(invalid("capture plus input exceeds the request size limit"));
        }
        Ok(encoded)
    }
    pub fn parse_with_input(bytes: &[u8]) -> Option<(Self, bool, Option<InputScript>)> {
        if bytes.len() > Self::MAX_RECORDING_REQUEST {
            return None;
        }
        let mut data = rnkit_game_save::unique_json(bytes).ok()?;
        let Some(script) = data.as_object_mut()?.remove("input_script") else {
            let (req, motion) = Self::parse_with_motion(bytes)?;
            return Some((req, motion, None));
        };
        let (req, motion) = Self::parse_with_motion(&serde_json::to_vec(&data).ok()?)?;
        let input = InputScript::parse(&serde_json::to_vec(&script).ok()?).ok()?;
        if bytes.len() > Self::request_limit(&input) {
            return None;
        }
        Some((req, motion, Some(input)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Frame, Profile};

    const VALID: &str = r#"{"version":1,"hz":120,"repeat":true,"steps":[
        {"ticks":3,"direction":[-1,0.1],"action":true,"pointers":[{"id":1,"phase":"down","at":[8,-12]}]},
        {"ticks":1,"secondary":true,"pointers":[{"id":1,"phase":"up","at":[9,-10]}]},
        {"ticks":1,"reset":true}
    ]}"#;

    #[test]
    fn input_requests_roundtrip_without_weakening_legacy_limits() {
        let s = InputScript::parse(VALID.as_bytes()).unwrap();
        assert_eq!(s.ticks(), 5);
        let request = CaptureRequest {
            id: "qa".into(),
            frames: 1100,
            warmup: 90,
            target_hz: Some(60),
            gpu_passes: false,
            render_timing: true,
        };
        for motion in [true, false] {
            for script in [None, Some(&s)] {
                let encoded = request.encode_with_input(motion, script).unwrap();
                let received = CaptureRequest::parse_with_input(encoded.as_bytes()).unwrap();
                assert_eq!(received, (request.clone(), motion, script.cloned()));
                assert_eq!(
                    CaptureRequest::parse_with_motion(encoded.as_bytes()).is_some(),
                    script.is_none()
                );
                assert!(
                    CaptureRequest::parse_with_input(
                        format!("{encoded}{}", " ".repeat(4096)).as_bytes()
                    )
                    .is_none()
                );
            }
        }
        let old = request.encode_with_motion(false).unwrap();
        assert!(
            CaptureRequest::parse_with_input(format!("{old}{}", " ".repeat(512)).as_bytes())
                .is_none()
        );
    }

    #[test]
    fn malformed_steps_and_out_of_order_contacts_never_start() {
        for bad in [
            VALID.replace("\"hz\":120", "\"hz\":120,\"hz\":120"),
            VALID.replace("\"ticks\":3", "\"ticks\":0"),
            VALID.replace("\"ticks\":3", "\"ticks\":120000"),
            VALID.replace("0.1", "1.1"),
            VALID.replace("\"up\"", "\"down\""),
            VALID.replace("\"up\"", "\"move\""),
            VALID.replace("\"down\"", "\"up\""),
            VALID.replace("\"secondary\"", "\"secondry\""),
            VALID.replace("\"version\":1", "\"version\":2"),
            VALID.replace("\"hz\":120", "\"hz\":0"),
            VALID.replace("8,-12", "8,888888"),
            format!("{VALID}{}", " ".repeat(InputScript::MAX_BYTES)),
        ] {
            assert!(InputScript::parse(bad.as_bytes()).is_err(), "{bad}");
        }
    }

    #[test]
    fn measured_counts_include_the_first_edge_of_a_partial_cycle_once() {
        let s = InputScript::parse(VALID.as_bytes()).unwrap();
        let mut t = Trace::new(Profile::default(), 1);
        t.record(Frame {
            tick: 12,
            ..Default::default()
        });
        assert!(s.verify(&t).is_err());
        t.input = Some(InputReport {
            hz: 120,
            ticks: 12,
            movement_ticks: 8,
            actions: 3,
            secondary: 2,
            resets: 2,
            pointers: 5,
            error: None,
        });
        s.verify(&t).unwrap();
        let report = t.input.as_mut().unwrap();
        report.actions += 1;
        assert!(s.verify(&t).is_err());
        t.frames[0].tick = 2;
        assert!(s.verify(&t).unwrap_err().to_string().contains("--frames"));
    }
}
