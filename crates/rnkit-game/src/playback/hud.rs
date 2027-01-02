//! Screen controls are separate from world transforms. The tree is a
//! simulation resource, so systems can consume actions and update meters.
use super::*;
use crate::{
    GameContext, GameScene,
    input::Action,
    ui::{Hud, UiCommand, Widget, WidgetNode, WidgetTree},
};

/// Authored definition. Change dynamic properties on the WidgetTree resource.
#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct SceneWidget(pub Widget);

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Widget, _, _>(
            Widget::KEY,
            |w| w.validate().map_err(|e| e.to_string()),
            |w, e, _| {
                e.insert(SceneWidget(w.clone()));
            },
        )
        .expect("reserved HUD type");
}

pub(super) fn build(
    doc: &SceneDocument,
    world: &World,
    poses: &[Pose],
    nodes: &[RenderNode],
) -> SceneResult<WidgetTree> {
    let mut definitions = Vec::new();
    for (i, pose) in poses.iter().enumerate() {
        let Some(w) = world.get::<SceneWidget>(pose.entity) else {
            continue;
        };
        let mut ancestor = poses[i].parent;
        while let Some(parent) = ancestor {
            if world.get::<SceneWidget>(poses[parent].entity).is_some() {
                break;
            }
            ancestor = poses[parent].parent;
        }
        definitions.push(WidgetNode {
            id: nodes[i].id.0,
            name: doc.node(nodes[i].id)?.name.clone(),
            parent: ancestor.map(|p| nodes[p].id.0),
            widget: w.0.clone(),
        });
    }
    WidgetTree::new(definitions).map_err(|e| crate::scene::SceneError::Json(e.to_string()))
}

impl ScenePlayer {
    /// Resolve a named scene button once during project construction.
    pub fn button(&self, name: &str) -> SceneResult<crate::ui::WidgetId> {
        self.ui()
            .button(name)
            .map_err(crate::scene::SceneError::Json)
    }
    /// Read HUD actions or clicks generated for the most recent simulation tick.
    pub fn ui(&self) -> &WidgetTree {
        self.sim.world().resource::<WidgetTree>()
    }
    pub fn ui_mut(&mut self) -> Mut<'_, WidgetTree> {
        self.sim.world_mut().resource_mut::<WidgetTree>()
    }

    /// Prepare input for the next tick. Multiple submissions before that tick
    /// accumulate edges, allowing a higher-frequency host to feed a slower game.
    pub fn begin_ui(&mut self, hud: Option<Hud>, reset: bool) -> Mut<'_, WidgetTree> {
        let clear = !self.ui_pending;
        self.ui_pending = true;
        if reset {
            self.ui_direction = None;
        }
        let mut tree = self.ui_mut();
        if clear || reset {
            tree.begin_tick();
        }
        if reset {
            tree.cancel_all();
        }
        match hud {
            Some(hud) if tree.layout(hud).is_ok() => {}
            _ => tree.suspend(),
        }
        tree
    }

    /// Convenience for standard projects. Route pointers in logical points
    /// and use Interact for activation, Menu for dismissal and direction edges
    /// for focus. For game-specific bindings call begin_ui and step directly.
    pub fn step_context<S: GameScene>(&mut self, ctx: &GameContext<'_, S>) {
        let mut input = ctx.input;
        if !self.ui().is_empty() {
            let hud = Hud::new(ctx.size, ctx.insets, 1.);
            let reset = ctx.resumed || ctx.pointer_stats.resets != 0;
            let previous = self.ui_direction;
            let direction;
            {
                let mut tree = self.begin_ui(hud, reset);
                for event in ctx.pointers {
                    tree.pointer(*event);
                }
                let wheel = ctx.actions.scroll.y;
                if wheel != 0. {
                    tree.wheel(-wheel * crate::input::Actions::SCROLL_POINTS);
                }
                input = ctx.input_after_ui(&tree);
                direction = focus_direction(input.direction);
                if (reset || previous != direction)
                    && let Some(key) = direction
                {
                    tree.command(key);
                }
                if ctx.actions.pressed(Action::INTERACT) {
                    if tree.focused().is_none() {
                        tree.command(UiCommand::Next);
                    }
                    tree.command(UiCommand::Activate(true));
                }
                if ctx.actions.released(Action::INTERACT) {
                    tree.command(UiCommand::Activate(false));
                }
                if ctx.actions.pressed(Action::MENU) {
                    tree.command(UiCommand::Cancel);
                }
            }
            self.ui_direction = direction;
        }
        self.look_around(ctx);
        ctx.feel(self.ui().felt());
        self.step(input);
    }
    /// The captured mouse, the right stick, or a pointer that belongs to no
    /// control and began beside the movement zone.
    fn look_around<S: GameScene>(&mut self, ctx: &GameContext<'_, S>) {
        use crate::input::Contact;
        /// Points for a second of a stick that is pushed all the way.
        const STICK: f32 = 1100.;
        let mut points = ctx.actions.look * STICK * ctx.delta();
        if ctx.cursor_captured {
            points += ctx.actions.mouse;
        }
        if ctx.resumed {
            self.look_pointer = None;
        }
        for p in ctx.pointers {
            let claimed = self.ui().claimed(p.id) || self.ui().captured(p.id);
            match (p.phase, self.look_pointer) {
                (Contact::Down, None) if !claimed && p.position.x > ctx.size.x * 0.4 => {
                    self.look_pointer = Some((p.id, p.position));
                }
                (Contact::Move, Some((id, last))) if id == p.id => {
                    if !ctx.cursor_captured {
                        points += p.position - last;
                    }
                    self.look_pointer = Some((id, p.position));
                }
                (Contact::Up | Contact::Cancel, Some((id, _))) if id == p.id => {
                    self.look_pointer = None;
                }
                _ => {}
            }
        }
        self.look(points);
    }
    pub(super) fn sync_ui_visibility(&mut self) {
        let frame = &self.frame;
        let index = &self.index;
        let mut tree = self.sim.world_mut().resource_mut::<WidgetTree>();
        tree.sync_visibility(|id| index.get(&NodeId(id)).is_none_or(|&i| frame[i].visible));
    }
}

fn focus_direction(d: Vec2) -> Option<UiCommand> {
    if !d.is_finite() || d.abs().max_element() < 0.55 {
        return None;
    }
    Some(if d.x.abs() >= d.y.abs() {
        if d.x > 0. {
            UiCommand::Right
        } else {
            UiCommand::Left
        }
    } else if d.y > 0. {
        UiCommand::Down
    } else {
        UiCommand::Up
    })
}
