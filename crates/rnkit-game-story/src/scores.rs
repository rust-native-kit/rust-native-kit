use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Score {
    pub name: String,
    pub points: i64,
}
/// The best results on this device. Put it into the save file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scores {
    best: Vec<Score>,
    places: usize,
    /// Fewer is better, such as seconds of a race.
    low: bool,
}
impl Scores {
    pub fn highest(places: usize) -> Self {
        Self {
            best: Vec::new(),
            places,
            low: false,
        }
    }
    pub fn lowest(places: usize) -> Self {
        Self {
            low: true,
            ..Self::highest(places)
        }
    }
    /// Returns the place from 1, or None if it is not among the best. An equal
    /// result comes after the one that was there first.
    pub fn add(&mut self, name: impl Into<String>, points: i64) -> Option<usize> {
        let low = self.low;
        let better = |old: &Score| {
            if low {
                old.points <= points
            } else {
                old.points >= points
            }
        };
        let at = self.best.partition_point(better);
        if at >= self.places {
            return None;
        }
        let name = name.into();
        self.best.insert(at, Score { name, points });
        self.best.truncate(self.places);
        Some(at + 1)
    }
    pub fn best(&self) -> &[Score] {
        &self.best
    }
}
