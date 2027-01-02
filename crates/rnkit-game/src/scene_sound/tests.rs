use crate::{TickRate, scene::*};
#[cfg(feature = "audio")]
use bevy::math::{Quat, Vec3};

fn sound_scene() -> (SceneDocument, NodeId, NodeId, NodeId) {
    let mut doc = SceneDocument::new("Block").unwrap();
    let (ear, parent, bell) = doc
        .edit(|e| {
            let ear = e.insert("Observer", None)?;
            let parent = e.insert("Vehicle", None)?;
            let bell = e.insert("Bell", Some(parent))?;
            e.node(ear)?.set(SoundListener::KEY, SoundListener {})?;
            e.node(parent)?.local.translation.x = 2.;
            e.node(bell)?.local.translation.x = 1.;
            let mut source = SoundSource::new(AssetId::new("bell").unwrap());
            source.settings.spatial = true;
            source.settings.looping = true;
            source.settings.near = 4.;
            source.settings.far = 10.;
            e.node(bell)?.set(SoundSource::KEY, source)?;
            Ok((ear, parent, bell))
        })
        .unwrap();
    (doc, ear, parent, bell)
}
#[test]
fn sound_references_and_listener_survive_scene_and_prefab_roundtrips() {
    let (doc, ear, parent, _) = sound_scene();
    let mut doc = SceneDocument::parse(&doc.bytes().unwrap()).unwrap();
    let prefab = Prefab::capture(&doc, parent).unwrap();
    doc.edit(|e| e.instantiate(&prefab, None)).unwrap();
    assert_eq!(doc.hierarchy().unwrap().assets.len(), 1);
    assert_eq!(
        doc.sound_clips().unwrap().into_iter().collect::<Vec<_>>(),
        vec![AssetId::new("bell").unwrap()]
    );
    assert!(doc.hierarchy().unwrap().assets.contains("bell"));
    let player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    assert_eq!(player.sound_listener(), Some(ear));
    assert_eq!(player.sound_sources().count(), 2);
    assert!(player.omitted_components().is_empty());
}
#[test]
fn invalid_source_and_duplicate_listener_fail_before_play() {
    let (mut doc, _, parent, bell) = sound_scene();
    doc.edit(|e| e.node(parent)?.set(SoundListener::KEY, SoundListener {}))
        .unwrap();
    assert!(
        matches!(ScenePlayer::new(&doc, TickRate::HZ_120),Err(SceneError::Component(_,msg)) if msg.contains("listener"))
    );
    doc.edit(|e| {
        e.node(parent)?.components.remove(SoundListener::KEY);
        let mut source = SoundSource::new(AssetId::new("bad").unwrap());
        source.settings.far = source.settings.near;
        e.node(bell)?.set(SoundSource::KEY, source)
    })
    .unwrap();
    assert!(
        matches!(ScenePlayer::new(&doc, TickRate::HZ_120),Err(SceneError::Component(id,_)) if id==bell)
    );
}

#[cfg(feature = "audio")]
mod load;

#[cfg(feature = "audio")]
mod live {
    mod occlusion;
    use super::*;
    use crate::audio::{AudioError, Bus, Clip, Mixer, SoundBank};
    fn clip() -> Clip {
        Clip::from_pcm(48_000, vec![[0.25; 2]; 160]).unwrap()
    }
    fn block(mixer: &mut Mixer) -> [f32; 2] {
        let (mut l, mut r) = ([0.; 128], [0.; 128]);
        mixer.mix(48000, &mut l, &mut r);
        [l[127], r[127]]
    }
    #[test]
    fn tracks_parent_and_rotating_listener_without_restarting_or_flooding_the_queue() {
        let (doc, ear, parent, bell) = sound_scene();
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
        let mut bank = SoundBank::default();
        let mut sounds = SceneSounds::prepare(&player, &mut bank, |_| Ok(clip())).unwrap();
        let (output, mut mixer) = bank.mixer(4);
        for _ in 0..2048 {
            sounds.sync(&player, &output).unwrap();
        }
        assert_eq!(block(&mut mixer), [0., 0.25]);
        let v = sounds.voice(bell).unwrap();
        let tr = LocalTransform {
            rotation: Quat::from_rotation_y(std::f32::consts::PI),
            ..Default::default()
        };
        player.set_local(ear, tr).unwrap();
        sounds.sync(&player, &output).unwrap();
        assert_eq!(block(&mut mixer), [0.25, 0.]);
        player
            .set_local(parent, LocalTransform::at(Vec3::new(-3., 0., 0.)))
            .unwrap();
        sounds.sync(&player, &output).unwrap();
        assert_eq!(block(&mut mixer), [0., 0.25]);
        assert_eq!(sounds.voice(bell), Some(v));
        assert_eq!(output.stats().started, 1);
        player
            .set_local(parent, LocalTransform::at(Vec3::new(40., 0., 0.)))
            .unwrap();
        sounds.sync(&player, &output).unwrap();
        assert_eq!(block(&mut mixer), [0.; 2]);
        assert!(!output.is_live(v));
        player.set_local(parent, LocalTransform::default()).unwrap();
        sounds.sync(&player, &output).unwrap();
        assert_eq!(block(&mut mixer), [0.25, 0.]);
        assert_ne!(sounds.voice(bell), Some(v));
        assert_eq!(output.stats().queue_full, 0);
    }
    fn two_loops() -> (ScenePlayer, NodeId, NodeId, NodeId) {
        let (mut doc, ear, _, left) = sound_scene();
        let right = doc
            .edit(|e| {
                let right = e.insert("Other bell", None)?;
                e.node(right)?.local.translation.x = 10.;
                let mut source = SoundSource::new(AssetId::new("bell").unwrap());
                source.settings.spatial = true;
                source.settings.looping = true;
                source.settings.near = 4.;
                source.settings.far = 10.;
                e.node(right)?.set(SoundSource::KEY, source)?;
                e.node(ear)?.local.translation.x = 4.;
                Ok(right)
            })
            .unwrap();
        (
            ScenePlayer::new(&doc, TickRate::HZ_120).unwrap(),
            ear,
            left,
            right,
        )
    }

    #[test]
    fn closer_loop_becomes_audible_when_listener_moves_past_the_first() {
        use std::collections::BTreeMap;
        for (voices, concurrency) in [(1, 256), (8, 1)] {
            let (mut player, ear, left, right) = two_loops();
            let mut bank = SoundBank::default();
            let library =
                BTreeMap::from([(AssetId::new("bell").unwrap(), bank.add(clip(), concurrency))]);
            let mut sounds = SceneSounds::bind(&player, &library).unwrap();
            let (a, mut m) = bank.mixer(voices);
            sounds.sync(&player, &a).unwrap();
            assert_eq!(block(&mut m), [0.25, 0.]);
            assert!(sounds.voice(left).is_some());
            assert_eq!(sounds.voice(right), None);
            // Both bells remain within range. The loser must not require a
            // hide/show cycle just to follow the listener to the other side.
            player
                .set_local(ear, LocalTransform::at(Vec3::new(9., 0., 0.)))
                .unwrap();
            sounds.sync(&player, &a).unwrap();
            assert_eq!(block(&mut m), [0., 0.25]);
            assert!(sounds.voice(right).is_some());
            assert_eq!(sounds.voice(left), None);
            for _ in 0..512 {
                sounds.sync(&player, &a).unwrap();
            }
            block(&mut m);
            assert_eq!(
                (a.stats().started, a.stats().rejected, a.stats().stolen),
                (2, 0, 0)
            );
        }
    }

    #[test]
    fn tie_keeps_current_voice_and_explicit_stop_requires_replay() {
        let (mut player, ear, left, right) = two_loops();
        let mut bank = SoundBank::default();
        let mut music = SceneSounds::prepare(&player, &mut bank, |_| Ok(clip())).unwrap();
        let (a, mut mixer) = bank.mixer(1);
        player
            .set_local(ear, LocalTransform::at(Vec3::new(9., 0., 0.)))
            .unwrap();
        music.sync(&player, &a).unwrap();
        block(&mut mixer);
        let first = music.voice(right).unwrap();
        // Geometrically tied inside Near. The right bell was registered last.
        player
            .set_local(ear, LocalTransform::at(Vec3::new(6.5, 0., 0.)))
            .unwrap();
        music.sync(&player, &a).unwrap();
        block(&mut mixer);
        assert_eq!(music.voice(right), Some(first));
        a.stop(first).unwrap();
        block(&mut mixer);
        music.sync(&player, &a).unwrap();
        block(&mut mixer);
        assert!(music.voice(left).is_some());
        player
            .set_local(ear, LocalTransform::at(Vec3::new(9., 0., 0.)))
            .unwrap();
        music.sync(&player, &a).unwrap();
        block(&mut mixer);
        assert!(music.voice(right).is_none());
        assert!(music.replay(right));
        music.sync(&player, &a).unwrap();
        assert_eq!(block(&mut mixer), [0., 0.25]);
        assert_ne!(music.voice(right).unwrap(), first);
        assert_eq!(a.stats().started, 3);
    }

    #[test]
    fn a_short_priority_sound_delays_loops_but_never_delays_other_one_shots() {
        let (mut doc, _, _, bell) = sound_scene();
        let (line, missed) = doc
            .edit(|e| {
                let line = e.insert("Dialogue", None)?;
                let missed = e.insert("Footstep", None)?;
                let mut speech = SoundSource::new(AssetId::new("line").unwrap());
                speech.settings.bus = SoundBus::Voice;
                speech.settings.priority = 240;
                speech.settings.gain = 0.25;
                e.node(line)?.set(SoundSource::KEY, speech)?;
                e.node(missed)?.set(
                    SoundSource::KEY,
                    SoundSource::new(AssetId::new("step").unwrap()),
                )?;
                Ok((line, missed))
            })
            .unwrap();
        let player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
        let mut bank = SoundBank::default();
        let mut fx = SceneSounds::prepare(&player, &mut bank, |_| Ok(clip())).unwrap();
        let (a, mut m) = bank.mixer(1);
        fx.sync(&player, &a).unwrap();
        assert_eq!(block(&mut m), [0.0625; 2]);
        assert!(fx.voice(line).is_some());
        assert!(fx.voice(bell).is_none());
        block(&mut m);
        assert!(fx.voice(line).is_none());
        fx.sync(&player, &a).unwrap();
        assert_eq!(block(&mut m), [0., 0.25]);
        assert!(fx.voice(bell).is_some());
        a.stop_bus(Bus::Effects).unwrap();
        block(&mut m);
        fx.sync(&player, &a).unwrap();
        assert_eq!(block(&mut m), [0.; 2]);
        assert!(fx.voice(missed).is_none());
        assert_eq!((a.stats().started, a.stats().rejected), (2, 0));
    }

    #[test]
    fn movements_and_replacements_retry_the_latest_target_after_a_full_queue() {
        let (mut player, ear, left, right) = two_loops();
        let mut bank = SoundBank::default();
        let mut fx = SceneSounds::prepare(&player, &mut bank, |_| Ok(clip())).unwrap();
        let (a, mut m) = bank.mixer(1);
        fx.sync(&player, &a).unwrap();
        block(&mut m);
        let old = fx.voice(left).unwrap();
        for _ in 0..256 {
            a.stop_bus(Bus::Ui).unwrap();
        }
        player
            .set_local(ear, LocalTransform::at(Vec3::new(2., 0., 0.)))
            .unwrap();
        assert_eq!(fx.sync(&player, &a), Err(AudioError::QueueFull));
        block(&mut m);
        fx.sync(&player, &a).unwrap();
        assert_eq!(block(&mut m), [0., 0.25]);
        assert_eq!(fx.voice(left), Some(old));
        for _ in 0..256 {
            a.stop_bus(Bus::Ui).unwrap();
        }
        player
            .set_local(ear, LocalTransform::at(Vec3::new(9., 0., 0.)))
            .unwrap();
        assert_eq!(fx.sync(&player, &a), Err(AudioError::QueueFull));
        assert!(!a.is_live(old));
        assert!(fx.voice(right).is_none());
        block(&mut m);
        // A new pose arrived while back-pressured. Never send a stale pan.
        player
            .set_local(ear, LocalTransform::at(Vec3::new(11., 0., 0.)))
            .unwrap();
        fx.sync(&player, &a).unwrap();
        assert_eq!(block(&mut m), [0.25, 0.]);
        assert!(fx.voice(right).is_some());
        assert_eq!((a.stats().started, a.stats().queue_full), (2, 2));
    }

    #[test]
    fn hundreds_of_candidates_share_limits_across_different_asset_aliases() {
        use std::collections::BTreeMap;
        const BUDGET: usize = 19;
        const GROUPS: usize = 11;
        let mut bank = SoundBank::default();
        let mut ids = BTreeMap::new();
        let limits: [usize; GROUPS] = std::array::from_fn(|i| i % 4 + 1);
        for (k, limit) in limits.iter().enumerate() {
            let sound = bank.add(clip(), *limit);
            for alias in [0, 1] {
                ids.insert(AssetId::new(format!("s{k}.{alias}")).unwrap(), sound);
            }
        }
        let mut doc = SceneDocument::new("Street").unwrap();
        let mut candidates = Vec::new();
        doc.edit(|e| {
            for i in 0..700 {
                let key = i % GROUPS;
                let alias = (i / GROUPS) % 2;
                let node = e.insert("Emitter", None)?;
                let mut source = SoundSource::new(AssetId::new(format!("s{key}.{alias}")).unwrap());
                source.settings.looping = true;
                source.settings.priority = ((i * 47) % 9) as u8;
                source.settings.gain = ((i * 31) % 701 + 1) as f32 / 702.;
                candidates.push((
                    source.settings.priority,
                    source.settings.gain.to_bits(),
                    node,
                    key,
                ));
                e.node(node)?.set(SoundSource::KEY, source)?;
            }
            Ok(())
        })
        .unwrap();
        let player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
        let mut sounds = SceneSounds::bind(&player, &ids).unwrap();
        let (audio, mut mixer) = bank.mixer(BUDGET);
        sounds.sync(&player, &audio).unwrap();
        block(&mut mixer);
        // Deliberately simple full sort as an independent reference for the
        // two in-place partitions in the runtime.
        candidates.sort_by_key(|&(priority, gain, _, _)| std::cmp::Reverse((priority, gain)));
        let mut left = limits;
        let mut total = 0;
        for (_, _, id, group) in candidates {
            let selected = total < BUDGET && left[group] > 0;
            assert_eq!(sounds.voice(id).is_some(), selected);
            if selected {
                total += 1;
                left[group] -= 1;
            }
        }
        let s = audio.stats();
        assert_eq!((s.active as usize, s.started as usize), (BUDGET, BUDGET));
        assert_eq!((s.rejected, s.stolen, s.queue_full), (0, 0, 0));
    }

    #[test]
    fn failed_load_is_atomic_and_duplicate_clips_share_one_registration() {
        let (mut doc, _, _, bell) = sound_scene();
        doc.edit(|e| {
            e.duplicate(bell)?;
            let b = e.insert("Click", None)?;
            e.node(b)?.set(
                SoundSource::KEY,
                SoundSource::new(AssetId::new("click").unwrap()),
            )
        })
        .unwrap();
        let player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
        let mut bank = SoundBank::default();
        assert!(
            SceneSounds::prepare(&player, &mut bank, |id| {
                if id.as_str() == "bell" {
                    Ok(clip())
                } else {
                    Err(std::io::Error::other("missing"))
                }
            })
            .is_err()
        );
        assert!(bank.is_empty());
        let mut loads = 0;
        let mut sounds = SceneSounds::prepare(&player, &mut bank, |_| {
            loads += 1;
            Ok(clip())
        })
        .unwrap();
        assert_eq!((loads, bank.len()), (2, 2));
        let (audio, mut mixer) = bank.mixer(4);
        sounds.sync(&player, &audio).unwrap();
        block(&mut mixer);
        assert_eq!(audio.stats().active, 3);
        block(&mut mixer);
        sounds.sync(&player, &audio).unwrap();
        block(&mut mixer);
        assert_eq!((audio.stats().active, audio.stats().started), (2, 3));
    }
    #[test]
    fn dropping_one_scene_never_stops_another_even_if_the_queue_is_full() {
        let (doc, _, _, bell) = sound_scene();
        let player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
        let mut bank = SoundBank::default();
        let cue = bank.add(clip(), 4);
        let library = std::collections::BTreeMap::from([(AssetId::new("bell").unwrap(), cue)]);
        let mut first = SceneSounds::bind(&player, &library).unwrap();
        let mut second = SceneSounds::bind(&player, &library).unwrap();
        let (a, mut m) = bank.mixer(4);
        let (other, _) = SoundBank::default().mixer(4);
        assert_eq!(first.sync(&player, &other), Err(AudioError::ForeignSound));
        first.sync(&player, &a).unwrap();
        second.sync(&player, &a).unwrap();
        block(&mut m);
        let own = first.voice(bell).unwrap();
        let keep = second.voice(bell).unwrap();
        for _ in 0..256 {
            a.stop_bus(Bus::Music).unwrap();
        }
        drop(first);
        assert!(!a.is_live(own) && a.is_live(keep));
        block(&mut m);
        assert_eq!(a.stats().active, 1);
        assert_eq!(second.sync(&player, &other), Err(AudioError::ForeignSound));
        assert!(second.replay(bell));
        second.sync(&player, &a).unwrap();
        assert_ne!(second.voice(bell), Some(keep));
        second.reset();
        block(&mut m);
        assert_eq!(a.stats().active, 0);
    }
}
