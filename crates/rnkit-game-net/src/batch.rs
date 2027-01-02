//! Repeat unconfirmed inputs, so that one arriving packet replaces every
//! lost, late or overtaken packet before it.
use crate::{ClientInput, InputFrame, StreamId};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{Error, SeqAccess, Visitor},
};
use std::{fmt, iter, marker::PhantomData};

/// The newest input and the unconfirmed ones before it, at most
/// [`InputBatch::MAX`] in total.
///
/// Send one per tick over an unreliable channel. The receiver takes the inputs
/// it has not seen and ignores the rest, so nothing has to be requested again.
/// Held controls repeat the same input for many ticks. Equal neighbours are
/// stored once with a count, which keeps such a packet close to the size of a
/// single input.
///
/// ```
/// use rnkit_game_net::{InputBatch, InputFrame, Motion, StreamId};
/// let frames: Vec<_> = (1..=20)
///     .map(|sequence| InputFrame { stream: StreamId(1), sequence, input: Motion::default() })
///     .collect();
/// let batch = InputBatch::new(frames.iter()).unwrap();
/// assert_eq!((batch.newest(), batch.len()), (20, 20));
/// assert!(batch.frames().eq(frames));
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Wire<I>", bound(deserialize = "I: Deserialize<'de>"))]
pub struct InputBatch<I> {
    stream: StreamId,
    newest: u64,
    /// Oldest first, with consecutive sequences throughout.
    runs: Vec<Run<I>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Run<I> {
    /// Further ticks with the same input. A run always holds one.
    repeats: u8,
    input: I,
}
impl<I> Run<I> {
    fn len(&self) -> usize {
        usize::from(self.repeats) + 1
    }
}

impl<I> InputBatch<I> {
    /// 267 ms of input at 120 Hz and 533 ms at 60 Hz.
    pub const MAX: usize = 32;

    pub fn stream(&self) -> StreamId {
        self.stream
    }
    pub fn newest(&self) -> u64 {
        self.newest
    }
    pub fn oldest(&self) -> u64 {
        self.newest - self.len() as u64 + 1
    }
    /// Never zero. A batch holds at least the newest input.
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.runs.iter().map(Run::len).sum()
    }
    /// Keep the newest `count` inputs, at least one. Use it when large inputs
    /// do not fit the packet budget.
    pub fn truncate(&mut self, count: usize) {
        let mut extra = self.len().saturating_sub(count.max(1));
        self.runs.retain_mut(|run| {
            let cut = extra.min(run.len());
            extra -= cut;
            if cut == run.len() {
                return false;
            }
            run.repeats -= cut as u8;
            true
        });
    }
}

impl<I: ClientInput> InputBatch<I> {
    /// Take the consecutive inputs at the end of a queue ordered by sequence.
    /// Returns `None` for an empty queue.
    pub fn new<'a>(frames: impl DoubleEndedIterator<Item = &'a InputFrame<I>>) -> Option<Self> {
        let mut frames = frames.rev();
        let last = frames.next()?;
        let mut oldest = last.sequence;
        let mut runs = vec![Run {
            repeats: 0,
            input: last.input.clone(),
        }];
        for frame in frames.take(Self::MAX - 1) {
            if frame.stream != last.stream || frame.sequence.checked_add(1) != Some(oldest) {
                break;
            }
            oldest = frame.sequence;
            match runs.last_mut() {
                Some(run) if run.input == frame.input => run.repeats += 1,
                _ => runs.push(Run {
                    repeats: 0,
                    input: frame.input.clone(),
                }),
            }
        }
        runs.reverse();
        Some(Self {
            stream: last.stream,
            newest: last.sequence,
            runs,
        })
    }

    /// Every input with its own sequence, oldest first.
    pub fn frames(&self) -> impl Iterator<Item = InputFrame<I>> + '_ {
        let first = self.oldest();
        self.runs
            .iter()
            .flat_map(|run| iter::repeat_n(&run.input, run.len()))
            .zip(first..)
            .map(|(input, sequence)| InputFrame {
                stream: self.stream,
                sequence,
                input: input.clone(),
            })
    }

    pub(crate) fn valid(&self) -> bool {
        self.runs.iter().all(|run| run.input.valid())
    }
}

#[derive(Deserialize)]
#[serde(bound(deserialize = "I: Deserialize<'de>"))]
struct Wire<I> {
    stream: StreamId,
    newest: u64,
    #[serde(deserialize_with = "bounded")]
    runs: Vec<Run<I>>,
}
impl<I> TryFrom<Wire<I>> for InputBatch<I> {
    type Error = &'static str;
    fn try_from(v: Wire<I>) -> Result<Self, Self::Error> {
        let batch = Self {
            stream: v.stream,
            newest: v.newest,
            runs: v.runs,
        };
        // Sequences start at one.
        if batch.runs.is_empty() || batch.newest < batch.len() as u64 {
            return Err("input sequence out of range");
        }
        Ok(batch)
    }
}

/// Stop at the limit instead of trusting a length from the network.
fn bounded<'de, D: Deserializer<'de>, I: Deserialize<'de>>(d: D) -> Result<Vec<Run<I>>, D::Error> {
    struct Runs<I>(PhantomData<fn() -> I>);
    impl<'de, I: Deserialize<'de>> Visitor<'de> for Runs<I> {
        type Value = Vec<Run<I>>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "at most {} inputs", InputBatch::<I>::MAX)
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut runs = Vec::new();
            let mut total = 0;
            while let Some(run) = seq.next_element::<Run<I>>()? {
                total += run.len();
                if total > InputBatch::<I>::MAX {
                    return Err(A::Error::custom("too many inputs"));
                }
                runs.push(run);
            }
            Ok(runs)
        }
    }
    d.deserialize_seq(Runs(PhantomData))
}
