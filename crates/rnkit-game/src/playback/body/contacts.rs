// Where bodies touch right now, read from Rapier on request. Nothing is
// collected during the step, so a game that never asks pays nothing.
pub(super) fn contacts(w: &World, id: NodeId, out: &mut Vec<ContactPoint>) {
    let Some(solver) = w.get_resource::<Solver>() else {
        return;
    };
    let Some(&own) = solver.index.get(&id) else {
        return;
    };
    let sim = &solver.physics;
    for pair in sim.contact_pairs_with(own) {
        let first = pair.collider1 == own;
        let other = if first { pair.collider2 } else { pair.collider1 };
        let (Some(c1), Some(target)) = (
            sim.colliders.get(pair.collider1),
            sim.colliders.get(other),
        ) else {
            continue;
        };
        for manifold in pair.solver_manifolds() {
            let place = match manifold.subshape_pos1() {
                Some(part) => *c1.position() * *part,
                None => *c1.position(),
            };
            let normal = vec3_of(manifold.data.normal);
            for point in &manifold.points {
                // Rapier also tracks points that are about to touch.
                if point.dist > TOUCHING && point.data.impulse <= 0. {
                    continue;
                }
                out.push(ContactPoint {
                    other: NodeId(target.user_data as u64),
                    point: vec3_of(place.transform_point(point.local_p1)),
                    // From the other body towards this one.
                    normal: if first { -normal } else { normal },
                    depth: (-point.dist).max(0.),
                    impulse: point.data.impulse,
                });
            }
        }
    }
}
pub(super) fn touching(w: &World, id: NodeId, out: &mut Vec<NodeId>) {
    let Some(solver) = w.get_resource::<Solver>() else {
        return;
    };
    let Some(&own) = solver.index.get(&id) else {
        return;
    };
    let sim = &solver.physics;
    out.extend(
        sim.intersection_pairs_with(own)
            .filter(|(.., overlapping)| *overlapping)
            .map(|(a, first, _, second, _)| {
                NodeId(if a == own { second } else { first }.user_data as u64)
            }),
    );
}
