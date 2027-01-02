use crate::{
    generate::Plan,
    scene::{TileMap2D, TileRect},
};

/// Draw a plan into a tile layer, with its lowest cell at `origin`. Closed
/// cells next to an open one become `wall`, open ones `floor` or stay empty.
/// What was on the area before goes away. Returns the cells in the layer for
/// a cell of the plan with `[cell[0] + origin[0], cell[1] + origin[1]]`.
///
/// ```ignore
/// let plan = Plan::rooms(seed, [64, 48], Rooms::default())?;
/// player.edit_tiles(walls, |map| lay_plan(map, &plan, [0, 0], 1, None))?;
/// ```
pub fn lay_plan(
    map: &mut TileMap2D,
    plan: &Plan,
    origin: [i32; 2],
    wall: u16,
    floor: Option<u16>,
) -> Result<(), String> {
    let at = |[x, y]: [i32; 2]| -> Result<[i32; 2], String> {
        let sum = |a: i32, b: i32| a.checked_add(b).ok_or("The map is too far away.");
        Ok([sum(x, origin[0])?, sum(y, origin[1])?])
    };
    let old: Vec<_> = {
        let [w, h] = plan.size();
        let area = TileRect::new(at([0, 0])?, at([w, h])?);
        map.cells_in(area).map(|(cell, _)| cell).collect()
    };
    for cell in old {
        map.erase(cell)?;
    }
    for cell in plan.walls() {
        map.paint(at(cell)?, wall)?;
    }
    if let Some(floor) = floor {
        for cell in plan.open_cells() {
            map.paint(at(cell)?, floor)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::Rooms;
    #[test]
    fn a_second_plan_replaces_the_first() {
        let mut map = TileMap2D::default();
        for seed in [1, 2] {
            let plan = Plan::rooms(seed, [40, 30], Rooms::default()).unwrap();
            lay_plan(&mut map, &plan, [-20, 5], 1, None).unwrap();
            let area = TileRect::new([-100, -100], [100, 100]);
            let drawn: Vec<_> = map.cells_in(area).map(|(cell, _)| cell).collect();
            assert_eq!(drawn.len(), plan.walls().count());
            assert!(!drawn.contains(&[plan.start[0] - 20, plan.start[1] + 5]));
        }
    }
}
