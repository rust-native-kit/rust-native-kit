use serde::{Deserialize, Serialize};

/// Random numbers that can be saved and repeated on every device.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dice(u64);
impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    /// SplitMix64.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0 up to, but not including, `end`. 0 for an empty range.
    pub fn below(&mut self, end: u32) -> u32 {
        ((u128::from(self.next()) * u128::from(end)) >> 64) as u32
    }
    /// From `low` to `high`, both included.
    pub fn between(&mut self, low: i32, high: i32) -> i32 {
        let (low, high) = (low.min(high), low.max(high));
        let span = (i64::from(high) - i64::from(low) + 1) as u128;
        (i64::from(low) + ((u128::from(self.next()) * span) >> 64) as i64) as i32
    }
    /// 0 to 1.
    pub fn part(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u32 << 24) as f32
    }
    pub fn chance(&mut self, part: f32) -> bool {
        self.part() < part
    }
    pub fn pick<'a, T>(&mut self, all: &'a [T]) -> Option<&'a T> {
        all.get(self.below(all.len() as u32) as usize)
    }
    /// One of several with a weight each, for loot and waves.
    pub fn weighted<'a, T>(&mut self, all: &'a [(T, u32)]) -> Option<&'a T> {
        let sum: u64 = all.iter().map(|(_, weight)| u64::from(*weight)).sum();
        let mut at = ((u128::from(self.next()) * u128::from(sum)) >> 64) as u64;
        for (one, weight) in all {
            if at < u64::from(*weight) {
                return Some(one);
            }
            at -= u64::from(*weight);
        }
        None
    }
    pub fn shuffle<T>(&mut self, all: &mut [T]) {
        for i in (1..all.len()).rev() {
            all.swap(i, self.below(i as u32 + 1) as usize);
        }
    }
}
