//! Inspector names are presentation only. Bind to stable IDs and serialize the
//! original schema values, including user-defined choices that look like ours.
use super::*;
use rnkit_game::scene::{
    FloorNavigation, Joint, LevelExit, Light3D, NavigationLink, Patrol, Reach, TileNavigation,
    Tween,
};

pub(super) fn choice<'a>(component: &str, raw: &'a str) -> &'a str {
    if component == rnkit_game::ui::Widget::KEY {
        return match raw {
            "stick" => "Movement stick",
            "button" => "Button",
            "panel" => "Panel",
            "meter" => "Meter",
            "label" => "Label",
            "start" => "Left",
            "center" => "Center",
            "end" => "Right",
            _ => raw,
        };
    }
    if matches!(
        component,
        Joint::KEY | Light3D::KEY | Tween::KEY | LevelExit::KEY | Reach::KEY | NavigationLink::KEY
    ) {
        return match raw {
            "climb" => "Ladder or rope",
            "jump" => "Jump",
            "reach" => "Reach (hand, foot)",
            "look" => "Look (head)",
            "foot" => "Foot on the ground",
            "once" => "Once",
            "loop" => "Loop",
            "ping_pong" => "There and back",
            "linear" => "Constant",
            "smooth" => "Smooth",
            "in" => "Speed up",
            "out" => "Slow down",
            "character" => "Characters",
            "any_body" => "Any body",
            "hinge" => "Hinge",
            "slider" => "Slider",
            "ball" => "Ball",
            "fixed" => "Fixed",
            "rope" => "Rope",
            "spring" => "Spring",
            "point" => "Point",
            "spot" => "Spot",
            "sun" => "Sun",
            _ => raw,
        };
    }
    if component == rnkit_game::scene::Character::KEY {
        return match raw {
            "platformer" => "Platformer",
            "top_down" => "Top-down",
            "walker" => "3D walker",
            "local" => "Local player",
            "script" => "Game code",
            _ => raw,
        };
    }
    if matches!(
        component,
        rnkit_game::scene::Body::KEY | rnkit_game::scene::Collider::KEY
    ) {
        return match raw {
            "2d" => "2D · XY",
            "3d" => "3D · XYZ",
            "fixed" => "Fixed",
            "dynamic" => "Dynamic",
            "kinematic" => "Kinematic",
            "auto" => "Auto fit",
            "box" => "Box",
            "ball" => "Ball",
            "capsule" => "Capsule",
            "cylinder" => "Cylinder",
            "hull" => "Hull of the model",
            "mesh" => "Every triangle",
            _ => raw,
        };
    }
    if !matches!(
        component,
        Patrol::KEY | rnkit_game::scene::Sprite2D::KEY | rnkit_game::scene::Model3D::KEY
    ) {
        return raw;
    }
    match raw {
        "still" => "Still",
        "once" => "Once",
        "loop" => "Loop",
        "ping_pong" => "Ping-pong",
        "xy" => "XY",
        "xz" => "XZ",
        "xyz" => "XYZ",
        "direct" => "Direct",
        "intent" => "Game code",
        _ => raw,
    }
}

pub(super) fn name(tree: &[TreeRow], value: &str) -> String {
    if value.is_empty() {
        return "None".into();
    }
    let node = value
        .strip_prefix('#')
        .and_then(|raw| raw.parse().ok())
        .map(NodeId);
    match tree.iter().find(|row| Some(row.id) == node) {
        Some(row) => format!("{}   {value}", row.name),
        None => format!("Missing   {value}"),
    }
}

/// The outliner snapshot includes hidden and collapsed nodes in depth-first
/// order. Skip an actor's entire subtree in one pass without walking parents
/// for every candidate. The scene validator is still authoritative.
pub(super) fn candidates<'a>(
    tree: &'a [TreeRow],
    owner: Option<NodeId>,
    component: &str,
    field: &str,
) -> impl Iterator<Item = &'a TreeRow> {
    let patrol = component == Patrol::KEY;
    let groups = patrol && field == "route";
    let walls = component == TileNavigation::KEY && field == "layer";
    let floor = component == FloorNavigation::KEY && field == "floor";
    let joint = component == Joint::KEY && field == "target";
    let models = component == Reach::KEY && field == "model";
    let own_group = if groups {
        tree.iter()
            .find(|n| Some(n.id) == owner && n.waypoint)
            .and_then(|n| n.parent)
    } else {
        None
    };
    let mut depth = None;
    tree.iter().filter(move |n| {
        if joint {
            return n.body && Some(n.id) != owner;
        }
        if models {
            return n.model;
        }
        if !patrol && !walls && !floor {
            return true;
        }
        if Some(n.id) == owner {
            depth = Some(n.depth);
            return false;
        }
        if depth.is_some_and(|d| n.depth > d) {
            return false;
        }
        depth = None;
        (!walls || n.tilemap)
            && (!floor || n.floor)
            && (!groups || (n.route && Some(n.id) != own_group))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(id: u64, parent: Option<u64>, depth: usize, route: bool) -> TreeRow {
        TreeRow {
            id: NodeId(id),
            parent: parent.map(NodeId),
            depth,
            route,
            name: "Route".into(),
            branch: route,
            linked: false,
            waypoint: false,
            sprite: false,
            tilemap: false,
            terrain: false,
            scenery: false,
            floor: false,
            model: false,
            light: false,
            body: false,
            shape: None,
            visible: false,
            local_visible: false,
        }
    }
    #[test]
    fn route_picker_skips_self_descendants_empty_groups_and_the_actors_own_stop() {
        let mut tree = [
            row(1, None, 0, true),
            row(2, Some(1), 1, true),
            row(3, Some(2), 2, true),
            row(4, Some(3), 3, false),
            row(5, Some(1), 1, false),
            row(6, None, 0, true),
        ];
        tree[1].waypoint = true;
        tree[2].tilemap = true;
        tree[4].tilemap = true;
        tree[1].floor = true;
        tree[3].floor = true;
        tree[5].floor = true;
        tree[0].body = true;
        tree[1].body = true;
        tree[2].body = true;
        let ids = |component, field| {
            candidates(&tree, Some(NodeId(2)), component, field)
                .map(|n| n.id.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(FloorNavigation::KEY, "floor"), [6]);
        assert_eq!(ids(TileNavigation::KEY, "layer"), [5]);
        // Only bodies, but a parent or a child may be the other half.
        assert_eq!(ids(Joint::KEY, "target"), [1, 3]);
        assert_eq!(ids(Patrol::KEY, "route"), [6]);
        assert_eq!(ids(Patrol::KEY, "target"), [1, 5, 6]);
        assert_eq!(ids("project.driver", "route"), [1, 2, 3, 4, 5, 6]);
        assert_eq!(name(&tree, "#6"), "Route   #6");
        assert_eq!(name(&tree, ""), "None");
        assert_eq!(name(&tree, "#9"), "Missing   #9");
        assert_eq!(choice(Patrol::KEY, "ping_pong"), "Ping-pong");
        assert_eq!(choice("project.driver", "ping_pong"), "ping_pong");
    }
}
