//! Runs a scene's behavior rules. They decide where to go. The patrol of the
//! same actor finds the way and moves.
use super::*;
use crate::{
    ai::{ActionTick, BehaviorContext, BehaviorRunner, BehaviorTree, Status, TreeNode},
    scene::{Brain, BrainLine, BrainOp, BrainStep, BrainTest},
};

/// Something the rules told the game code in the most recent tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrainEvent {
    pub node: NodeId,
    pub name: Arc<str>,
    /// The rules wait until [`ScenePlayer::answer_brain`].
    pub question: bool,
}
/// Values and progress of one actor's rules.
#[derive(Component, Clone, Debug)]
pub struct SceneBrain {
    pub(super) lines: Arc<[BrainLine]>,
    names: Box<[String]>,
    values: Box<[f32]>,
    events: Vec<BrainEvent>,
    answers: Vec<(String, bool)>,
    line: Option<usize>,
}
impl SceneBrain {
    fn new(brain: &Brain) -> Self {
        let names: Box<[_]> = brain.values().into_iter().collect();
        Self {
            lines: brain.lines().unwrap_or_default().into(),
            values: vec![0.; names.len()].into(),
            names,
            events: Vec::new(),
            answers: Vec::new(),
            line: None,
        }
    }
    /// Line of the rules that is being carried out, from 1.
    pub fn line(&self) -> Option<usize> {
        self.line
    }
    pub fn values(&self) -> impl Iterator<Item = (&str, f32)> {
        self.names
            .iter()
            .zip(&self.values)
            .map(|(name, v)| (name.as_str(), *v))
    }
    pub fn value(&self, name: &str) -> Option<f32> {
        Some(self.values[self.find(name)?])
    }
    fn find(&self, name: &str) -> Option<usize> {
        self.names.binary_search_by(|v| v.as_str().cmp(name)).ok()
    }
    fn put(&mut self, name: &str, value: f32) {
        if let Some(i) = self.find(name) {
            self.values[i] = value;
        }
    }
    /// Set a value that the rules compare, such as `health`.
    pub fn set(&mut self, name: &str, value: f32) -> Result<(), String> {
        if value.is_nan() || Brain::BUILT_IN.contains(&name) {
            return Err(format!("{name:?} cannot be set to {value}."));
        }
        if self.find(name).is_none() {
            return Err(format!("No rule compares {name:?}. Check the spelling."));
        }
        self.put(name, value);
        Ok(())
    }
}

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Brain, _, _>(Brain::KEY, Brain::validate, |brain, e, _| {
            e.insert(SceneBrain::new(brain));
        })
        .expect("reserved brain type");
}

/// What the patrol does in this tick instead of its own decisions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Order {
    Route,
    Stand,
    Go(Vec3),
}

pub(super) struct Mind {
    id: NodeId,
    runner: BehaviorRunner<usize, Tests>,
    /// The nearest animator at or below the actor.
    animator: Option<Entity>,
    home: Vec3,
    rate: f64,
}
impl Mind {
    pub fn new(player: &ScenePlayer, i: usize) -> SceneResult<Option<Box<Self>>> {
        let entity = player.poses[i].entity;
        let id = player.frame[i].id;
        let Some(brain) = player.world().get::<SceneBrain>(entity) else {
            return Ok(None);
        };
        let fail = |why: String| SceneError::Component(id, why);
        let animator = below(player, i)
            .into_iter()
            .find(|e| player.world().get::<SceneAnimator>(*e).is_some());
        for line in brain.lines.iter() {
            let BrainStep::Play(name) = &line.step else {
                continue;
            };
            let known = animator
                .and_then(|e| player.world().get::<SceneAnimator>(e))
                .is_some_and(|a| a.value(name).is_some());
            if !known {
                return Err(fail(format!(
                    "Line {}: no Animator on this object or below has a transition that waits for {name:?}.",
                    line.line
                )));
            }
        }
        let rate = f64::from(player.tick_rate().hz());
        let mut builder = Builder {
            lines: &brain.lines,
            next: 0,
            rate,
            nodes: Vec::new(),
        };
        let list = builder.children(0);
        let root = builder.first(&list);
        let tree = BehaviorTree::compile(root, builder.nodes).map_err(|e| fail(e.to_string()))?;
        Ok(Some(Box::new(Self {
            id,
            runner: tree.runner(),
            animator,
            home: player.frame[i].world.w_axis.truncate(),
            rate,
        })))
    }

    pub fn think(
        &mut self,
        world: &mut World,
        entity: Entity,
        at: Vec3,
        target: Option<Vec3>,
    ) -> Order {
        let Some(mut brain) = world.get_mut::<SceneBrain>(entity) else {
            return Order::Stand;
        };
        let brain = &mut *brain;
        let away = target.map_or(f32::INFINITY, |t| t.distance(at));
        brain.put("distance", away);
        brain.put("home", at.distance(self.home));
        brain.events.clear();
        brain.line = None;
        let lines = brain.lines.clone();
        let mut turn = Turn {
            brain: &mut *brain,
            lines: &lines,
            id: self.id,
            at,
            target,
            home: self.home,
            rate: self.rate,
            order: Order::Stand,
            plays: Vec::new(),
        };
        self.runner.tick(&mut turn);
        // An answer to a question that nobody asks any more is stale.
        let Turn { order, plays, .. } = turn;
        brain.answers.clear();
        if let Some(mut animator) = self
            .animator
            .filter(|_| !plays.is_empty())
            .and_then(|e| world.get_mut::<SceneAnimator>(e))
        {
            for name in plays {
                // Checked when the scene was loaded.
                let _ = animator.trigger(&name);
            }
        }
        order
    }
}

/// All tests must hold.
type Tests = Vec<BrainTest>;
type Node = TreeNode<usize, Tests>;
fn add(nodes: &mut Vec<Node>, node: Node) -> usize {
    nodes.push(node);
    nodes.len() - 1
}
/// The tests of an `if`, and the node of its body.
type Child = (Option<Tests>, usize);

struct Builder<'a> {
    lines: &'a [BrainLine],
    next: usize,
    rate: f64,
    nodes: Vec<Node>,
}
impl Builder<'_> {
    fn children(&mut self, depth: usize) -> Vec<Child> {
        let mut out = Vec::new();
        while let Some(line) = self.lines.get(self.next).filter(|l| l.depth == depth) {
            let index = self.next;
            self.next += 1;
            if !line.step.holds_children() {
                out.push((None, add(&mut self.nodes, Node::Action(index))));
                continue;
            }
            let inner = self.children(depth + 1);
            out.push(match &line.step {
                BrainStep::First => (None, self.first(&inner)),
                BrainStep::If(tests) => (Some(tests.clone()), self.all(&inner)),
                BrainStep::Repeat(count) => {
                    let (count, child) = (*count, self.all(&inner));
                    (None, add(&mut self.nodes, Node::Repeat { count, child }))
                }
                BrainStep::Within(seconds) => {
                    let ticks = (f64::from(*seconds) * self.rate).round() as u32;
                    let child = self.all(&inner);
                    (None, add(&mut self.nodes, Node::Timeout { ticks, child }))
                }
                _ => unreachable!("holds no children"),
            });
        }
        out
    }
    /// In order. An `if` that does not hold is skipped.
    fn all(&mut self, list: &[Child]) -> usize {
        let steps = list
            .iter()
            .map(|(tests, yes)| match tests.clone() {
                Some(condition) => {
                    let no = add(&mut self.nodes, Node::Wait(0));
                    let yes = *yes;
                    add(&mut self.nodes, Node::Branch { condition, yes, no })
                }
                None => *yes,
            })
            .collect();
        add(&mut self.nodes, Node::Sequence(steps))
    }
    /// The first that applies. Earlier conditions are checked on every tick
    /// and interrupt what comes later.
    fn first(&mut self, list: &[Child]) -> usize {
        // With nothing left to do, stand until the next tick.
        let mut rest = add(&mut self.nodes, Node::Wait(0));
        for (tests, yes) in list.iter().rev() {
            let yes = *yes;
            let node = match tests.clone() {
                Some(condition) => Node::Branch {
                    condition,
                    yes,
                    no: rest,
                },
                None => Node::Selector(vec![yes, rest]),
            };
            rest = add(&mut self.nodes, node);
        }
        rest
    }
}

/// One tick of one actor.
struct Turn<'a> {
    brain: &'a mut SceneBrain,
    lines: &'a [BrainLine],
    id: NodeId,
    at: Vec3,
    target: Option<Vec3>,
    home: Vec3,
    rate: f64,
    order: Order,
    plays: Vec<String>,
}
impl BehaviorContext<usize, Tests> for Turn<'_> {
    fn test(&mut self, tests: &Tests) -> bool {
        tests.iter().all(|t| {
            let v = self.brain.value(&t.value).unwrap_or(0.);
            match t.op {
                BrainOp::Below => v < t.than,
                BrainOp::AtMost => v <= t.than,
                BrainOp::Above => v > t.than,
                BrainOp::AtLeast => v >= t.than,
            }
        })
    }
    fn action(&mut self, index: &usize, tick: ActionTick) -> Status {
        use Status::*;
        let line = &self.lines[*index];
        self.brain.line = Some(line.line);
        let tell = |brain: &mut SceneBrain, name: &str, question: bool| {
            brain.events.push(BrainEvent {
                node: self.id,
                name: name.into(),
                question,
            });
        };
        match &line.step {
            BrainStep::Patrol => {
                self.order = Order::Route;
                Running
            }
            BrainStep::Stand => Running,
            BrainStep::Chase(near) => match self.target {
                None => Failure,
                Some(goal) if goal.distance(self.at) <= *near => Success,
                Some(goal) => {
                    self.order = Order::Go(goal);
                    Running
                }
            },
            BrainStep::Flee(far) => match self.target {
                None => Success,
                Some(danger) if danger.distance(self.at) >= *far => Success,
                Some(danger) => {
                    let way = (self.at - danger).try_normalize().unwrap_or(Vec3::X);
                    self.order = Order::Go(self.at + way * 2.);
                    Running
                }
            },
            BrainStep::Return => {
                if self.home.distance(self.at) <= 0.05 {
                    Success
                } else {
                    self.order = Order::Go(self.home);
                    Running
                }
            }
            BrainStep::Wait(seconds) => {
                if tick.elapsed as f64 >= (f64::from(*seconds) * self.rate).round() {
                    Success
                } else {
                    Running
                }
            }
            BrainStep::Play(name) => {
                self.plays.push(name.clone());
                Success
            }
            BrainStep::Set(name, value) => {
                self.brain.put(name, *value);
                Success
            }
            BrainStep::Say(name) => {
                tell(self.brain, name, false);
                Success
            }
            BrainStep::Ask(name) => {
                if tick.elapsed == 0 {
                    tell(self.brain, name, true);
                    return Running;
                }
                match self.brain.answers.iter().find(|(n, _)| n == name) {
                    Some((_, true)) => Success,
                    Some(_) => Failure,
                    None => Running,
                }
            }
            _ => unreachable!("not an action"),
        }
    }
}

impl ScenePlayer {
    /// Values and the current line of an actor's rules.
    pub fn brain(&self, id: NodeId) -> Option<&SceneBrain> {
        self.world().get(self.instance.entity(id)?)
    }
    fn brain_mut(&mut self, id: NodeId) -> SceneResult<Mut<'_, SceneBrain>> {
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        self.sim
            .world_mut()
            .get_mut::<SceneBrain>(entity)
            .ok_or_else(|| SceneError::Component(id, "Attach a brain first.".into()))
    }
    /// Set a value that the rules compare, such as `health`. It stays.
    pub fn set_brain_value(&mut self, id: NodeId, name: &str, value: f32) -> SceneResult<()> {
        self.brain_mut(id)?
            .set(name, value)
            .map_err(|e| SceneError::Component(id, e))
    }
    /// Go on after `ask`. A failure gives up the steps that follow it.
    pub fn answer_brain(&mut self, id: NodeId, name: &str, success: bool) -> SceneResult<()> {
        let mut brain = self.brain_mut(id)?;
        brain.answers.push((name.to_owned(), success));
        Ok(())
    }
    /// What an actor said or asked in the most recent tick.
    pub fn brain_events(&self, id: NodeId) -> &[BrainEvent] {
        self.brain(id).map_or(&[], |b| &b.events)
    }
}

/// A node and everything under it, from the top.
fn below(player: &ScenePlayer, i: usize) -> Vec<Entity> {
    let mut out = Vec::new();
    let mut open = vec![i];
    while let Some(i) = open.pop() {
        out.push(player.poses[i].entity);
        let mut child = player.branches[i].first_child;
        while let Some(index) = child {
            open.push(index.get());
            child = player.branches[index.get()].next_sibling;
        }
    }
    out
}
