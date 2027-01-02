//! Verify the file produced by native controls independently of the inspector.
use anyhow::{Context, Result, ensure};
use rnkit_game::scene::{Body, BodyKind, BodyShape, BodySpace, SceneDocument};
use std::path::Path;
pub(super) fn verify(file: &Path, flat: bool) -> Result<()> {
    let scene = SceneDocument::load(file)?;
    let space = if flat {
        BodySpace::Planar
    } else {
        BodySpace::Spatial
    };
    ensure!(
        scene.nodes().len() == 3 && scene.body_counts()? == if flat { [2, 0] } else { [0, 2] },
        "Expected a floor and a ball in the active world"
    );
    for (name, kind, shape) in [
        ("Floor", BodyKind::Fixed, BodyShape::Auto),
        ("Ball", BodyKind::Dynamic, BodyShape::Capsule),
    ] {
        let node = scene.node(scene.find(name)?)?;
        let body = node.read::<Body>(Body::KEY)?.context("Missing body")?;
        ensure!(
            body.space == space && body.kind == kind && body.shape == shape,
            "Incorrect settings for {name} {body:?}"
        );
        ensure!(
            node.local.translation.y == if kind == BodyKind::Fixed { -1.5 } else { 1.5 },
            "Preview overwrote the authored pose"
        );
    }
    Ok(())
}

/// Check the document independently of the live HUD and of the editor.
pub(super) fn verify_character(file: &Path, flat: bool, touch: bool) -> Result<()> {
    use rnkit_game::scene::{Character, CharacterControl, CharacterMode};
    let doc = SceneDocument::load(file)?;
    let pilot = doc.node(doc.find("Player")?)?;
    let floor = doc.node(doc.find("Floor")?)?;
    let body = pilot.read::<Body>(Body::KEY)?.context("Missing collider")?;
    let character = pilot
        .read::<Character>(Character::KEY)?
        .context("Missing controls")?;
    ensure!(
        character.follow
            && character.control == CharacterControl::Local
            && character.mode
                == if flat {
                    CharacterMode::Platformer
                } else {
                    CharacterMode::Walker
                },
        "Incorrect character {character:?}"
    );
    ensure!(
        body.space == character.space()
            && body.kind == BodyKind::Kinematic
            && body.shape == character.body().shape,
        "Incorrect player shape"
    );
    ensure!(
        doc.nodes().len()
            == (if !touch {
                3
            } else if flat {
                6
            } else {
                5
            })
            && floor
                .read::<Body>(Body::KEY)?
                .is_some_and(|b| b.kind == BodyKind::Fixed && b.space == body.space),
        "Missing matching floor"
    );
    ensure!(
        (pilot.local.translation.x - floor.local.translation.x).abs() < 0.001,
        "Playback position was saved"
    );
    if touch {
        use rnkit_game::ui::{Widget, WidgetKind};
        let widget = |name: &str| -> Result<Widget> {
            doc.node(doc.find(name)?)?
                .read(Widget::KEY)?
                .context("missing HUD")
        };
        ensure!(
            widget("Move")?.kind == WidgetKind::Stick && widget("Jump")?.action == 0,
            "Missing stick or jump"
        );
        ensure!(
            if flat {
                widget("Dash")?.action == 2
            } else {
                doc.find("Dash").is_err()
            },
            "Wrong dash controls"
        );
        println!("Verified touch controls on the saved player scene");
    }
    Ok(())
}
