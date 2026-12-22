//! Each end of the deque stores compact heights and a Fenwick tree over
//! complete blocks. A partial block needs no index entry. Random access to an
//! individual row is constant time, even when heights have been measured.
const BLOCK: usize = 16;

#[derive(Default)]
pub(super) struct Heights {
    rows: Vec<u16>,
    nodes: Vec<u64>,
    // Heights are positive. Zero means rows may have different heights.
    uniform: u16,
    extent: u64,
}

#[inline]
fn span(n: usize) -> usize {
    n & n.wrapping_neg()
}

#[inline]
fn total(values: &[u16]) -> u64 {
    values.iter().map(|&h| u32::from(h)).sum::<u32>().into()
}

impl Heights {
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn extent(&self) -> u64 {
        self.extent
    }

    pub fn sum(&self, n: usize) -> u64 {
        if n == self.len() {
            return self.extent;
        }
        if self.uniform != 0 {
            return n as u64 * u64::from(self.uniform);
        }
        let mut i = n / BLOCK;
        let mut sum = total(&self.rows[i * BLOCK..n]);
        while i > 0 {
            sum += self.nodes[i - 1];
            i &= i - 1;
        }
        sum
    }

    /// Find the longest prefix fitting in y, then check at most one block.
    #[inline]
    pub fn at(&self, y: u64) -> usize {
        if self.uniform != 0 {
            return (y / u64::from(self.uniform)).min(self.len() as u64) as usize;
        }
        if y >= self.extent {
            return self.len();
        }
        self.measured_at(y)
    }

    fn measured_at(&self, mut y: u64) -> usize {
        let mut pos = 0;
        let mut step = self.nodes.len().next_power_of_two();
        while step > 0 {
            let next = pos + step;
            if next <= self.nodes.len() && self.nodes[next - 1] <= y {
                y -= self.nodes[next - 1];
                pos = next;
            }
            step >>= 1;
        }
        let mut row = pos * BLOCK;
        for &height in &self.rows[row..] {
            if y < u64::from(height) {
                break;
            }
            y -= u64::from(height);
            row += 1;
        }
        row
    }

    // Reuse the unchanged prefix. Each completed block contributes to just
    // one later node as its left sibling during a rebuild.
    fn rebuild_from(&mut self, first: usize) {
        self.nodes.truncate(first);
        self.nodes.reserve(self.len() / BLOCK - first);
        for block in self.rows[first * BLOCK..].as_chunks::<BLOCK>().0 {
            let mut sum = total(block);
            let mut child = self.nodes.len();
            let start = child & (child + 1);
            while child > start {
                sum += self.nodes[child - 1];
                child &= child - 1;
            }
            self.nodes.push(sum);
        }
    }

    pub fn extend(&mut self, count: usize, h: u16) {
        if self.rows.is_empty() {
            self.uniform = h;
            // Leave room for another page of results.
            let capacity = count + count.min(256);
            self.rows.reserve(capacity);
            self.nodes.reserve(capacity / BLOCK);
        }
        self.extent += count as u64 * u64::from(h);
        self.rows.resize(self.len() + count, h);
        let old = self.nodes.len();
        if self.uniform == h {
            let one = BLOCK as u64 * u64::from(h);
            self.nodes
                .extend((old + 1..=self.len() / BLOCK).map(|i| span(i) as u64 * one));
        } else {
            self.uniform = 0;
            self.rebuild_from(old);
        }
    }

    pub fn insert(&mut self, at: usize, n: usize, h: u16) {
        if self.uniform == h || at == self.len() {
            self.extend(n, h);
        } else {
            self.uniform = 0;
            self.extent += n as u64 * u64::from(h);
            self.rows.splice(at..at, std::iter::repeat_n(h, n));
            self.rebuild_from(at / BLOCK);
        }
    }

    pub fn remove(&mut self, at: usize) -> u16 {
        self.extent -= u64::from(self.rows[at]);
        if self.uniform != 0 || at + 1 == self.len() {
            let h = self.rows.pop().unwrap();
            self.nodes.truncate(self.len() / BLOCK);
            return h;
        }
        let h = self.rows.remove(at);
        self.rebuild_from(at / BLOCK);
        h
    }

    pub(super) fn height(&self, index: usize) -> u16 {
        self.rows[index]
    }

    pub fn set(&mut self, index: usize, height: u16) -> i32 {
        let delta = i32::from(height) - i32::from(self.height(index));
        if delta != 0 {
            self.uniform = 0;
            self.rows[index] = height;
            self.extent = self.extent.checked_add_signed(delta.into()).unwrap();
            let mut i = index / BLOCK + 1;
            while i <= self.nodes.len() {
                self.nodes[i - 1] = self.nodes[i - 1].checked_add_signed(delta.into()).unwrap();
                i += span(i);
            }
        }
        delta
    }
}
