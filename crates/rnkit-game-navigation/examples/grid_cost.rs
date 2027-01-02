//! CPU time of nearby paths on differently sized grids. Run an optimized
//! build on an idle device. Excludes grid construction and initial scratch growth.
use glam::uvec2;
use rnkit_game_navigation::{NavGrid, Pathfinder};
use std::{hint::black_box, time::Instant};

fn main() {
    const RUNS: usize = 500;
    println!("side,queries,p50_ns,p95_ns,p99_ns,visited,total_cost");
    for side in [64, 256, 1024] {
        let mut grid = NavGrid::new(side, side).unwrap();
        for y in 0..24 {
            if y != 16 {
                grid.set(uvec2(13, y), 0);
            }
        }
        let mut finder = Pathfinder::default();
        let mut samples = Vec::with_capacity(RUNS);
        let (mut visited, mut cost) = (0, 0);
        for i in 0..RUNS + 64 {
            let start = uvec2(8, 9 + (i % 6) as u32);
            let goal = uvec2(19, 13 - (i % 5) as u32);
            let t = Instant::now();
            let route = finder.find(black_box(&grid), start, goal).unwrap();
            black_box(route.cells);
            let elapsed = t.elapsed().as_nanos();
            if i >= 64 {
                visited += route.visited;
                cost += route.cost;
                samples.push(elapsed);
            }
        }
        samples.sort_unstable();
        println!(
            "{side},{RUNS},{},{},{},{visited},{cost}",
            samples[RUNS / 2 - 1],
            samples[RUNS * 95 / 100 - 1],
            samples[RUNS * 99 / 100 - 1]
        );
    }
}
