//! The listener walks through rooms, and the mixer follows.
#![cfg(feature = "audio")]
use rnkit_game::{
    audio::{Reverb, SoundBank},
    prelude::*,
    scene::SceneReverb,
};

#[test]
fn rooms_blend_around_the_listener_and_end_with_the_scene() {
    let mut doc = SceneDocument::new("Rooms").unwrap();
    let (ear, cave) = doc
        .edit(|e| {
            let ear = e.insert("Ear", None)?;
            e.node(ear)?.set(SoundListener::KEY, SoundListener {})?;
            let zone = |x: f32, decay: f32| ReverbZone {
                radius: 2.,
                fade: 4.,
                amount: 0.4,
                decay,
                damping: x / 40.,
            };
            let hall = e.insert("Hall", None)?;
            e.node(hall)?.set(ReverbZone::KEY, zone(0., 1.))?;
            let cave = e.insert("Cave", None)?;
            let node = e.node(cave)?;
            node.local.translation.x = 8.;
            node.set(ReverbZone::KEY, zone(8., 3.))?;
            Ok((ear, cave))
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let (audio, _mixer) = SoundBank::default().mixer(4);
    let mut sounds = SceneSounds::default();
    let mut walk = |x: f32, player: &mut ScenePlayer| {
        let mut local = player.local(ear).unwrap();
        local.translation.x = x;
        player.set_local(ear, local).unwrap();
        sounds.sync(player, &audio).unwrap();
        audio.reverb()
    };
    let hall = walk(1., &mut player);
    assert_eq!((hall.amount, hall.decay), (0.4, 1.));
    let middle = walk(4., &mut player);
    assert!((middle.amount - 0.2).abs() < 1e-5 && (middle.decay - 2.).abs() < 1e-5);
    assert_eq!(walk(8., &mut player).decay, 3.);
    // Outside, the echoes that are left keep the character of the cave.
    let outside = walk(100., &mut player);
    assert_eq!((outside.amount, outside.decay), (0., 3.));

    let entity = player.instance().entity(cave).unwrap();
    player.configure(|world, _| {
        world.get_mut::<SceneReverb>(entity).unwrap().zone.radius = 0.;
    });
    assert_eq!(walk(1000., &mut player).amount, 0.4);
    drop(sounds);
    assert_eq!(audio.reverb(), Reverb::OFF);
}

#[test]
fn diving_muffles_the_world_and_speech_lowers_the_music() {
    use rnkit_game::{
        audio::{Bus, BusEffects},
        scene::{SceneSoundZone, SoundGroup},
    };
    let mut doc = SceneDocument::new("Lake").unwrap();
    let (ear, lake) = doc
        .edit(|e| {
            let ear = e.insert("Ear", None)?;
            e.node(ear)?.set(SoundListener::KEY, SoundListener {})?;
            let lake = e.insert("Lake", None)?;
            let water = SoundZone {
                radius: 2.,
                fade: 4.,
                high_cut: 200.,
                ..SoundZone::NONE
            };
            e.node(lake)?.set(SoundZone::KEY, water)?;
            let speech = e.insert("Speech", None)?;
            let quieter = SoundZone {
                sounds: SoundGroup::Music,
                duck: 0.6,
                ..SoundZone::NONE
            };
            e.node(speech)?.set(SoundZone::KEY, quieter)?;
            Ok((ear, lake))
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let (audio, _mixer) = SoundBank::default().mixer(4);
    // A choice of the game on a bus that no zone touches stays.
    audio.set_effects(Bus::Ui, BusEffects::RADIO).unwrap();
    let mut sounds = SceneSounds::default();
    let mut dive = |x: f32, player: &mut ScenePlayer| {
        let mut local = player.local(ear).unwrap();
        local.translation.x = x;
        player.set_local(ear, local).unwrap();
        sounds.sync(player, &audio).unwrap();
        [Bus::Effects, Bus::Voice, Bus::Ambience].map(|bus| audio.effects(bus).high_cut)
    };
    assert_eq!(dive(1., &mut player), [200.; 3]);
    assert!((dive(4., &mut player)[0] - 2000.).abs() < 1.);
    assert_eq!(dive(50., &mut player), [0.; 3]);
    assert_eq!(audio.effects(Bus::Music), BusEffects::UNDER_VOICE);
    let entity = player.instance().entity(lake).unwrap();
    player.configure(|world, _| {
        world.get_mut::<SceneSoundZone>(entity).unwrap().zone.radius = 0.;
    });
    assert_eq!(dive(500., &mut player), [200.; 3]);
    drop(sounds);
    assert_eq!(audio.effects(Bus::Effects), BusEffects::OFF);
    assert_eq!(audio.effects(Bus::Music), BusEffects::OFF);
    assert_eq!(audio.effects(Bus::Ui), BusEffects::RADIO);
}
