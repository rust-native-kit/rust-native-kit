use rnkit_game_ai::{
    Status::*,
    TreeNode::*,
    tree::{MAX_TREE_DEPTH, MAX_TREE_NODES},
    *,
};

type Node = TreeNode<&'static str, bool>;
#[derive(Default)]
struct World {
    visible: bool,
    actions: Vec<(&'static str, usize, u64)>,
}
impl BehaviorContext<&'static str, bool> for World {
    fn test(&mut self, c: &bool) -> bool {
        self.visible == *c
    }
    fn action(&mut self, a: &&'static str, t: ActionTick) -> Status {
        self.actions.push((a, t.node, t.elapsed));
        match *a {
            "hold" => Running,
            "lost" => Failure,
            "walk" if t.elapsed < 2 => Running,
            _ => Success,
        }
    }
    fn cancel(&mut self, a: &&'static str, id: usize) {
        self.actions.push((a, id, u64::MAX));
    }
}
fn tree(nodes: Vec<Node>) -> BehaviorTree<&'static str, bool> {
    BehaviorTree::compile(0, nodes).unwrap()
}

#[test]
fn reactive_branch_cancels_before_starting_another_intent() {
    let t = tree(vec![
        Branch {
            condition: true,
            yes: 1,
            no: 2,
        },
        Sequence(vec![3, 4]),
        Action("hold"),
        Action("walk"),
        Action("strike"),
    ]);
    let (mut a, mut b) = (t.runner(), t.runner());
    let (mut x, mut y) = (World::default(), World::default());
    assert_eq!(a.tick(&mut x), Running);
    assert_eq!(b.tick(&mut y), Running);
    x.visible = true;
    assert_eq!(a.tick(&mut x), Running);
    assert_eq!(a.active_path().collect::<Vec<_>>(), [0, 1, 3]);
    assert_eq!(b.active_path().collect::<Vec<_>>(), [0, 2]);
    assert_eq!(
        x.actions,
        [("hold", 2, 0), ("hold", 2, u64::MAX), ("walk", 3, 0)]
    );
    assert_eq!(a.tick(&mut x), Running);
    assert_eq!(a.tick(&mut x), Success);
    assert_eq!(
        &x.actions[3..],
        &[("walk", 3, 1), ("walk", 3, 2), ("strike", 4, 0)]
    );
    assert_eq!(a.active_path().len(), 0);
    a.cancel(&mut x);
    assert_eq!(x.actions.len(), 6);
    b.cancel(&mut y);
    b.cancel(&mut y);
    assert_eq!(y.actions, [("hold", 2, 0), ("hold", 2, u64::MAX)]);
}

#[test]
fn selector_resumes_without_replaying_success_or_failure() {
    let t = tree(vec![
        Sequence(vec![1, 2, 3]),
        Action("start"),
        Selector(vec![4, 5, 6]),
        Action("end"),
        Action("lost"),
        Action("walk"),
        Action("unexpected"),
    ]);
    let mut actor = t.runner();
    let mut context = World::default();
    for expected in [Running, Running, Success] {
        assert_eq!(actor.tick(&mut context), expected);
    }
    assert_eq!(
        context
            .actions
            .iter()
            .map(|&(n, _, _)| n)
            .collect::<Vec<_>>(),
        ["start", "lost", "walk", "walk", "walk", "end"]
    );
}

#[test]
fn timers_are_fixed_ticks_and_timeouts_interrupt_once() {
    let t = tree(vec![
        Sequence(vec![1, 2, 3]),
        Wait(2),
        Repeat { count: 3, child: 4 },
        Timeout { ticks: 2, child: 5 },
        Action("strike"),
        Action("hold"),
    ]);
    let mut actor = t.runner();
    let mut w = World::default();
    for n in [0, 0, 1, 2, 4, 5] {
        assert_eq!(actor.tick(&mut w), Running);
        assert_eq!(w.actions.len(), n);
    }
    assert_eq!(actor.tick(&mut w), Failure);
    assert_eq!(
        &w.actions[3..],
        &[("hold", 5, 0), ("hold", 5, 1), ("hold", 5, u64::MAX)]
    );
    assert_eq!(actor.tick(&mut w), Running);
    assert_eq!(w.actions.len(), 6);
    let empty = tree(vec![Repeat { count: 0, child: 1 }, Action("walk")]);
    assert_eq!(empty.runner().tick(&mut w), Success);
    assert_eq!(w.actions.len(), 6);
}

#[test]
fn a_guard_can_abort_a_nested_task_and_fall_through_in_one_tick() {
    let mut r = tree(vec![
        Selector(vec![1, 2]),
        Guard {
            condition: true,
            child: 3,
        },
        Invert(4),
        Sequence(vec![5, 6]),
        Condition(true),
        Wait(0),
        Action("hold"),
    ])
    .runner();
    let mut w = World {
        visible: true,
        ..Default::default()
    };
    assert_eq!(r.tick(&mut w), Running);
    w.visible = false;
    assert_eq!(r.tick(&mut w), Success);
    assert_eq!(w.actions, [("hold", 6, 0), ("hold", 6, u64::MAX)]);
}
#[test]
fn bad_references_cycles_or_unbounded_graphs_fail_before_any_actions_run() {
    let bad = |nodes: Vec<Node>| BehaviorTree::compile(0, nodes).unwrap_err();
    assert_eq!(bad(vec![]), TreeError::Empty);
    assert_eq!(bad(vec![Invert(0)]), TreeError::Reused(0));
    assert_eq!(bad(vec![Wait(0), Wait(1)]), TreeError::Unreachable(1));
    assert_eq!(bad(vec![Sequence(vec![])]), TreeError::EmptyGroup(0));
    assert_eq!(
        bad(vec![Selector(vec![1, 1]), Wait(1)]),
        TreeError::Reused(1)
    );
    assert_eq!(bad(vec![Invert(6)]), TreeError::Missing(6));
    assert_eq!(bad(vec![Wait(0); MAX_TREE_NODES + 1]), TreeError::TooLarge);
    let mut deep: Vec<Node> = (1..=MAX_TREE_DEPTH).map(Invert).collect();
    deep.push(Wait(0));
    assert_eq!(bad(deep), TreeError::TooDeep(MAX_TREE_DEPTH));
}
