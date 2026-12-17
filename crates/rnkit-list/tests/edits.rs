use rnkit_list::{Change, ListError, Source, list};
use std::{cell::RefCell, rc::Rc};

fn check(source: &Source, reference: &[(u64, u16)]) {
    assert_eq!(source.len(), reference.len());
    let mut top = 0;
    for (index, &(key, h)) in reference.iter().enumerate() {
        assert_eq!(source.key(index), Some(key));
        assert_eq!(source.index_of(key), Some(index), "wrong index for {key}");
        assert_eq!(source.top(index), top);
        assert_eq!(source.at(top), index);
        assert_eq!(source.height(index), u64::from(h));
        top += u64::from(h);
        assert_eq!(source.at(top - 1), index);
    }
    assert_eq!(source.extent(), top);
    assert_eq!(source.at(top), source.len());
    assert_eq!(source.key(source.len()), None);
    assert_eq!(source.height(source.len()), 0);
    assert_eq!(source.height(usize::MAX), 0);
    assert_eq!(source.top(usize::MAX), top);
    assert_eq!(source.at(u64::MAX), source.len());
}

#[test]
fn moves_preserve_height_and_fractional_position() {
    let rows = list(10..24u64)
        .key(|i| *i)
        .row_height(40)
        .render(u64::to_string);
    let h = rows.handle();
    let source = rows.source();
    let mut mount = source.mount();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let events = changes.clone();
    mount.listen(move |c| events.borrow_mut().push(c));
    let offset = |y| source.scroll_offset(*changes.borrow().last().unwrap(), y, 80.);
    h.set_height(11, 67).unwrap();
    h.insert_before(11, [80, 81]).unwrap();
    assert_eq!(offset(40.5), 120.5);
    assert_eq!(offset(39.5), 39.5);
    h.insert_after(81, [82]).unwrap();
    assert_eq!(offset(120.5), 160.5);
    h.move_after(11, 16).unwrap();
    assert_eq!(source.key(9), Some(11));
    assert_eq!(source.height(9), 67);
    assert_eq!(offset(185.5), 385.5);
    assert_eq!(offset(227.5), 160.5);
    assert_eq!(offset(426.5), 359.5);
    assert_eq!(offset(427.5), 427.5);
    h.move_before(11, 80).unwrap();
    assert_eq!(offset(385.5), 65.5);
    assert_eq!(offset(43.5), 110.5);
    assert_eq!(offset(39.5), 39.5);
    assert_eq!(h.remove(11), Ok(11));
    assert_eq!(offset(65.5), 40.);
    assert_eq!(offset(109.), 42.);
    assert_eq!(source.index_of(11), None);
    assert_eq!(source.key(1), Some(80));
    h.insert_before(80, [11]).unwrap();
    assert_eq!(source.height(1), 40);
    assert_eq!(source.index_of(11), Some(1));
    let prior = changes.borrow().len();
    h.move_before(11, 11).unwrap();
    h.move_after(11, 10).unwrap();
    h.move_before(11, 80).unwrap();
    h.insert_before(11, []).unwrap();
    assert_eq!(
        h.insert_after(82, [111, 11, 222]),
        Err(ListError::Duplicate(11))
    );
    assert_eq!(
        h.insert_before(80, [111, 111]),
        Err(ListError::Duplicate(111))
    );
    assert_eq!(h.insert_before(300, []), Err(ListError::Missing(300)));
    assert_eq!(h.move_before(80, 300), Err(ListError::Missing(300)));
    assert_eq!(h.move_after(111, 80), Err(ListError::Missing(111)));
    assert_eq!(h.remove(111), Err(ListError::Missing(111)));
    assert_eq!(changes.borrow().len(), prior);
    assert_eq!(source.index_of(111), None);
    h.clear().unwrap();
    assert!(source.is_empty());
    assert_eq!(offset(200.), 0.);
    h.clear().unwrap();
    assert_eq!(changes.borrow().len(), prior + 1);
    assert_eq!(changes.borrow().last(), Some(&Change::Clear));
    h.append([11]).unwrap();
    assert_eq!(h.remove(11), Ok(11));
    h.prepend([11]).unwrap();
    check(&source, &[(11, 40)]);
    drop((source, mount, rows));
    assert_eq!(h.clear(), Err(ListError::Detached));
    assert_eq!(h.remove(11), Err(ListError::Detached));
    assert_eq!(h.move_before(11, 13), Err(ListError::Detached));
    assert_eq!(h.insert_before(11, [12]), Err(ListError::Detached));
}

#[test]
fn edits_can_leave_the_absolute_offset_unchanged() {
    let rows = list(0..30u64)
        .key(|i| *i)
        .render(u64::to_string)
        .preserve_scroll_position(false);
    let h = rows.handle();
    let s = rows.source();
    let mut mount = s.mount();
    mount.listen(move |change| assert_eq!(s.scroll_offset(change, 200., 160.), 200.));
    h.insert_after(2, [44, 45]).unwrap();
    h.remove(2).unwrap();
    h.move_before(24, 1).unwrap();
    h.move_after(4, 26).unwrap();
}

#[test]
fn mixed_edits_match_a_flat_reference_on_both_sides_of_the_seam() {
    for factor in [1, 0x9e37_79b9_7f4a_7c15u64] {
        let key = |x: u64| x.wrapping_sub(6).wrapping_mul(factor);
        let rows = list((7..40).map(key))
            .key(|x| *x)
            .row_height(37)
            .render(u64::to_string);
        let h = rows.handle();
        let s = rows.source();
        h.prepend((0..7).map(key)).unwrap();
        let mut v: Vec<_> = (0..40).map(|i| (key(i), 37u16)).collect();
        let mut rng = 42u64;
        let mut next = 40;
        let mut draw = || {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            (rng >> 32) as usize
        };
        for step in 0..1700 {
            let at = draw() % v.len();
            let other = draw() % v.len();
            let id = v[at].0;
            let choice = if v.len() > 175 {
                9
            } else if v.len() < 12 {
                0
            } else {
                draw() % 13
            };
            match choice {
                0..=3 => {
                    let n = 1 + (draw() % 3) as u64;
                    let keys: Vec<_> = (next..next + n).map(key).collect();
                    next += n;
                    let pos = match choice {
                        0 => {
                            h.insert_before(id, keys.clone()).unwrap();
                            at
                        }
                        1 => {
                            h.insert_after(id, keys.clone()).unwrap();
                            at + 1
                        }
                        2 => {
                            h.append(keys.clone()).unwrap();
                            v.len()
                        }
                        _ => {
                            h.prepend(keys.clone()).unwrap();
                            0
                        }
                    };
                    v.splice(pos..pos, keys.into_iter().map(|id| (id, 37)));
                }
                4 | 5 => {
                    let height = if step % 23 == 0 {
                        u16::MAX
                    } else {
                        (draw() % 91 + 1) as u16
                    };
                    h.set_height(id, height).unwrap();
                    v[at].1 = height;
                }
                6..=8 => {
                    let gap = if choice == 6 {
                        h.move_before(id, v[other].0).unwrap();
                        other
                    } else {
                        h.move_after(id, v[other].0).unwrap();
                        other + 1
                    };
                    let item = v.remove(at);
                    v.insert(gap - usize::from(gap > at), item);
                }
                _ => {
                    assert_eq!(h.remove(id), Ok(id));
                    v.remove(at);
                    assert_eq!(s.index_of(id), None);
                    if choice == 12 {
                        h.insert_after(v[0].0, [id]).unwrap();
                        v.insert(1, (id, 37));
                    }
                }
            }
            check(&s, &v);
        }
    }
}

#[test]
fn compaction_retains_measured_rows_when_the_list_shrinks() {
    let rows = list(0..1050u64)
        .key(|k| *k)
        .row_height(16)
        .render(u64::to_string);
    let h = rows.handle();
    h.prepend([u64::MAX]).unwrap();
    h.set_height(1048, 65535).unwrap();
    for i in 0..1048 {
        assert_eq!(h.remove(i), Ok(i));
    }
    h.move_before(1049, u64::MAX).unwrap();
    check(&rows.source(), &[(1049, 16), (u64::MAX, 16), (1048, 65535)]);
}

#[test]
fn short_drags_and_long_jumps_keep_keys_heights_and_wrapped_history() {
    let list = list(600..1200u64).key(|id| *id).render(u64::to_string);
    let h = list.handle();
    h.prepend(0..600).unwrap();
    let mut reference: Vec<_> = (0..1200u64)
        .map(|id| {
            let height = (id % 90 + 1) as u16;
            h.set_height(id, height).unwrap();
            (id, height)
        })
        .collect();
    for (from, to) in [
        (599, 601),
        (818, 562),
        (600, 857),
        (0, 1199),
        (1199, 1),
        (1199, 943),
        (1000, 20),
    ] {
        let item = reference[from];
        let target = reference[to].0;
        if from < to {
            h.move_after(item.0, target).unwrap();
        } else {
            h.move_before(item.0, target).unwrap();
        }
        reference.remove(from);
        reference.insert(to, item);
        check(&list.source(), &reference);
    }
}

#[test]
fn complete_and_partial_blocks_survive_edits_on_either_side() {
    for count in [1, 7, 15, 16, 17, 23, 31, 32, 33, 63, 64, 65, 127, 257] {
        let n = count as u64;
        let rows = list(n..n * 2)
            .key(|v| *v)
            .row_height(u16::MAX)
            .render(u64::to_string);
        let h = rows.handle();
        let data = rows.source();
        h.prepend(0..n).unwrap();
        let mut reference: Vec<_> = (0..n * 2).map(|v| (v, u16::MAX)).collect();
        for i in [0, count - 1, count, 2 * count - 1] {
            let (key, size) = &mut reference[i];
            *size = (i % 3) as u16 + 1;
            h.set_height(*key, *size).unwrap();
        }
        check(&data, &reference);
        for (index, start) in [(1, 1000), (count, 2000), (reference.len() - 1, 3000)] {
            let batch = start..start + 17;
            h.insert_before(reference[index].0, batch.clone()).unwrap();
            reference.splice(index..index, batch.clone().map(|v| (v, u16::MAX)));
            check(&data, &reference);
            for key in batch.rev() {
                let pos = reference.iter().position(|v| v.0 == key).unwrap();
                h.set_height(key, 1).unwrap();
                reference[pos].1 = 1;
                check(&data, &reference);
                h.remove(key).unwrap();
                reference.remove(pos);
            }
            check(&data, &reference);
        }
        // Pop enough rows that both ends have to lose complete blocks.
        while !reference.is_empty() {
            let index = if reference.len() % 2 == 1 {
                0
            } else {
                reference.len() - 1
            };
            let key = reference.remove(index).0;
            assert_eq!(h.remove(key).unwrap(), key);
            if reference.len() <= 65 {
                check(&data, &reference);
            }
        }
        h.append(4000..4033).unwrap();
        check(
            &data,
            &(4000..4033).map(|v| (v, u16::MAX)).collect::<Vec<_>>(),
        );
    }
}
