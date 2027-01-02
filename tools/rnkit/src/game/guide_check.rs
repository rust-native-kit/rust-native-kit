//! Follow the instructions in the generated README as a game author.
//! The snippets and field names must build in both real client packages.
use super::*;
use serde_json::{Value, json};

fn section<'a>(text: &'a str, start: &str, end: &str) -> Result<&'a str> {
    text.split_once(start)
        .and_then(|(_, tail)| tail.split_once(end))
        .map(|(part, _)| part)
        .with_context(|| format!("Missing guide section {start:?}"))
}

fn add_button(dir: &Path) -> Result<()> {
    let path = dir.join("scenes/main.scene");
    let mut scene: Value = serde_json::from_slice(&fs::read(&path)?)?;
    // A 3D game also starts with a ground and a sky.
    let id = scene["next_id"].as_u64().context("Missing next_id")?;
    scene["nodes"][id.to_string()] = json!({
        "name":"Interact","components":{"rnkit.widget":{
            "kind":"button","label":"Start","action":2,
            "enabled":true,"layer":1,"anchor":[0.5,0],"pivot":[0.5,0],
            "offset":[0,16],"stretch":[0,0],"size":[272,42],"children":"overlay",
            "padding":0,"gap":8,"clip":true,"fill":[24,32,46],"accent":[66,199,180],
            "text_color":[243,249,255],"font_size":15,"opacity":1,"radius":8,"value":1
        }}
    });
    scene["next_id"] = json!(id + 1);
    fs::write(path, serde_json::to_vec_pretty(&scene)?)?;
    Ok(())
}

fn follow_guide(dir: &Path) -> Result<()> {
    let guide = fs::read_to_string(dir.join("README.md"))?;
    let motion = section(&guide, "## Move an object", "## Add a button")?;
    let hud = section(&guide, "## Add a button", "## Check the button")?;
    let path = dir.join("src/lib.rs");
    let mut code = fs::read_to_string(&path)?;
    for paragraph in [motion, hud] {
        let field = section(paragraph, "field `", "`")?;
        let init = section(paragraph, "include `", "`")?;
        let binding = section(paragraph, "`let ", "`")?;
        code = code
            .replacen(
                "pub player: ScenePlayer,",
                &format!("{field}\n    pub player: ScenePlayer,"),
                1,
            )
            .replacen(
                "Ok(Self {",
                &format!("let {binding}\n        Ok(Self {{\n            {init}"),
                1,
            );
    }
    let step = "self.player.step_context(ctx);";
    assert_eq!(code.matches(step).count(), 1);
    let before = section(motion, "```rust\n", "```")?;
    let after = section(hud, "```rust\n", "```")?;
    code = code.replacen(step, &format!("{before}\n{step}\n{after}"), 1);
    let check = section(&guide, "## Check the button", "## Measure a change")?;
    code.push_str(section(check, "```rust\n", "```")?);
    code.push_str(VERIFY);
    fs::write(path, code)?;
    Ok(())
}

const VERIFY: &str = r#"
#[test]
fn guide_moves_for_one_second() {
    let mut game = SceneTest::new(ProjectScene::load().unwrap());
    game.advance_ticks(ProjectScene::TICK_RATE.hz(), Input { direction: Vec2::X, ..Default::default() });
    let scene = game.scene();
    let pose = scene.player.local(scene.node).unwrap();
    assert!((pose.translation.x - 3.).abs() < 0.0001);
    assert!(pose.rotation.w < 0.99);
}
"#;

#[test]
#[ignore = "compiles and runs both standalone project packages"]
fn generated_guides_drive_the_actual_scene() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let kit = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    for (name, dimension, hz) in [
        ("guide-flat", Dimension::Flat, 60),
        ("guide-depth", Dimension::Deep, 120),
    ] {
        let dir = tmp.path().join(name);
        init(
            &super::Kit::Checkout(kit.clone()),
            &dir,
            dimension,
            Template::Single,
            hz,
        )?;
        add_button(&dir)?;
        follow_guide(&dir)?;
        suite::project(&dir, false, Some(kit.clone()), None, false, None)?;
    }
    Ok(())
}
