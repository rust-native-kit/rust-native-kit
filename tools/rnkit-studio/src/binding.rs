//! Generate one binding on explicit request. Code is never written to disk.
//! Use the same resolution rules as the runtime and verify every candidate.
use anyhow::{Result, ensure};
use rnkit_game::{
    scene::{NodeId, SceneDocument},
    ui::{Widget, WidgetKind},
};

/// A declaration to place after the player in ProjectScene::from_document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RustBinding {
    pub declaration: String,
    /// A name change may be preferable when a path is ambiguous.
    pub uses_id: bool,
}

impl super::Editor {
    pub fn rust_binding(&self, id: NodeId, revision: u64) -> Result<RustBinding> {
        ensure!(
            self.playback() == super::Playback::Editing
                && self.transform_status().is_none()
                && self.drag.is_none()
                && self.hud_drag.is_none(),
            "Finish the current action before copying a Rust binding."
        );
        ensure!(
            self.history().revision() == revision && self.selected() == Some(id),
            "The selection changed. Select the object and copy again."
        );
        binding(self.history().scene(), id)
    }
}

fn binding(doc: &SceneDocument, id: NodeId) -> Result<RustBinding> {
    let node = doc.node(id)?;
    let role = node.read::<Widget>(Widget::KEY)?.map(|w| w.kind);
    let target = match role {
        Some(WidgetKind::Button) => "button",
        Some(WidgetKind::Label) => "label",
        Some(WidgetKind::Meter) => "meter",
        Some(WidgetKind::Panel) => "panel",
        Some(WidgetKind::Stick) => "stick",
        None => "node",
    };
    let unique = doc.find(&node.name).ok() == Some(id);
    if unique && role == Some(WidgetKind::Button) {
        return Ok(RustBinding {
            declaration: format!("let button = player.button({:?})?;", node.name),
            uses_id: false,
        });
    }
    let mut uses_id = false;
    let lookup = if unique {
        format!("doc.find({:?})?", node.name)
    } else {
        let mut names = vec![node.name.as_str()];
        let mut parent = node.parent();
        while let Some(p) = parent {
            let item = doc.node(p)?;
            names.push(&item.name);
            parent = item.parent();
        }
        names.reverse();
        if doc.find_path(&names).ok() == Some(id) {
            format!("doc.find_path({names:?})?")
        } else {
            uses_id = true;
            format!("rnkit_game::scene::NodeId({})", id.0)
        }
    };
    let suffix = if role.is_some() { ".0" } else { "" };
    Ok(RustBinding {
        declaration: format!("let {target} = {lookup}{suffix};"),
        uses_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escaped_names_and_widget_ids_produce_typed_rust() -> Result<()> {
        let mut doc = SceneDocument::new("Test")?;
        let (root, id, button) = doc.edit(|s| {
            let root = s.insert("팀 / \"파랑\"", None)?;
            let id = s.insert("A\\B", Some(root))?;
            let button = s.insert("Start", Some(root))?;
            s.node(button)?
                .set(Widget::KEY, Widget::button("Start", 1))?;
            Ok((root, id, button))
        })?;
        assert_eq!(
            binding(&doc, root)?.declaration,
            r#"let node = doc.find("팀 / \"파랑\"")?;"#
        );
        assert_eq!(
            binding(&doc, id)?.declaration,
            r#"let node = doc.find("A\\B")?;"#
        );
        assert_eq!(
            binding(&doc, button)?.declaration,
            r#"let button = player.button("Start")?;"#
        );
        doc.edit(|s| {
            s.insert("Start", None)?;
            s.insert("A\\B", Some(root))?;
            Ok(())
        })?;
        let path = binding(&doc, button)?;
        assert!(!path.uses_id);
        assert_eq!(
            path.declaration,
            r#"let button = doc.find_path(["팀 / \"파랑\"", "Start"])?.0;"#
        );
        let exact = binding(&doc, id)?;
        assert!(exact.uses_id);
        assert_eq!(
            exact.declaration,
            format!("let node = rnkit_game::scene::NodeId({});", id.0)
        );
        assert!(binding(&doc, NodeId(999)).is_err());
        Ok(())
    }
}
