//! Which model a goal belongs to, and what game code can change.
use rnkit_game::{
    prelude::*,
    scene::{AssetId, SceneReach},
};

fn model() -> Model3D {
    Model3D::new(AssetId::new("hero.glb").unwrap())
}

#[test]
fn a_goal_finds_its_model_and_lets_go() {
    let mut doc = SceneDocument::new("Door").unwrap();
    let (hero, eyes, handle, lost) = doc
        .edit(|e| {
            let hero = e.insert("Hero", None)?;
            e.node(hero)?.set(Model3D::KEY, model())?;
            // Below the model, it needs no choice.
            let eyes = e.insert("Eyes", Some(hero))?;
            e.node(eyes)?
                .set(Reach::KEY, Reach::new(ReachKind::Look, "Head"))?;
            let handle = e.insert("Handle", None)?;
            let node = e.node(handle)?;
            node.local.translation.x = 3.;
            let mut hand = Reach::new(ReachKind::Reach, "Hand.R");
            hand.model = Some(hero);
            node.set(Reach::KEY, hand)?;
            let lost = e.insert("Lost", None)?;
            e.node(lost)?
                .set(Reach::KEY, Reach::new(ReachKind::Look, "Head"))?;
            Ok((hero, eyes, handle, lost))
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let goals = |player: &ScenePlayer| -> Vec<_> {
        let all = player.reaches();
        let mut all: Vec<_> = all
            .map(|(id, model, world, reach)| (id, model, world.w_axis.x, reach.weight))
            .collect();
        all.sort_by_key(|goal| goal.0);
        all
    };
    assert_eq!(
        goals(&player),
        [(eyes, hero, 0., 1.), (handle, hero, 3., 1.)],
        "a goal without a model does nothing"
    );
    player.set_reach_weight(handle, 0.25).unwrap();
    assert_eq!(player.reach(handle).unwrap().weight, 0.25);
    assert!(player.set_reach_weight(handle, 2.).is_err());
    assert!(player.set_reach_weight(hero, 1.).is_err());
    let entity = player.instance().entity(lost).unwrap();
    player.configure(|world, _| {
        let mut goal = world.get_mut::<SceneReach>(entity).unwrap();
        goal.settings.model = Some(hero);
    });
    assert_eq!(goals(&player).len(), 3);

    // A goal cannot name something without a model.
    let error = doc
        .edit(|e| {
            let mut wrong = Reach::new(ReachKind::Reach, "Hand.R");
            wrong.model = Some(lost);
            e.node(handle)?.set(Reach::KEY, wrong)
        })
        .unwrap_err();
    assert!(error.to_string().contains("no 3D model"), "{error}");
}
