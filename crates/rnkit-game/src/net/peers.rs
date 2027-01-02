use super::Smooth;
use std::collections::BTreeMap;

/// Who is here, and what was last heard of each.
///
/// Everybody gets a place, a number from 0 that stays the same until they
/// leave. Use it for the objects of a scene, the rows of a list or colors.
///
/// ```
/// use rnkit_game::net::{Joined, Peers};
/// let mut others = Peers::new(4, 0.1);
/// // The name can be a number, a text or whatever your server uses.
/// assert_eq!(others.update("mina", 0.0, 5.0_f32), Joined::Now(0));
/// assert_eq!(others.update("mina", 0.1, 6.0), Joined::Before(0));
/// others.advance(1.0 / 60.0);
/// for (place, name, value) in others.iter() {
///     println!("{place} {name} {:?}", value.sample(|a, b, t| a + (b - a) * t));
/// }
/// assert_eq!(others.leave(&"mina"), Some(0));
/// ```
pub struct Peers<K, T> {
    delay: f32,
    places: Vec<bool>,
    all: BTreeMap<K, (usize, Smooth<T>)>,
}

/// What an update meant for the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joined {
    /// Somebody new, with their place.
    Now(usize),
    /// Somebody who was here already.
    Before(usize),
    /// Every place is taken, so nothing was kept.
    Full,
}

impl<K: Ord, T> Peers<K, T> {
    /// The most that fit, and the delay for [`Smooth::new`].
    pub fn new(places: usize, delay: f32) -> Self {
        Self {
            delay,
            places: vec![false; places],
            all: BTreeMap::new(),
        }
    }
    /// Something arrived from somebody, with its time as in [`Smooth::push`].
    pub fn update(&mut self, who: K, time: f64, value: T) -> Joined {
        if let Some((place, values)) = self.all.get_mut(&who) {
            values.push(time, value);
            return Joined::Before(*place);
        }
        let Some(place) = self.places.iter().position(|taken| !taken) else {
            return Joined::Full;
        };
        self.places[place] = true;
        let mut values = Smooth::new(self.delay);
        values.push(time, value);
        self.all.insert(who, (place, values));
        Joined::Now(place)
    }
    /// Somebody left. Returns the place that is free now.
    pub fn leave(&mut self, who: &K) -> Option<usize> {
        let (place, _) = self.all.remove(who)?;
        self.places[place] = false;
        Some(place)
    }
    /// Keep the ones that `stays` agrees to, and get the places of the others.
    /// For a server that sends the whole list, or for a connection that does
    /// not say when somebody goes:
    /// `others.keep(|_, values| values.silent() < 5.0)`.
    pub fn keep(&mut self, mut stays: impl FnMut(&K, &Smooth<T>) -> bool) -> Vec<usize> {
        let mut free = Vec::new();
        self.all.retain(|who, (place, values)| {
            let stay = stays(who, values);
            if !stay {
                free.push(*place);
            }
            stay
        });
        for &place in &free {
            self.places[place] = false;
        }
        free
    }
    /// Let time pass for everybody.
    pub fn advance(&mut self, seconds: f32) {
        for (_, values) in self.all.values_mut() {
            values.advance(seconds);
        }
    }
    pub fn get(&self, who: &K) -> Option<&Smooth<T>> {
        self.all.get(who).map(|(_, values)| values)
    }
    pub fn place(&self, who: &K) -> Option<usize> {
        self.all.get(who).map(|(place, _)| *place)
    }
    /// Place, name and values of everybody, in the order of their names.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (usize, &K, &Smooth<T>)> {
        self.all
            .iter()
            .map(|(who, (place, values))| (*place, who, values))
    }
    pub fn len(&self) -> usize {
        self.all.len()
    }
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
    /// Everybody is gone, as after leaving a room.
    pub fn clear(&mut self) {
        self.all.clear();
        self.places.fill(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_stay_and_are_given_again() {
        let mut others = Peers::new(2, 0.1);
        assert_eq!(others.update(7, 0., 'a'), Joined::Now(0));
        assert_eq!(others.update(3, 0., 'b'), Joined::Now(1));
        assert_eq!(others.update(9, 0., 'c'), Joined::Full);
        assert_eq!((others.leave(&7), others.leave(&7)), (Some(0), None));
        assert_eq!(others.place(&3), Some(1));
        assert_eq!(others.update(9, 0., 'c'), Joined::Now(0));
        for _ in 0..90 {
            others.advance(1. / 60.);
        }
        others.update(3, 1.5, 'd');
        assert_eq!(others.keep(|_, values| values.silent() < 1.), [0]);
        assert_eq!(
            others
                .iter()
                .map(|(at, who, _)| (at, *who))
                .collect::<Vec<_>>(),
            [(1, 3)]
        );
        others.clear();
        assert!(others.is_empty() && others.update(1, 0., 'e') == Joined::Now(0));
    }
}
