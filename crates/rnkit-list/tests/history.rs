use rnkit_list::{Change, Follow, ListError, list, lookup};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[test]
fn first_page_has_no_anchor_to_move() {
    let chat = list([]).key(|id: &u64| *id).render(u64::to_string);
    let mut mount = chat.source().mount();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let log = changes.clone();
    mount.listen(move |change| log.borrow_mut().push(change));
    chat.handle().prepend(100..200).unwrap();
    chat.handle().prepend(0..100).unwrap();
    assert_eq!(
        changes.borrow().as_slice(),
        &[false, true].map(|preserve| Change::Prepend {
            count: 100,
            extent: 4800,
            preserve,
        })
    );
}

#[test]
fn hundred_thousand_rows_are_lazy_and_keep_stable_keys() {
    let rendered = Rc::new(Cell::new(0));
    let count = rendered.clone();
    let chat = list(100..100_100u64)
        .key(|id| *id)
        .render(move |id| {
            count.set(count.get() + 1);
            id.to_string()
        })
        .follow_end(Follow::WhenAtEnd);
    let source = chat.source();
    let mut mount = source.mount();
    let token = mount.token();
    let handle = chat.handle();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let log = changes.clone();
    mount.listen(move |c| {
        assert!(lookup(token).is_some());
        log.borrow_mut().push(c)
    });
    assert_eq!(rendered.get(), 0);
    let y = 48 * 50_000 + 19;
    let key = source.key(source.at(y)).unwrap();
    for i in 50_000..50_005 {
        assert!(source.text(i).is_some());
    }
    handle.prepend(0..100).unwrap();
    handle.set_height(5, 248).unwrap();
    handle.replace(key, key).unwrap();
    handle.scroll_to_key(key).unwrap();
    handle.append([100_100]).unwrap();
    let new_y = y + 4800 + 200;
    let index = source.at(new_y);
    assert_eq!(
        (source.key(index), new_y - source.top(index)),
        (Some(key), 19)
    );
    assert_eq!(rendered.get(), 5);
    assert_eq!(
        changes.borrow().as_slice(),
        &[
            Change::Prepend {
                count: 100,
                extent: 4800,
                preserve: true
            },
            Change::Update {
                index: 5,
                top: 240,
                delta: 200,
                preserve: true
            },
            Change::Update {
                index,
                top: new_y - 19,
                delta: 0,
                preserve: true
            },
            Change::Scroll { index, end: false },
            Change::Append {
                count: 1,
                follow: Follow::WhenAtEnd
            }
        ]
    );
    drop(chat);
    drop(source);
    drop(mount);
    assert!(lookup(token).is_none());
    assert_eq!(handle.append([1]), Err(ListError::Detached));
}
#[test]
fn duplicate_batches_are_atomic_and_heights_remain_indexed() {
    let chat = list(100..140u64).key(|id| *id).render(u64::to_string);
    let h = chat.handle();
    let rows = chat.source();
    assert_eq!(h.prepend([99, 98, 100]), Err(ListError::Duplicate(100)));
    assert_eq!(h.append([141, 141]), Err(ListError::Duplicate(141)));
    assert_eq!(h.replace(101, 102), Err(ListError::KeyChanged));
    assert_eq!(h.set_height(0, 1), Err(ListError::Missing(0)));
    assert_eq!(rows.len(), 40);
    h.prepend(50..100).unwrap();
    h.prepend(0..50).unwrap();
    h.append(140..200).unwrap();
    for i in (0..200).rev() {
        h.set_height(i, (i % 67 + 1) as u16).unwrap()
    }
    let mut y = 0;
    for i in 0..200 {
        let n = i as u64 % 67 + 1;
        assert_eq!(
            (rows.top(i), rows.key(i), rows.at(y), rows.at(y + n - 1)),
            (y, Some(i as u64), i, i)
        );
        y += n;
    }
    assert_eq!((rows.extent(), rows.at(y)), (y, 200));
}

#[test]
fn remount_retires_callbacks_and_does_not_retain_rows() {
    let calls = Rc::new(Cell::new(0));
    for _ in 0..100 {
        let rows = list(Vec::<u64>::new()).key(|n| *n).render(u64::to_string);
        let data = rows.source();
        assert_eq!(data.at(0), 0);
        let h = rows.handle();
        for i in 0..2 {
            let mut mount = data.mount();
            let token = mount.token();
            let seen = calls.clone();
            mount.listen(move |_| seen.set(seen.get() + 1));
            h.append([i]).unwrap();
            drop(mount);
            assert!(lookup(token).is_none());
            h.scroll_to_end();
        }
        drop(rows);
        drop(data);
        assert_eq!(h.prepend([3]), Err(ListError::Detached));
    }
    assert_eq!(calls.get(), 200);
    assert_eq!(Rc::strong_count(&calls), 1);
}

#[test]
fn mixed_history_matches_a_linear_model_across_resizes_and_failed_batches() {
    for stride in [1_u64, 0x9e37_79b9_7f4a_7c15] {
        let key = |slot: i64| (slot as u64).wrapping_mul(stride);
        let rows = list(std::iter::empty::<u64>())
            .key(|&k| k)
            .row_height(37)
            .render(u64::to_string);
        let h = rows.handle();
        let data = rows.source();
        let mut items = Vec::new();
        let mut first = 0_i64;
        let mut last = 0_i64;
        let mut seed = 0xb461_3109_344b_2fa1_u64;
        for step in 0..320 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let width = ((seed >> 18) % 5 + 1) as i64;
            match step % 7 {
                0 | 1 => {
                    let keys: Vec<_> = (first - width..first).map(key).collect();
                    h.prepend(keys.clone()).unwrap();
                    first -= width;
                    items.splice(..0, keys.into_iter().map(|key| (key, 37u16)));
                }
                2 | 3 => {
                    let keys: Vec<_> = (last..last + width).map(key).collect();
                    h.append(keys.clone()).unwrap();
                    last += width;
                    items.extend(keys.into_iter().map(|key| (key, 37u16)));
                }
                4 => {
                    let used = items[items.len() / 2].0;
                    assert_eq!(h.append([key(last), used]), Err(ListError::Duplicate(used)));
                    assert_eq!(
                        h.prepend([key(first - 1), key(first - 1)]),
                        Err(ListError::Duplicate(key(first - 1)))
                    );
                    assert_eq!(
                        h.scroll_to_key(key(last)),
                        Err(ListError::Missing(key(last)))
                    );
                }
                _ => {
                    let i = (seed >> 32) as usize % items.len();
                    let height = if step % 11 == 0 {
                        u16::MAX
                    } else {
                        (seed as u16).max(1)
                    };
                    h.set_height(items[i].0, height).unwrap();
                    h.set_height(items[i].0, height).unwrap();
                    items[i].1 = height;
                }
            }
            assert_eq!(items.len(), data.len());
            let mut start = 0;
            for (i, &(id, height)) in items.iter().enumerate() {
                assert_eq!(data.key(i), Some(id));
                assert_eq!(data.top(i), start);
                assert_eq!(data.at(start), i);
                assert_eq!(data.height(i), u64::from(height));
                start += u64::from(height);
                assert_eq!(data.at(start - 1), i);
            }
            assert_eq!(data.extent(), start);
            assert_eq!(data.at(start), items.len());
            assert_eq!(data.at(u64::MAX), items.len());
        }
    }
}

#[test]
fn a_large_uniform_range_preserves_64_bit_offsets_at_the_first_late_resize() {
    let rows = list(0..100_000u64)
        .key(|&i| i)
        .row_height(u16::MAX)
        .render(u64::to_string);
    let data = rows.source();
    let total = 100_000u64 * u64::from(u16::MAX);
    assert_eq!(data.at(total - 1), 99_999);
    assert_eq!(data.at(u64::MAX), 100_000);
    rows.handle().set_height(65_535, 1).unwrap();
    assert_eq!(data.at(data.top(65_535) + 1), 65_536);
    assert_eq!(data.extent(), total - 65_534);
    assert_eq!(data.height(65_535), 1);
}

#[test]
fn a_local_send_moves_to_the_end_in_one_change_without_changing_the_readers_policy() {
    let messages = list(0..100_u64)
        .key(|id| *id)
        .row_height(48)
        .render(u64::to_string)
        .follow_end(Follow::WhenAtEnd);
    let handle = messages.handle();
    let source = messages.source();
    let mut mount = source.mount();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let log = changes.clone();
    mount.listen(move |change| log.borrow_mut().push(change));
    let update = |count, follow| {
        let expected = Change::Append { count, follow };
        assert_eq!(std::mem::take(&mut *changes.borrow_mut()), [expected]);
        expected
    };
    let old_end = 100. * 48. - 192.;
    handle
        .append_with_follow([100, 101], Follow::Always)
        .unwrap();
    let send = update(2, Follow::Always);
    let end = old_end + 96.;
    for y in [0., 37.5, old_end] {
        assert_eq!(source.scroll_offset(send, y, 192.), end);
    }
    handle.append([102]).unwrap();
    let incoming = update(1, Follow::WhenAtEnd);
    assert_eq!(source.scroll_offset(incoming, 37.5, 192.), 37.5);
    assert_eq!(source.scroll_offset(incoming, end, 192.), end + 48.);
    handle.append_with_follow([103], Follow::Never).unwrap();
    assert_eq!(
        source.scroll_offset(update(1, Follow::Never), end + 48., 192.),
        end + 48.
    );
    handle.append_with_follow([], Follow::Always).unwrap();
    assert_eq!(
        handle.append_with_follow([104, 102], Follow::Always),
        Err(ListError::Duplicate(102))
    );
    assert!(changes.borrow().is_empty());
    assert_eq!(source.len(), 104);
}
