use std::collections::{BTreeMap, VecDeque};

/// Messages that must arrive, over a connection that may lose them.
///
/// Number them with `push`, send everything in `waiting` from time to time,
/// and call `arrived` with the number that the other side has reached. TCP and
/// WebSocket do the same for you, as long as the connection holds. Keep this
/// across a new connection and nothing is lost there either.
///
/// ```
/// use rnkit_game::net::{Received, Sent};
/// let (mut mine, mut theirs) = (Sent::new(64), Received::new(64));
/// mine.push("play card 7").unwrap();
/// mine.push("end turn").unwrap();
/// // The second one overtakes the first.
/// for (number, message) in mine.waiting().rev() {
///     theirs.accept(number, *message);
/// }
/// assert_eq!(theirs.next(), Some("play card 7"));
/// assert_eq!(theirs.next(), Some("end turn"));
/// mine.arrived(theirs.reached());
/// assert_eq!(mine.waiting().len(), 0);
/// ```
pub struct Sent<T> {
    most: usize,
    arrived: u64,
    waiting: VecDeque<T>,
}
impl<T> Sent<T> {
    /// The most messages that wait for an answer.
    pub fn new(most: usize) -> Self {
        Self {
            most: most.max(1),
            arrived: 0,
            waiting: VecDeque::new(),
        }
    }
    /// The number of the message, which counts from 1. Gives the message back
    /// when too many wait.
    pub fn push(&mut self, message: T) -> Result<u64, T> {
        if self.waiting.len() >= self.most {
            return Err(message);
        }
        self.waiting.push_back(message);
        Ok(self.arrived + self.waiting.len() as u64)
    }
    /// Messages without an answer, oldest first, with their numbers.
    pub fn waiting(&self) -> impl ExactSizeIterator<Item = (u64, &T)> + DoubleEndedIterator {
        let first = self.arrived + 1;
        let messages = self.waiting.iter().enumerate();
        messages.map(move |(i, message)| (first + i as u64, message))
    }
    /// The other side has everything up to this number.
    pub fn arrived(&mut self, number: u64) {
        let last = self.arrived + self.waiting.len() as u64;
        if (self.arrived..=last).contains(&number) {
            self.waiting.drain(..(number - self.arrived) as usize);
            self.arrived = number;
        }
    }
}

/// The other end of [`Sent`]: each message once, in the order of its number.
pub struct Received<T> {
    most: u64,
    reached: u64,
    given: u64,
    early: BTreeMap<u64, T>,
}
impl<T> Received<T> {
    /// How far ahead a message may be. Use the same number as for [`Sent`].
    pub fn new(most: usize) -> Self {
        Self {
            most: most.max(1) as u64,
            reached: 0,
            given: 0,
            early: BTreeMap::new(),
        }
    }
    /// A message arrived. Returns false when it was here already, or is so far
    /// ahead that it has to come again.
    pub fn accept(&mut self, number: u64, message: T) -> bool {
        let fits = number > self.reached && number - self.given <= self.most;
        if !fits || self.early.contains_key(&number) {
            return false;
        }
        self.early.insert(number, message);
        while self.early.contains_key(&(self.reached + 1)) {
            self.reached += 1;
        }
        true
    }
    /// The next message in order, when it is here.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<T> {
        let message = self.early.remove(&(self.given + 1))?;
        self.given += 1;
        Some(message)
    }
    /// Everything up to this number has arrived. Tell the other side.
    pub fn reached(&self) -> u64 {
        self.reached
    }
}

/// Skips messages that were overtaken by a newer one.
///
/// ```
/// let mut newest = rnkit_game::net::Newest::default();
/// assert!(newest.is_new(4) && newest.is_new(6));
/// assert!(!newest.is_new(5), "6 was here before");
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Newest(Option<u64>);
impl Newest {
    pub fn is_new(&mut self, number: u64) -> bool {
        let new = self.0.is_none_or(|last| number > last);
        if new {
            self.0 = Some(number);
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_arrives_once_and_in_order_over_a_bad_connection() {
        let (mut sent, mut received) = (Sent::new(16), Received::new(16));
        let (mut next, mut got, mut noise) = (0_u32, Vec::new(), 1_u64);
        let mut lucky = || {
            noise = noise
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            noise >> 62 == 0
        };
        for _ in 0..4000 {
            if next < 500 && sent.push(next).is_ok() {
                next += 1;
            }
            // One in four gets through, the newest first, and some come twice.
            for (number, message) in sent.waiting().rev() {
                if lucky() {
                    received.accept(number, *message);
                    received.accept(number, *message);
                }
            }
            got.extend(std::iter::from_fn(|| received.next()));
            if lucky() {
                sent.arrived(received.reached());
            }
        }
        assert_eq!(got, (0..500).collect::<Vec<_>>());
        assert_eq!(sent.waiting().len(), 0);
    }
    #[test]
    fn limits_hold_and_wrong_answers_are_ignored() {
        let mut sent = Sent::new(2);
        assert_eq!(
            (sent.push('a'), sent.push('b'), sent.push('c')),
            (Ok(1), Ok(2), Err('c'))
        );
        sent.arrived(9);
        assert_eq!(sent.waiting().len(), 2);
        sent.arrived(1);
        sent.arrived(0);
        assert_eq!(sent.waiting().collect::<Vec<_>>(), [(2, &'b')]);
        let mut received = Received::new(2);
        assert!(!received.accept(0, 'x') && !received.accept(3, 'x') && received.accept(2, 'b'));
        assert_eq!((received.next(), received.reached()), (None, 0));
        assert!(received.accept(1, 'a') && !received.accept(1, 'a'));
        assert_eq!((received.next(), received.reached()), (Some('a'), 2));
    }
}
