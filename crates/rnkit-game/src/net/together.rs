use std::collections::VecDeque;

/// Everybody computes the whole game, and only the inputs travel.
///
/// The inputs of the others arrive late. Until then each of them is taken to
/// go on with the last one that is known. When something else arrives, the game
/// goes back to that tick and plays the ticks since then again, all at once. So
/// your own input shows without waiting, and everybody ends with the same state.
///
/// This suits few players and a small state, as in a fight, a race or a ball
/// game. `rule` has to give the same result for the same state and inputs on
/// every device: no clock, no random numbers from outside the state, and no
/// `HashMap` whose order matters. It runs many times for one tick, so sounds
/// belong outside, next to [`settled`](Self::settled).
///
/// ```
/// use rnkit_game::net::Together;
/// let rule = |places: &mut [i32; 2], steps: &[i32]| {
///     for (place, step) in places.iter_mut().zip(steps) {
///         *place += step;
///     }
/// };
/// // I am player 0. Send each input with its tick to the other one.
/// let mut game = Together::new(0, 2, [0, 0], rule);
/// assert_eq!(game.step(1), Some(0));
/// assert_eq!(game.step(1), Some(1));
/// assert_eq!(game.state(), &[2, 0]);
/// // The other one walked too, since the first tick.
/// assert!(game.hear(1, 0, 5));
/// assert_eq!(game.state(), &[2, 10]);
/// assert_eq!(game.settled(), (1, &[1, 5]));
/// ```
pub struct Together<I, S, F = fn(&mut S, &[I])> {
    rule: F,
    me: usize,
    delay: u64,
    most: usize,
    /// The first tick for which somebody's input is missing.
    first: u64,
    /// The state before `first` and after each tick that was played since.
    states: VecDeque<S>,
    /// What each player did from `first` on. None has not arrived.
    known: Vec<VecDeque<Option<I>>>,
    /// The input of each player in the tick before `first`.
    last: Vec<I>,
    /// My inputs of finished ticks. Somebody behind me can still miss them.
    sent: VecDeque<I>,
}

impl<I: Clone + Default + PartialEq, S: Clone, F: Fn(&mut S, &[I])> Together<I, S, F> {
    /// `me` counts from 0. Everybody starts with the same state and the same
    /// number of players, in the same order.
    pub fn new(me: usize, players: usize, state: S, rule: F) -> Self {
        assert!(me < players, "player {me} of {players}");
        Self {
            rule,
            me,
            delay: 0,
            most: 8,
            first: 0,
            states: VecDeque::from([state]),
            known: (0..players).map(|_| VecDeque::new()).collect(),
            last: vec![I::default(); players],
            sent: VecDeque::new(),
        }
    }
    /// Use your own input some ticks later. Two or three are hardly felt, and
    /// the others then have to be corrected less often. Everybody may choose
    /// another number, up to that of `most_guessed`. Call it before the first step.
    pub fn delay(mut self, ticks: u64) -> Self {
        assert!(self.tick() == 0, "choose the delay before the first step");
        assert!(
            ticks <= self.most as u64,
            "a delay of {ticks} ticks is too long"
        );
        self.delay = ticks;
        let mine = &mut self.known[self.me];
        // Nothing is pressed until the first input takes effect.
        mine.clear();
        mine.extend((0..ticks).map(|_| Some(I::default())));
        self
    }
    /// How many ticks may be played without having heard from everybody, by
    /// default 8. That is also the most that one correction plays again. It is
    /// the same number for everybody, and comes before `delay`.
    pub fn most_guessed(mut self, ticks: usize) -> Self {
        self.most = ticks.max(1);
        self
    }
    fn played(&self) -> usize {
        self.states.len() - 1
    }
    /// The tick that `step` plays next.
    pub fn tick(&self) -> u64 {
        self.first + self.played() as u64
    }

    /// Play one tick, and get the number of the tick in which your input takes
    /// effect. Send both. None means that somebody has not been heard for too
    /// long: nothing changes, so try again with the next frame.
    pub fn step(&mut self, input: I) -> Option<u64> {
        if self.played() >= self.most {
            return None;
        }
        let tick = self.tick() + self.delay;
        self.put(self.me, tick, input);
        self.play(self.played());
        self.forget();
        Some(tick)
    }
    /// An input that arrived. The order does not matter, and a second copy does
    /// no harm. False for a player or tick that cannot be right, or is over.
    pub fn hear(&mut self, player: usize, tick: u64, input: I) -> bool {
        let room = self.tick() + self.delay + 4 * self.most as u64 + 60;
        if player >= self.known.len() || player == self.me || tick < self.first || tick > room {
            return false;
        }
        let at = (tick - self.first) as usize;
        if self.known[player].get(at).is_some_and(Option::is_some) {
            return false;
        }
        let wrong = at < self.played() && self.guess(player, at) != input;
        self.put(player, tick, input);
        if wrong {
            let end = self.played();
            self.states.truncate(at + 1);
            for tick in at..end {
                self.play(tick);
            }
        }
        self.forget();
        true
    }
    /// The state now, with a guess for what has not arrived. Draw this one.
    pub fn state(&self) -> &S {
        self.states.back().expect("one state")
    }
    /// The last state that nobody can change any more, and how many ticks it
    /// has behind it. Decide here who won, and compare it between the players
    /// from time to time: a difference means that the rule is not the same.
    pub fn settled(&self) -> (u64, &S) {
        (self.first, &self.states[0])
    }
    /// How many ticks you are ahead of the last input of that player. Whoever
    /// is further ahead than the others should leave out a step now and then.
    pub fn ahead(&self, player: usize) -> i64 {
        let heard = self.known[player].iter().rposition(Option::is_some);
        let heard = heard.map_or(self.first as i64 - 1, |at| self.first as i64 + at as i64);
        self.tick() as i64 - 1 - heard
    }
    /// Your inputs that somebody may still miss, oldest first, with their ticks.
    /// Over a connection that loses messages send all of them each time.
    pub fn mine(&self) -> impl Iterator<Item = (u64, &I)> {
        let first = self.first - self.sent.len() as u64;
        let waiting = self.known[self.me].iter().map_while(Option::as_ref);
        let inputs = self.sent.iter().chain(waiting).enumerate();
        inputs.map(move |(at, input)| (first + at as u64, input))
    }

    fn put(&mut self, player: usize, tick: u64, input: I) {
        let at = (tick - self.first) as usize;
        let all = &mut self.known[player];
        if all.len() <= at {
            all.resize(at + 1, None);
        }
        all[at] = Some(input);
    }
    fn guess(&self, player: usize, at: usize) -> I {
        let all = &self.known[player];
        let before = all.iter().take(at + 1).rev().find_map(Option::as_ref);
        before.unwrap_or(&self.last[player]).clone()
    }
    fn play(&mut self, at: usize) {
        let inputs = (0..self.known.len())
            .map(|player| self.guess(player, at))
            .collect::<Vec<_>>();
        let mut state = self.states[at].clone();
        (self.rule)(&mut state, &inputs);
        self.states.push_back(state);
    }
    /// Ticks for which everything is known need no way back.
    fn forget(&mut self) {
        while self.played() > 0
            && self
                .known
                .iter()
                .all(|all| all.front().is_some_and(Option::is_some))
        {
            for (all, last) in self.known.iter_mut().zip(&mut self.last) {
                *last = all.pop_front().flatten().expect("a known input");
            }
            self.states.pop_front();
            self.first += 1;
            // Somebody whose input I have can be as far behind as the delay and
            // the guesses let them, and is stuck without my input of that tick.
            self.sent.push_back(self.last[self.me].clone());
            if self.sent.len() > 2 * self.most + 1 {
                self.sent.pop_front();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The result depends on the order and on everybody, unlike a sum.
    fn rule(state: &mut Vec<i64>, inputs: &[i8]) {
        for (i, input) in inputs.iter().enumerate() {
            let next = state[(i + 1) % state.len()];
            state[i] = (state[i] * 31 + i64::from(*input) * 7 + next) % 1_000_003;
        }
    }
    fn press(player: usize, tick: u64) -> i8 {
        // Somebody holds a key for some ticks, and then another one.
        ((tick / (5 + player as u64)) * 7 % 3) as i8 - 1
    }

    #[test]
    fn everybody_ends_with_the_same_game_over_a_bad_connection() {
        let (mut waited, mut corrected) = (0, 0);
        for (seed, delays) in [[0, 2, 3], [0, 0, 0], [8, 0, 5], [8, 8, 8]]
            .iter()
            .cycle()
            .take(60)
            .enumerate()
        {
            let (w, c) = bad_connection(seed as u64 + 1, *delays);
            waited += w;
            corrected += c;
        }
        assert!(waited > 0 && corrected > 1000, "{waited} {corrected}");
    }
    fn bad_connection(seed: u64, delays: [u64; 3]) -> (usize, usize) {
        const PLAYERS: usize = 3;
        const TICKS: u64 = 600;
        let start = vec![1_i64, 2, 3];
        let mut games = (0..PLAYERS)
            .map(|me| Together::new(me, PLAYERS, start.clone(), rule).delay(delays[me]))
            .collect::<Vec<_>>();
        // (arrives in round, to, from, tick, input)
        let mut air: Vec<(u64, usize, usize, u64, i8)> = Vec::new();
        let mut truth = vec![start.clone()];
        for tick in 0..TICKS {
            let inputs = (0..PLAYERS)
                .map(|p| tick.checked_sub(delays[p]).map_or(0, |t| press(p, t)))
                .collect::<Vec<_>>();
            let mut next = truth.last().unwrap().clone();
            rule(&mut next, &inputs);
            truth.push(next);
        }
        let (mut chance, mut waited, mut corrected) = (seed, 0, 0);
        for round in 0..20_000 {
            if games.iter().all(|game| game.settled().0 >= TICKS - 10) {
                return (waited, corrected);
            }
            for me in 0..PLAYERS {
                let next = games[me].tick();
                if next < TICKS && games[me].step(press(me, next)).is_none() {
                    waited += 1;
                }
                for to in (0..PLAYERS).filter(|to| *to != me) {
                    for (tick, input) in games[me].mine() {
                        chance = chance
                            .wrapping_mul(6_364_136_223_846_793_005)
                            .wrapping_add(1);
                        // A third is lost, and the others overtake each other.
                        if (chance >> 33) % 3 != 0 {
                            air.push((round + 1 + (chance >> 40) % 9, to, me, tick, *input));
                        }
                    }
                }
            }
            let (now, later) = air.into_iter().partition::<Vec<_>, _>(|m| m.0 <= round);
            air = later;
            for (_, to, from, tick, input) in now {
                let before = games[to].state().clone();
                games[to].hear(from, tick, input);
                corrected += usize::from(*games[to].state() != before);
                let (ticks, state) = games[to].settled();
                assert_eq!(state, &truth[ticks as usize], "player {to} at tick {ticks}");
            }
        }
        panic!("the players never came to the end");
    }
    #[test]
    fn nobody_runs_away_from_a_silent_player() {
        let mut game = Together::new(0, 2, vec![0, 0], rule).most_guessed(3);
        assert_eq!(
            [game.step(1), game.step(1), game.step(1)],
            [Some(0), Some(1), Some(2)]
        );
        assert_eq!((game.step(1), game.ahead(1)), (None, 3));
        assert_eq!(game.mine().count(), 3);
        assert!(game.hear(1, 0, 1));
        assert_eq!(game.step(1), Some(3));
        // The other one may have missed my first input, too.
        assert_eq!((game.ahead(1), game.mine().count()), (3, 4));
    }
    #[test]
    fn impossible_messages_change_nothing() {
        let mut game = Together::new(0, 2, vec![0, 0], rule);
        game.step(1);
        assert!(!game.hear(2, 0, 1) && !game.hear(0, 0, 1));
        assert!(!game.hear(1, u64::MAX, 1), "must not take all the memory");
        assert!(game.hear(1, 0, 1));
        assert!(!game.hear(1, 0, -1), "it is over");
        // An input from the future waits for its tick.
        assert!(game.hear(1, 2, -1) && !game.hear(1, 2, 1));
        game.step(1);
        assert!(game.hear(1, 1, 0));
        game.step(1);
        assert_eq!(game.settled().0, 3);
    }
}
