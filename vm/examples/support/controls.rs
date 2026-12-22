//! A small host for the Reader's stack, text and button transport.
//! Validate the entire batch before calling any platform method.
use rnkit_core::{Ids, ViewId};
use rnkit_renderer::{Axis, Kind, Layout, Renderer};
use std::collections::HashMap;

enum Op<'a> {
    Create(u64, u64, Kind, Layout),
    Text(u64, &'a str),
    Enabled(u64, bool),
}

type Nodes = HashMap<u64, Kind>;
fn parse<'a>(mut buf: &'a [u8], existing: Option<&Nodes>) -> Option<Vec<Op<'a>>> {
    fn array<const N: usize>(buf: &mut &[u8]) -> Option<[u8; N]> {
        buf.split_off(..N)?.try_into().ok()
    }
    let mut created = Nodes::new();
    let mut ops = Vec::new();
    while !buf.is_empty() {
        let tag = buf.split_off_first()?;
        let id = u64::from_le_bytes(array(&mut buf)?);
        if id == 0 {
            return None;
        }
        // The high bits of a creation record announce a size that fills.
        let fills = *tag == 1 | 15 << 4;
        let tag = if fills { &1 } else { tag };
        let kind = || existing.unwrap_or(&created).get(&id);
        ops.push(match *tag {
            1..=4 if existing.is_none() => {
                let parent = u64::from_le_bytes(array(&mut buf)?);
                if !((created.is_empty() && parent == 0)
                    || matches!(created.get(&parent), Some(Kind::Stack(_))))
                {
                    return None;
                }
                let kind = match tag {
                    1 => Kind::Stack(Axis::Vertical),
                    2 => Kind::Stack(Axis::Horizontal),
                    3 => Kind::Text,
                    _ => Kind::Button,
                };
                if created.insert(id, kind.clone()).is_some() {
                    return None;
                }
                let mut length = || Some(u16::from_le_bytes(array(&mut buf)?));
                let mut layout = Layout {
                    min_width: length()?,
                    min_height: length()?,
                    gap: length()?,
                    padding: length()?,
                    ..Layout::default()
                };
                if fills {
                    let [15, fill, 0, 0, 0, 0, 0, 0, 0, 0] = array(&mut buf)? else {
                        return None;
                    };
                    (layout.fill_width, layout.fill_height) = (fill & 16 != 0, fill & 32 != 0);
                }
                Op::Create(id, parent, kind, layout)
            }
            5 if matches!(kind(), Some(Kind::Text | Kind::Button)) => {
                let len = u32::from_le_bytes(array(&mut buf)?) as usize;
                let value = std::str::from_utf8(buf.split_off(..len)?).ok()?;
                Op::Text(id, value)
            }
            6 if matches!(kind(), Some(Kind::Button)) => Op::Enabled(
                id,
                match buf.split_off_first()? {
                    0 => false,
                    1 => true,
                    _ => return None,
                },
            ),
            _ => return None,
        });
    }
    (existing.is_some() || !created.is_empty()).then_some(ops)
}

#[derive(Default)]
pub struct Controls {
    ids: Ids,
    nodes: Nodes,
    native: HashMap<u64, ViewId>,
    order: Vec<u64>,
}

impl Controls {
    pub fn accepts(buf: &[u8]) -> bool {
        parse(buf, None).is_some()
    }

    pub fn button(&self, view: ViewId) -> Option<u64> {
        self.native.iter().find_map(|(&key, &id)| {
            (id == view && matches!(self.nodes[&key], Kind::Button)).then_some(key)
        })
    }

    pub fn clear(&mut self, renderer: &mut impl Renderer) {
        for key in self.order.drain(..).rev() {
            renderer.remove(self.native.remove(&key).unwrap());
        }
        self.nodes.clear();
    }

    pub fn apply(&mut self, renderer: &mut impl Renderer, bytes: &[u8], full: bool) -> bool {
        let Some(ops) = parse(bytes, (!full).then_some(&self.nodes)) else {
            return false;
        };
        if full {
            self.clear(renderer);
        }
        for op in ops {
            match op {
                Op::Create(key, parent, kind, layout) => {
                    let id = self.ids.view();
                    self.order.push(key);
                    self.native.insert(key, id);
                    self.nodes.insert(key, kind.clone());
                    renderer.create(id, self.native.get(&parent).copied(), kind, layout);
                }
                Op::Text(key, text) => renderer.set_text(self.native[&key], text),
                Op::Enabled(key, enabled) => renderer.set_enabled(self.native[&key], enabled),
            }
        }
        true
    }
}
