//! RecyclerView exposes a position and a pixel offset rather than a logical
//! scroll value. When key anchoring is disabled, reconstruct the old origin
//! from the change alone. The default anchored path stays entirely native.
use rnkit_list::{Change, Source};

fn previous_top(s: &Source, c: Change, first: usize) -> u64 {
    match c {
        Change::Prepend { count, extent, .. } => s.top(first + count).saturating_sub(extent),
        Change::Insert { index, count, .. } if first >= index => {
            s.top(first + count) - (s.top(index + count) - s.top(index))
        }
        Change::Remove { index, height, .. } if first > index => {
            s.top(first - 1) + u64::from(height)
        }
        Change::Update { index, delta, .. } if first > index => {
            s.top(first).saturating_add_signed(-i64::from(delta))
        }
        Change::Move {
            from, to, old_top, ..
        } => {
            if first == from {
                old_top
            } else if from < first && first <= to {
                s.top(first - 1) + s.height(to)
            } else if to <= first && first < from {
                s.top(first + 1) - s.height(to)
            } else {
                s.top(first)
            }
        }
        _ => s.top(first),
    }
}

pub(super) fn absolute(s: &Source, c: Change, first: usize, y: i32, density: f64) -> (i32, i32) {
    if s.is_empty() || !density.is_finite() || density <= 0. {
        return (0, 0);
    }
    let offset =
        (previous_top(s, c, first) as f64 - f64::from(y) / density).clamp(0., s.extent() as f64);
    let next = s.at(offset as u64).min(s.len() - 1);
    let top = ((s.top(next) as f64 - offset) * density).round();
    (next as i32, top as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_list::list;
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn old_offsets_survive_resize_insert_delete_and_both_move_directions() {
        let rows = list(0..60u64)
            .key(|i| *i)
            .render(u64::to_string)
            .preserve_scroll_position(false);
        let h = rows.handle();
        let s = rows.source();
        let mut mount = s.mount();
        let before = Rc::new(RefCell::new(Vec::new()));
        let previous = before.clone();
        let snapshot = move || (0..s.len()).map(|i| s.top(i)).collect::<Vec<_>>();
        *before.borrow_mut() = snapshot();
        let source = rows.source();
        mount.listen(move |c| {
            for (i, top) in previous.borrow().iter().enumerate() {
                assert_eq!(previous_top(&source, c, i), *top, "{c:?} at {i}");
                for y in [0, -19, 22] {
                    let density = 2.625;
                    let (index, px) = absolute(&source, c, i, y, density);
                    let actual = source.top(index as usize) as f64 * density - f64::from(px);
                    let expected = (*top as f64 * density - f64::from(y))
                        .clamp(0., source.extent() as f64 * density);
                    assert!(
                        (actual - expected).abs() <= 0.51,
                        "{c:?} at {i} {actual} vs {expected}"
                    );
                }
            }
            *previous.borrow_mut() = snapshot();
        });
        h.set_height(5, 81).unwrap();
        h.set_height(31, 25).unwrap();
        h.move_before(31, 3).unwrap();
        h.move_after(5, 49).unwrap();
        h.remove(5).unwrap();
        h.insert_before(13, [70, 71, 72]).unwrap();
        h.prepend(90..120).unwrap();
        h.remove(119).unwrap();
        h.remove(59).unwrap();
    }
}
