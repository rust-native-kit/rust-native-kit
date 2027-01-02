use rnkit_game_scene::{ComponentCatalog, SceneDocument, SceneError, json};
use rnkit_particles::{Effect, Spread};

#[test]
fn builtins_do_not_require_or_modify_the_project_file() {
    let project = ComponentCatalog::default();
    let forms = project.with_builtins().unwrap();
    assert!(project.is_empty());
    let mut doc = SceneDocument::new("Emitter").unwrap();
    let id = doc
        .edit(|edit| {
            let id = edit.insert("Sparks", None)?;
            forms.add(edit, id, Effect::KEY)?;
            forms.set(edit, id, Effect::KEY, "spread", json!("volume"))?;
            forms.set(edit, id, Effect::KEY, "start_color", json!([255, 120, 30]))?;
            Ok(id)
        })
        .unwrap();
    let bytes = doc.bytes().unwrap();
    let loaded = SceneDocument::parse(&bytes).unwrap();
    let data = loaded
        .node(id)
        .unwrap()
        .read::<Effect>(Effect::KEY)
        .unwrap()
        .unwrap();
    assert_eq!(
        data,
        Effect {
            spread: Spread::Volume,
            start_color: [255, 120, 30],
            ..Effect::default()
        }
    );
    assert_eq!(loaded.bytes().unwrap(), bytes);
    assert!(ComponentCatalog::parse(br#"{"version":1,"components":{"rnkit.particles":{"label":"Fake","defaults":{"n":1},"fields":[{"key":"n","kind":"integer"}]}}}"#).is_err());
    for (key, value) in [
        ("typo", json!(1)),
        ("capacity", json!(4097)),
        ("gravity", json!([4, 6])),
        ("rate", json!(-5)),
        ("spread", json!("typo")),
    ] {
        assert!(
            doc.edit(|edit| {
                edit.node(id)?.components.get_mut(Effect::KEY).unwrap()[key] = value;
                Ok(())
            })
            .is_err()
        );
        assert_eq!(doc.bytes().unwrap(), bytes);
    }
}

#[test]
fn combined_scene_budgets_are_atomic() {
    for (capacity, allowed) in [(4096, 4), (1, 256)] {
        let mut doc = SceneDocument::new("Bounded").unwrap();
        let data = Effect {
            capacity,
            ..Effect::default()
        };
        doc.edit(|edit| {
            for _ in 0..allowed {
                let id = edit.insert("Dust", None)?;
                edit.node(id)?.set(Effect::KEY, data)?;
            }
            Ok(())
        })
        .unwrap();
        let bytes = doc.bytes().unwrap();
        let err = doc
            .edit(|edit| {
                let id = edit.insert("One too many", None)?;
                edit.node(id)?.set(Effect::KEY, data)
            })
            .unwrap_err();
        assert!(matches!(err, SceneError::Limit(_)));
        assert_eq!(bytes, doc.bytes().unwrap());
    }
}
