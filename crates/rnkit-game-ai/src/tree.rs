//! A shared, validated behavior tree. The game owns perception and effects.
//! Each running actor stores only its current branch, with no per-tick cloning.
use std::{fmt, sync::Arc};

pub const MAX_TREE_NODES: usize = 4096;
pub const MAX_TREE_DEPTH: usize = 64;

/// Node references are indices in the vector passed to BehaviorTree::compile.
/// Conditions and actions can be application enums, asset IDs or other data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeNode<A, C> {
    Action(A),
    Condition(C),
    /// Resume the running child. Fail on the first failure.
    Sequence(Vec<usize>),
    /// Resume the running child. Succeed on the first success.
    Selector(Vec<usize>),
    /// Test every tick. Cancel the former branch before entering a new one.
    Branch {
        condition: C,
        yes: usize,
        no: usize,
    },
    /// Cancel and fail immediately if this condition becomes false.
    Guard {
        condition: C,
        child: usize,
    },
    Invert(usize),
    /// Succeed once this many complete fixed ticks have elapsed.
    Wait(u32),
    /// Give the child at most this many ticks, then cancel it and fail.
    Timeout {
        ticks: u32,
        child: usize,
    },
    /// Retry a successful child on the next tick, up to count times in
    /// total. A failure terminates the loop. Zero runs succeed immediately.
    Repeat {
        count: u32,
        child: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Running,
    Success,
    Failure,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionTick {
    pub node: usize,
    /// Zero on entry. Increases on successive ticks of this action.
    pub elapsed: u64,
}

/// A game may share one compiled tree across many actors and pass a different
/// context for each. Consume the resulting intent in normal movement/combat
/// systems. Cancellation is issued only for an interrupted running action.
pub trait BehaviorContext<A, C> {
    fn test(&mut self, condition: &C) -> bool;
    fn action(&mut self, task: &A, tick: ActionTick) -> Status;
    fn cancel(&mut self, _task: &A, _node: usize) {}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeError {
    Empty,
    TooLarge,
    TooDeep(usize),
    Missing(usize),
    EmptyGroup(usize),
    Reused(usize),
    Unreachable(usize),
}
impl fmt::Display for TreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use TreeError::*;
        match *self {
            Empty => f.write_str("A behavior tree needs a root"),
            TooLarge => write!(f, "A behavior tree supports at most {MAX_TREE_NODES} nodes"),
            TooDeep(i) => write!(
                f,
                "Node {i} exceeds the behavior tree depth limit {MAX_TREE_DEPTH}"
            ),
            Missing(i) => write!(f, "Missing behavior tree node {i}"),
            EmptyGroup(i) => write!(f, "Empty branch group at node {i}"),
            Reused(i) => write!(f, "Cycle or shared child at behavior tree node {i}"),
            Unreachable(i) => write!(f, "Unreachable behavior tree node {i}"),
        }
    }
}
impl std::error::Error for TreeError {}

#[derive(Debug)]
pub struct BehaviorTree<A, C> {
    nodes: Arc<[TreeNode<A, C>]>,
    root: usize,
    depth: usize,
}
impl<A, C> Clone for BehaviorTree<A, C> {
    fn clone(&self) -> Self {
        Self {
            nodes: self.nodes.clone(),
            root: self.root,
            depth: self.depth,
        }
    }
}
impl<A, C> BehaviorTree<A, C> {
    /// Check the entire graph before it can replace a running definition.
    pub fn compile(root: usize, nodes: Vec<TreeNode<A, C>>) -> Result<Self, TreeError> {
        if nodes.is_empty() {
            return Err(TreeError::Empty);
        }
        if nodes.len() > MAX_TREE_NODES {
            return Err(TreeError::TooLarge);
        }
        let mut seen = vec![false; nodes.len()];
        let depth = validate(&nodes, &mut seen, root, 1)?;
        if let Some(i) = seen.iter().position(|v| !*v) {
            return Err(TreeError::Unreachable(i));
        }
        Ok(Self {
            nodes: nodes.into(),
            root,
            depth,
        })
    }
    pub fn root(&self) -> usize {
        self.root
    }
    pub fn nodes(&self) -> &[TreeNode<A, C>] {
        &self.nodes
    }
    pub fn depth(&self) -> usize {
        self.depth
    }
    pub fn runner(&self) -> BehaviorRunner<A, C> {
        BehaviorRunner {
            tree: self.clone(),
            stack: Vec::with_capacity(self.depth),
            time: 0,
        }
    }
}

fn validate<A, C>(
    nodes: &[TreeNode<A, C>],
    seen: &mut [bool],
    id: usize,
    depth: usize,
) -> Result<usize, TreeError> {
    use TreeNode::*;
    if depth > MAX_TREE_DEPTH {
        return Err(TreeError::TooDeep(id));
    }
    let node = nodes.get(id).ok_or(TreeError::Missing(id))?;
    if std::mem::replace(&mut seen[id], true) {
        return Err(TreeError::Reused(id));
    }
    let mut descend = |child| validate(nodes, seen, child, depth + 1);
    match node {
        Sequence(children) | Selector(children) => {
            if children.is_empty() {
                return Err(TreeError::EmptyGroup(id));
            }
            let mut deepest = depth;
            for &child in children {
                deepest = deepest.max(descend(child)?);
            }
            Ok(deepest)
        }
        Branch { yes, no, .. } => Ok(descend(*yes)?.max(descend(*no)?)),
        Timeout { child, .. } | Guard { child, .. } | Repeat { child, .. } | Invert(child) => {
            descend(*child)
        }
        Wait(_) | Action(_) | Condition(_) => Ok(depth),
    }
}

struct Frame {
    node: usize,
    start: u64,
    cursor: u32,
}

/// State for a single actor. Call cancel before abandoning a live actor if
/// its actions own external work. The next tick after a terminal result
/// begins a fresh evaluation from the root.
pub struct BehaviorRunner<A, C> {
    tree: BehaviorTree<A, C>,
    stack: Vec<Frame>,
    time: u64,
}
impl<A, C> BehaviorRunner<A, C> {
    pub fn active_path(&self) -> impl ExactSizeIterator<Item = usize> + '_ {
        self.stack.iter().map(|f| f.node)
    }
    pub fn tick(&mut self, context: &mut impl BehaviorContext<A, C>) -> Status {
        let now = self.time;
        self.time = self.time.wrapping_add(1);
        visit(
            &self.tree.nodes,
            self.tree.root,
            0,
            now,
            &mut self.stack,
            context,
        )
    }
    pub fn cancel(&mut self, context: &mut impl BehaviorContext<A, C>) {
        abort(&self.tree.nodes, 0, &mut self.stack, context);
    }
}

fn abort<A, C>(
    nodes: &[TreeNode<A, C>],
    depth: usize,
    stack: &mut Vec<Frame>,
    ctx: &mut impl BehaviorContext<A, C>,
) {
    while stack.len() > depth {
        let frame = stack.pop().unwrap();
        if let TreeNode::Action(task) = &nodes[frame.node] {
            ctx.cancel(task, frame.node);
        }
    }
}

fn visit<A, C>(
    nodes: &[TreeNode<A, C>],
    id: usize,
    depth: usize,
    now: u64,
    stack: &mut Vec<Frame>,
    ctx: &mut impl BehaviorContext<A, C>,
) -> Status {
    use Status::*;
    use TreeNode::*;
    if stack.get(depth).is_none_or(|f| f.node != id) {
        abort(nodes, depth, stack, ctx);
        stack.push(Frame {
            node: id,
            start: now,
            cursor: 0,
        });
    }
    let elapsed = now.wrapping_sub(stack[depth].start);
    let result = match &nodes[id] {
        Action(task) => ctx.action(task, ActionTick { node: id, elapsed }),
        Condition(test) => {
            if ctx.test(test) {
                Success
            } else {
                Failure
            }
        }
        Wait(delay) => {
            if elapsed >= u64::from(*delay) {
                Success
            } else {
                Running
            }
        }
        Sequence(list) | Selector(list) => {
            let sequence = matches!(&nodes[id], Sequence(_));
            loop {
                let i = stack[depth].cursor as usize;
                let Some(&child) = list.get(i) else {
                    break if sequence { Success } else { Failure };
                };
                let status = visit(nodes, child, depth + 1, now, stack, ctx);
                if status == Running || (status == Failure) == sequence {
                    break status;
                }
                stack[depth].cursor += 1;
            }
        }
        Branch { condition, yes, no } => {
            let next = if ctx.test(condition) { *yes } else { *no };
            visit(nodes, next, depth + 1, now, stack, ctx)
        }
        Guard { condition, child } => {
            if ctx.test(condition) {
                visit(nodes, *child, depth + 1, now, stack, ctx)
            } else {
                Failure
            }
        }
        Invert(child) => match visit(nodes, *child, depth + 1, now, stack, ctx) {
            Success => Failure,
            Failure => Success,
            Running => Running,
        },
        Timeout { ticks, child } => {
            if elapsed >= u64::from(*ticks) {
                Failure
            } else {
                visit(nodes, *child, depth + 1, now, stack, ctx)
            }
        }
        Repeat { count, child } => {
            if *count == 0 {
                Success
            } else {
                match visit(nodes, *child, depth + 1, now, stack, ctx) {
                    Success => {
                        stack[depth].cursor += 1;
                        if stack[depth].cursor == *count {
                            Success
                        } else {
                            Running
                        }
                    }
                    other => other,
                }
            }
        }
    };
    if result != Running {
        // Guard and timeout can terminate without ticking a live child.
        abort(nodes, depth + 1, stack, ctx);
        stack.pop();
    }
    result
}
