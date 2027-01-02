//! Studio path editing uses regular scene nodes. Labels are derived from the
//! sorted stops, so changing order, undo and duplicate need no separate state.
use super::*;
use rnkit_game::bevy::math::Mat4;
use std::collections::HashSet;

fn unique(names: &HashSet<&str>, base: &str) -> String {
    if !names.contains(base) {
        return base.to_owned();
    }
    let mut n = 2;
    loop {
        let candidate = format!("{base} {n}");
        if !names.contains(candidate.as_str()) {
            return candidate;
        }
        n += 1;
    }
}
fn stop_label(names: &HashSet<&str>, index: &mut usize) -> String {
    loop {
        *index += 1;
        let name = format!("Point {}", *index);
        if !names.contains(name.as_str()) {
            return name;
        }
    }
}

impl Editor {
    /// Make an independent actor or attach a route beside the selection.
    /// The assembly is a single history entry and can be saved as a prefab.
    pub fn add_patrol(&mut self, attach: bool) -> Result<NodeId> {
        self.require_edit()?;
        self.cancel_drag();
        let scene = self.history.scene();
        let names: HashSet<_> = scene.nodes().map(|(_, node)| node.name.as_str()).collect();
        let spatial = self.rig.mode == ViewMode::Spatial;
        let plane = if spatial {
            TravelPlane::Xz
        } else {
            TravelPlane::Xy
        };
        let center = self.rig.center;
        let selected = if attach {
            let id = self
                .selected()
                .context("Select a world object to attach a route.")?;
            let node = scene.node(id)?;
            ensure!(
                !node.components.contains_key(Widget::KEY)
                    && !node.components.contains_key(Waypoint::KEY),
                "Choose a world object. HUD controls and waypoints use separate positioning."
            );
            let settings = node.read::<Patrol>(Patrol::KEY)?.unwrap_or(Patrol {
                plane,
                ..Default::default()
            });
            ensure!(
                settings.route.is_none(),
                "This object already follows a route. Select a waypoint to move it, or use Add waypoint."
            );
            let inverse = match node.parent() {
                None => Mat4::IDENTITY,
                Some(id) => self
                    .editing
                    .node(id)
                    .and_then(|n| n.world.try_inverse())
                    .filter(|m| m.is_finite())
                    .context("The parent must have an invertible world transform.")?,
            };
            Some((id, node.parent(), node.local.translation, settings, inverse))
        } else {
            None
        };
        let root_name = unique(&names, "Patrol");
        let actor_name = unique(&names, "Agent");
        let group_name = unique(&names, "Route");
        let mut number = 0;
        let point_names: [String; 3] = std::array::from_fn(|_| stop_label(&names, &mut number));
        self.edit(
            if attach { "Attach route" } else { "Add patrol" },
            move |e| {
                let (actor, parent, origin, mut settings, inverse) = if let Some(a) = selected {
                    a
                } else {
                    let root = e.insert(root_name, None)?;
                    e.node(root)?.local = LocalTransform::at(center);
                    let actor = e.insert(actor_name, Some(root))?;
                    let node = e.node(actor)?;
                    let origin = Vec3::X * -1.75;
                    node.local = LocalTransform {
                        translation: origin,
                        scale: Vec3::splat(0.68),
                        ..Default::default()
                    };
                    let shape = if spatial { Shape::Sphere } else { Shape::Disc };
                    node.set(Primitive::KEY, Primitive::new(shape, [73, 190, 175]))?;
                    (
                        actor,
                        Some(root),
                        origin,
                        Patrol {
                            plane,
                            ..Default::default()
                        },
                        Mat4::IDENTITY,
                    )
                };
                let group = e.insert(group_name, parent)?;
                e.node(group)?.local = LocalTransform::at(origin);
                let vertical = match settings.plane {
                    TravelPlane::Xy => Vec3::Y,
                    TravelPlane::Xz => Vec3::NEG_Z,
                    TravelPlane::Xyz => {
                        if spatial {
                            Vec3::NEG_Z
                        } else {
                            Vec3::Y
                        }
                    }
                };
                for (i, (name, (x, y))) in point_names
                    .into_iter()
                    .zip([(0.5, 1.25), (2., 0.75), (3.5, -0.75)])
                    .enumerate()
                {
                    let point = e.insert(name, Some(group))?;
                    let node = e.node(point)?;
                    node.local =
                        LocalTransform::at(inverse.transform_vector3(Vec3::X * x + vertical * y));
                    node.set(
                        Waypoint::KEY,
                        Waypoint {
                            order: (i as u16 + 1) * 10,
                            wait_seconds: 0.25,
                        },
                    )?;
                }
                settings.route = Some(group);
                e.node(actor)?.set(Patrol::KEY, settings)?;
                e.select(Some(actor));
                Ok(actor)
            },
        )
    }

    /// The route that should have interactive viewport guides.
    pub fn active_route(&self) -> Option<NodeId> {
        let selected = self.selected()?;
        let player = self.player();
        if let Some(group) = player.patrol(selected).and_then(|p| p.settings().route) {
            return Some(group);
        }
        if !player.waypoints(selected).is_empty() {
            return Some(selected);
        }
        let n = self.history.scene().node(selected).ok()?;
        let parent = n.parent()?;
        (n.components.contains_key(Waypoint::KEY) && !player.waypoints(parent).is_empty())
            .then_some(parent)
    }
    /// Extend a route after its last authored waypoint.
    pub fn add_waypoint(&mut self) -> Result<NodeId> {
        self.require_edit()?;
        let group = self
            .active_route()
            .context("Select a patrol actor, its route group or a waypoint first.")?;
        let scene = self.history.scene();
        let points = self.player().waypoints(group);
        ensure!(
            points.len() < PatrolRoute::LIMIT,
            "Start another route after {} stops.",
            PatrolRoute::LIMIT
        );
        let last = points
            .last()
            .context("The selected route has no waypoints.")?;
        let last = scene.node(*last)?;
        let stop = last
            .read::<Waypoint>(Waypoint::KEY)?
            .context("Expected a waypoint on the route.")?;
        let order = stop.order.saturating_add(10);
        let direction = points
            .iter()
            .rev()
            .nth(1)
            .and_then(|id| scene.node(*id).ok())
            .map(|prev| last.local.translation - prev.local.translation)
            .and_then(|v| v.try_normalize())
            .unwrap_or(Vec3::X);
        let origin = last.local.translation + direction * 1.25;
        let names = scene.nodes().map(|(_, n)| n.name.as_str()).collect();
        let name = stop_label(&names, &mut 0);
        self.edit("Add waypoint", |e| {
            let id = e.insert(name, Some(group))?;
            let node = e.node(id)?;
            node.local = LocalTransform::at(origin);
            node.set(Waypoint::KEY, Waypoint { order, ..stop })?;
            e.select(Some(id));
            Ok(id)
        })
    }

    pub(super) fn pick_waypoint(&self, lens: SceneLens, point: Vec2) -> Option<NodeId> {
        let group = self.active_route()?;
        let player = self.player();
        player
            .waypoints(group)
            .iter()
            .filter_map(|&id| {
                let n = player.node(id).filter(|node| node.visible)?;
                let center = lens.project(n.world.w_axis.truncate())?;
                let d = point.distance_squared(center);
                (d <= 144.).then_some((id, d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }
}
