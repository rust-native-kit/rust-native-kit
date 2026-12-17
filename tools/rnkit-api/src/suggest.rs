//! Conservative spelling hints, separate from search results. Only compare
//! bounded identifiers and retain at most three source-backed alternatives.
use super::normalize;
use serde_json::{Value, json};

const WIDTH: usize = 64;
type Rank = (u8, bool, bool, bool);

pub(super) struct Suggestions {
    owner: Option<String>,
    name: String,
    property: Option<String>,
    uppercase: bool,
    pub prefix: Option<String>,
    capacity: usize,
    items: Vec<(Rank, Value)>,
}

impl Suggestions {
    pub fn new(query: &str, limit: usize) -> Option<Self> {
        let mut parts = query
            .trim()
            .trim_end_matches("()")
            .rsplit(['.', ':', '/'])
            .filter(|s| !s.is_empty());
        let raw = parts.next()?;
        let name = normalize(raw);
        if !(3..=WIDTH).contains(&name.len()) || !name.is_ascii() {
            return None;
        }
        let owner = parts
            .next()
            .filter(|s| !matches!(*s, "rust_native" | "crate" | "prelude"));
        let property = raw
            .strip_prefix("set_")
            .or_else(|| raw.strip_prefix("get_"))
            .map(normalize)
            .filter(|s| s.len() >= 3);
        // A second SDK pass is only useful when there is a selective ASCII
        // token. A member lookup must keep the exact owner.
        let token = owner
            .unwrap_or(raw)
            .bytes()
            .take_while(u8::is_ascii_alphanumeric)
            .take(6.min(name.len().div_ceil(2).max(4)))
            .map(|c| c.to_ascii_lowercase() as char)
            .collect::<String>();
        Some(Self {
            owner: owner.map(normalize),
            uppercase: raw.starts_with(char::is_uppercase),
            property,
            name,
            prefix: (token.len() >= 4).then_some(token),
            capacity: limit.min(3),
            items: Vec::new(),
        })
    }

    pub fn offer(&mut self, owner: &str, field: &str, common: bool, build: impl FnOnce() -> Value) {
        if self.owner.as_ref().is_some_and(|o| *o != normalize(owner)) {
            return;
        }
        let candidate = normalize(field);
        if candidate.len() > WIDTH || !candidate.is_ascii() {
            return;
        }
        let Some(distance) = distance(&self.name, &candidate).or_else(|| {
            if !common {
                return None;
            }
            distance(self.property.as_deref()?, &candidate)
        }) else {
            return;
        };
        let rank = (
            distance,
            self.owner.is_none() && !owner.is_empty(),
            field.starts_with(char::is_uppercase) != self.uppercase,
            !common,
        );
        let at = self.items.partition_point(|(r, _)| *r <= rank);
        if at >= self.capacity {
            return;
        }
        let record = build();
        if !common && (record["status"] != "mapped" || record.get("removed").is_some()) {
            return;
        }
        if let Some(i) = self
            .items
            .iter()
            .position(|(_, v)| v["name"] == record["name"])
        {
            if i < at {
                return;
            }
            self.items.remove(i);
        }
        let mut hint = json!({});
        for key in ["name", "layer", "status", "source", "line", "runtime"] {
            if let Some(v) = record.get(key) {
                hint[key] = v.clone();
            }
        }
        self.items.insert(at, (rank, hint));
        self.items.truncate(self.capacity);
    }

    pub fn finish(self) -> Vec<Value> {
        self.items.into_iter().map(|(_, v)| v).collect()
    }
}

// Adjacent transpositions count as one edit. Each row is at most 65 bytes.
fn distance(query: &str, value: &str) -> Option<u8> {
    let max = match query.len() {
        0..=5 => 1,
        6..=11 => 2,
        _ => 3,
    };
    if query.len().abs_diff(value.len()) > max || value.len() < 3 {
        return None;
    }
    let (a, b) = (query.as_bytes(), value.as_bytes());
    let mut prev2 = [0u8; WIDTH + 1];
    let mut prev = std::array::from_fn(|i| i as u8);
    let mut row = [0u8; WIDTH + 1];
    for (i, &ac) in a.iter().enumerate() {
        row[0] = i as u8 + 1;
        let mut best = row[0];
        for (j, &bc) in b.iter().enumerate() {
            let mut d = (prev[j] + u8::from(ac != bc)).min(1 + row[j].min(prev[j + 1]));
            if i > 0 && j > 0 && ac == b[j - 1] && bc == a[i - 1] {
                d = d.min(1 + prev2[j - 1]);
            }
            row[j + 1] = d;
            best = best.min(d);
        }
        if usize::from(best) > max {
            return None;
        }
        std::mem::swap(&mut prev2, &mut prev);
        std::mem::swap(&mut prev, &mut row);
    }
    (usize::from(prev[b.len()]) <= max).then_some(prev[b.len()])
}
