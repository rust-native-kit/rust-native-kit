use crate::{Story, Test};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// One place of the bag.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stack {
    pub item: String,
    pub count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// Save, then finish the purchase with the store.
    Now,
    /// Given already. Finish it with the store as well.
    Before,
    /// The bag is full. Do not finish it, and try again later.
    NoRoom,
    /// The story has no such product. Do not finish it.
    Unknown,
}

/// What the player owns and has done. Put it into the save file of the game.
///
/// Numbers and items share their names: `gold` is a number, `herb` is an item
/// if the story has one, and both are read with [`Progress::get`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    numbers: BTreeMap<String, i64>,
    /// Empty places stay where they are, so the player can sort the bag.
    bag: Vec<Option<Stack>>,
    active: BTreeSet<String>,
    done: BTreeSet<String>,
    reached: BTreeSet<String>,
    /// Purchases that were given, by the ID of the store.
    given: BTreeSet<String>,
}
impl Default for Progress {
    fn default() -> Self {
        Self::with_places(24)
    }
}
impl Progress {
    pub fn with_places(places: usize) -> Self {
        Self {
            numbers: BTreeMap::new(),
            bag: vec![None; places],
            active: BTreeSet::new(),
            done: BTreeSet::new(),
            reached: BTreeSet::new(),
            given: BTreeSet::new(),
        }
    }
    /// A number, how many of an item there are, or 1 and 0 for
    /// `quest.active`, `quest.ready` and `quest.done`.
    pub fn get(&self, story: &Story, name: &str) -> i64 {
        if let Some((quest, state)) = name.split_once('.') {
            return i64::from(match state {
                "active" => self.is_active(quest),
                "ready" => self.is_ready(story, quest),
                _ => self.is_done(quest),
            });
        }
        if story.items.contains_key(name) {
            return self.stacks(name).map(|s| i64::from(s.count)).sum();
        }
        self.numbers.get(name).copied().unwrap_or(0)
    }
    fn stacks(&self, item: &str) -> impl Iterator<Item = &Stack> {
        let all = self.bag.iter().flatten();
        all.filter(move |stack| stack.item == item)
    }
    pub fn holds(&self, story: &Story, tests: &[Test]) -> bool {
        tests
            .iter()
            .all(|test| test.holds(self.get(story, &test.name)))
    }
    /// Change a number or put items into the bag. Returns what did not fit,
    /// or what was missing when something is taken away. Nothing goes below 0.
    pub fn add(&mut self, story: &Story, name: &str, amount: i64) -> i64 {
        let Some(item) = story.items.get(name) else {
            let old = self.numbers.get(name).copied().unwrap_or(0);
            let new = old.saturating_add(amount);
            self.numbers.insert(name.into(), new.max(0));
            return if new < 0 { -new } else { 0 };
        };
        let mut left = amount.unsigned_abs();
        if amount < 0 {
            // The last ones first, so that the front of the bag stays full.
            for place in self.bag.iter_mut().rev() {
                let Some(stack) = place.as_mut().filter(|s| s.item == name) else {
                    continue;
                };
                let taken = left.min(u64::from(stack.count)) as u32;
                stack.count -= taken;
                left -= u64::from(taken);
                if stack.count == 0 {
                    *place = None;
                }
            }
            return left as i64;
        }
        for stack in self.bag.iter_mut().flatten().filter(|s| s.item == name) {
            let room = item.stack.saturating_sub(stack.count);
            let put = left.min(u64::from(room)) as u32;
            stack.count += put;
            left -= u64::from(put);
        }
        for place in self.bag.iter_mut().filter(|place| place.is_none()) {
            if left == 0 {
                break;
            }
            let count = left.min(u64::from(item.stack)) as u32;
            left -= u64::from(count);
            *place = Some(Stack {
                item: name.into(),
                count,
            });
        }
        left as i64
    }
    pub fn set(&mut self, story: &Story, name: &str, value: i64) {
        let now = self.get(story, name);
        self.add(story, name, value.max(0).saturating_sub(now));
    }

    pub fn bag(&self) -> &[Option<Stack>] {
        &self.bag
    }
    /// More or fewer places. Returns what no longer has one.
    pub fn resize(&mut self, places: usize) -> Vec<Stack> {
        let out = self.bag.drain(places.min(self.bag.len())..);
        let out = out.flatten().collect();
        self.bag.resize(places, None);
        out
    }
    /// Carry a stack to another place. The same item is filled up, another one
    /// changes places with it.
    pub fn carry(&mut self, story: &Story, from: usize, to: usize) -> bool {
        if from == to || from.max(to) >= self.bag.len() || self.bag[from].is_none() {
            return false;
        }
        let mut held = self.bag[from].take().expect("checked");
        match &mut self.bag[to] {
            Some(there) if there.item == held.item => {
                let most = story.items.get(&held.item).map_or(u32::MAX, |i| i.stack);
                let put = held.count.min(most.saturating_sub(there.count));
                there.count += put;
                held.count -= put;
                self.bag[from] = (held.count > 0).then_some(held);
            }
            there => self.bag[from] = there.replace(held),
        }
        true
    }

    pub fn is_active(&self, quest: &str) -> bool {
        self.active.contains(quest)
    }
    pub fn is_done(&self, quest: &str) -> bool {
        self.done.contains(quest)
    }
    /// Active, and everything it needs is there.
    pub fn is_ready(&self, story: &Story, quest: &str) -> bool {
        let needs = story.quests.get(quest).map(|quest| &quest.needs);
        self.is_active(quest) && needs.is_some_and(|needs| self.holds(story, needs))
    }
    pub fn active(&self) -> impl Iterator<Item = &str> {
        self.active.iter().map(String::as_str)
    }
    /// Give what was bought. `purchase` is the ID of the store for this one
    /// purchase, so hearing of it twice gives it once. A product that is kept
    /// is given once, whatever the ID.
    ///
    /// Save the progress, and only then tell the store that it was delivered.
    /// If the game ends in between, the store tells it again.
    pub fn deliver(&mut self, story: &Story, product: &str, purchase: &str) -> Delivery {
        let Some(found) = story.products.get(product) else {
            return Delivery::Unknown;
        };
        let key = if found.keep {
            product.to_owned()
        } else {
            format!("{product}/{purchase}")
        };
        if self.given.contains(&key) {
            return Delivery::Before;
        }
        let mut next = self.clone();
        for (name, amount) in &found.gives {
            if next.add(story, name, *amount) != 0 {
                return Delivery::NoRoom;
            }
        }
        next.given.insert(key);
        *self = next;
        Delivery::Now
    }
    /// Whether a product that is kept was bought.
    pub fn owns(&self, product: &str) -> bool {
        self.given.contains(product)
    }
    /// Achievements whose needs hold now for the first time. Call it after
    /// something changed, and show each one. One without needs is given with
    /// [`Progress::reach`] only.
    pub fn new_achievements<'a>(&mut self, story: &'a Story) -> Vec<&'a str> {
        let all = story.achievements.iter();
        let new: Vec<&str> = all
            .filter(|(name, one)| {
                !one.needs.is_empty()
                    && !self.reached.contains(*name)
                    && self.holds(story, &one.needs)
            })
            .map(|(name, _)| name.as_str())
            .collect();
        self.reached
            .extend(new.iter().map(|name| (*name).to_owned()));
        new
    }
    /// Give an achievement. False if it was reached before.
    pub fn reach(&mut self, story: &Story, name: &str) -> bool {
        story.achievements.contains_key(name) && self.reached.insert(name.into())
    }
    pub fn has_reached(&self, name: &str) -> bool {
        self.reached.contains(name)
    }
    /// Returns false for an unknown quest and one that was started before.
    pub fn start(&mut self, story: &Story, quest: &str) -> bool {
        story.quests.contains_key(quest) && !self.is_done(quest) && self.active.insert(quest.into())
    }
    /// Takes what the quest needs and gives what it promised. Does nothing
    /// until it is ready and there is room in the bag.
    pub fn finish(&mut self, story: &Story, quest: &str) -> bool {
        if !self.is_ready(story, quest) {
            return false;
        }
        let rules = &story.quests[quest];
        let mut next = self.clone();
        if rules.takes {
            for need in &rules.needs {
                if story.items.contains_key(&need.name) && need.compare == crate::Compare::AtLeast {
                    next.add(story, &need.name, -need.than);
                }
            }
        }
        for (name, amount) in &rules.gives {
            if next.add(story, name, *amount) != 0 {
                return false;
            }
        }
        next.active.remove(quest);
        next.done.insert(quest.into());
        *self = next;
        true
    }
}
