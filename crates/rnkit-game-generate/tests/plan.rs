use rnkit_game_generate::{Caves, Dice, Plan, Rooms};

#[test]
fn every_map_can_be_played_from_start_to_end() {
    for seed in 0..60 {
        for plan in [
            Plan::rooms(seed, [60, 40], Rooms::default()).unwrap(),
            Plan::caves(seed, [60, 40], Caves::default()).unwrap(),
        ] {
            let steps = plan.steps(plan.start, plan.end).unwrap();
            assert!(steps > 15, "seed {seed} has {steps} steps");
            let all = plan.open_cells().count();
            assert!(all > 120, "seed {seed} has {all} cells");
            let sample = plan.open_cells().step_by(37);
            assert!(
                sample
                    .into_iter()
                    .all(|c| plan.steps(plan.start, c).is_some())
            );
            // The edge is closed, so nobody walks out of the map.
            assert!(
                plan.open_cells()
                    .all(|[x, y]| x > 0 && y > 0 && x < 59 && y < 39)
            );
            let spots = plan.spots(&mut Dice::new(seed), 6, 5);
            assert!(spots.len() >= 4);
        }
    }
    let twice = || Plan::rooms(3, [60, 40], Rooms::default()).unwrap();
    assert_eq!(twice(), twice());
    assert_ne!(twice(), Plan::rooms(4, [60, 40], Rooms::default()).unwrap());
    assert!(Plan::rooms(1, [4, 4], Rooms::default()).is_err());
}
#[test]
fn dice_are_fair_and_repeat() {
    let mut dice = Dice::new(1);
    let loot = [("common", 90), ("rare", 9), ("never", 0), ("epic", 1)];
    let mut counts = [0; 4];
    for _ in 0..100_000 {
        let found = dice.weighted(&loot).unwrap();
        counts[loot.iter().position(|(name, _)| name == found).unwrap()] += 1;
        let n = dice.between(-2, 2);
        assert!((-2..=2).contains(&n));
    }
    assert!((89_000..91_000).contains(&counts[0]) && (8_500..9_500).contains(&counts[1]));
    assert!(counts[2] == 0 && (800..1_200).contains(&counts[3]));
    assert_eq!(Dice::new(5).next(), Dice::new(5).next());
    assert!(dice.pick::<u8>(&[]).is_none() && dice.below(0) == 0);
}
