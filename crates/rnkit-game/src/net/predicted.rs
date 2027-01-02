use std::collections::VecDeque;

/// What the player does, shown before the server has answered.
///
/// `apply` changes the state at once and numbers the input. Send both to the
/// server. The server tells its own state and the number of the last input in
/// it. `confirm` starts from there and applies what the server has not seen
/// yet, so a difference is corrected and nothing the player did is lost.
///
/// ```
/// use rnkit_game::net::Predicted;
/// // The same rule as on the server. It only looks at the state and the input.
/// let mut me = Predicted::new(0, |place: &mut i32, step: &i32| *place += step);
/// assert_eq!(me.apply(1), Some(1));
/// assert_eq!(me.apply(1), Some(2));
/// assert_eq!(*me.state(), 2);
/// // A wall on the server stopped the first step. The second one still counts.
/// assert!(me.confirm(1, 0));
/// assert_eq!(*me.state(), 1);
/// ```
pub struct Predicted<I, S, F = fn(&mut S, &I)> {
    rule: F,
    state: S,
    /// The last number given out, and the last one the server has answered.
    last: u64,
    confirmed: u64,
    waiting: VecDeque<I>,
    most: usize,
}

impl<I, S, F: Fn(&mut S, &I)> Predicted<I, S, F> {
    /// `rule` runs again for a correction. Sounds and rewards belong elsewhere.
    pub fn new(state: S, rule: F) -> Self {
        Self {
            rule,
            state,
            last: 0,
            confirmed: 0,
            waiting: VecDeque::new(),
            most: 600,
        }
    }
    /// How many inputs may wait for an answer. 600 are ten seconds at 60 Hz.
    pub fn most_waiting(mut self, inputs: usize) -> Self {
        self.most = inputs.max(1);
        self
    }
    /// Apply an input now and get its number, which counts from 1. None when
    /// the server has been silent for too long. Then nothing changes, because
    /// an input that cannot be kept could not be corrected either.
    pub fn apply(&mut self, input: I) -> Option<u64> {
        if self.waiting.len() >= self.most {
            return None;
        }
        (self.rule)(&mut self.state, &input);
        self.waiting.push_back(input);
        self.last += 1;
        Some(self.last)
    }
    /// The state on the server after the input with this number, or 0 before
    /// the first one. Returns false for an answer that is older than one before.
    pub fn confirm(&mut self, number: u64, state: S) -> bool {
        if number < self.confirmed || number > self.last {
            return false;
        }
        self.waiting.drain(..(number - self.confirmed) as usize);
        self.confirmed = number;
        self.state = state;
        for input in &self.waiting {
            (self.rule)(&mut self.state, input);
        }
        true
    }
    /// Begin again, as after joining another room.
    pub fn reset(&mut self, state: S) {
        self.state = state;
        (self.last, self.confirmed) = (0, 0);
        self.waiting.clear();
    }
    pub fn state(&self) -> &S {
        &self.state
    }
    /// Inputs without an answer, oldest first, with their numbers. Over a
    /// connection that loses messages send all of them each time.
    pub fn waiting(&self) -> impl ExactSizeIterator<Item = (u64, &I)> {
        let first = self.confirmed + 1;
        let inputs = self.waiting.iter().enumerate();
        inputs.map(move |(i, input)| (first + i as u64, input))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(place: &mut i64, step: &i64) {
        *place = (*place + step).clamp(-50, 50);
    }
    #[test]
    fn a_late_server_and_the_player_end_at_the_same_place() {
        let mut me = Predicted::new(0, walk);
        let (mut server, mut seen) = (0, 0);
        let steps: Vec<i64> = (0..400).map(|i| (i * 7 % 5) - 1).collect();
        let mut answers = VecDeque::new();
        for (i, step) in steps.iter().enumerate() {
            me.apply(*step).unwrap();
            // Every third packet is lost. The next one repeats its inputs.
            if i % 3 != 0 {
                for (number, step) in me.waiting() {
                    if number == seen + 1 {
                        walk(&mut server, step);
                        seen = number;
                    }
                }
                answers.push_back((seen, server));
            }
            if answers.len() > 8 {
                let (number, state) = answers.pop_front().unwrap();
                assert!(me.confirm(number, state));
            }
            let expected = steps[..=i].iter().fold(0, |mut at, step| {
                walk(&mut at, step);
                at
            });
            assert_eq!(*me.state(), expected, "no answer may pull the player back");
        }
        assert!(me.waiting().len() < 14);
    }
    #[test]
    fn old_and_impossible_answers_change_nothing() {
        let mut me = Predicted::new(0, walk).most_waiting(3);
        for n in 1..=3 {
            assert_eq!(me.apply(1), Some(n));
        }
        assert_eq!(me.apply(1), None);
        assert!(me.confirm(2, 10));
        assert_eq!(*me.state(), 11);
        assert!(!me.confirm(1, 0) && !me.confirm(4, 0));
        assert_eq!(*me.state(), 11);
        assert_eq!(me.waiting().collect::<Vec<_>>(), [(3, &1)]);
        me.reset(5);
        assert_eq!((me.apply(1), *me.state()), (Some(1), 6));
    }
}
