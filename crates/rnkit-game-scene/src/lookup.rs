//! Resolve project bindings during scene construction. Keep the returned
//! IDs in the game state so fixed updates do not have to search by name.
use super::{MAX_DEPTH, Node, NodeId, SceneDocument, SceneError, SceneResult, valid_name};

#[derive(Clone, Copy)]
enum Scope {
    Anywhere,
    Children(Option<NodeId>),
}

impl Scope {
    fn includes(self, node: &Node) -> bool {
        match self {
            Self::Anywhere => true,
            Self::Children(parent) => node.parent() == parent,
        }
    }
    fn describe(self, scene: &SceneDocument) -> String {
        match self {
            Self::Anywhere => format!("in scene {:?}", scene.name()),
            Self::Children(None) => format!("at the root of scene {:?}", scene.name()),
            Self::Children(Some(id)) => format!("under {:?} (#{id})", scene.nodes[&id].name),
        }
    }
}

impl SceneDocument {
    /// Find a single node anywhere in this document, including hidden nodes.
    /// The match is exact and case-sensitive. Repeated names are permitted in
    /// the document. Use [Self::find_path] to disambiguate different parents.
    ///
    /// Resolve once when loading and store the ID for later ticks.
    pub fn find(&self, name: &str) -> SceneResult<NodeId> {
        self.required_node(name, Scope::Anywhere)
    }

    /// Return None for an absent optional binding. Ambiguity is still an error.
    pub fn find_optional(&self, name: &str) -> SceneResult<Option<NodeId>> {
        self.lookup(name, Scope::Anywhere)
    }

    /// Walk a path from the scene roots, one direct child at a time.
    /// Each element is a literal node name, including spaces or slashes.
    /// For example, use doc.find_path(["Lobby", "Player 1"]).
    pub fn find_path<I, S>(&self, path: I) -> SceneResult<NodeId>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut parent = None;
        for (depth, segment) in path.into_iter().enumerate() {
            if depth >= MAX_DEPTH {
                return Err(SceneError::Limit("node path depth"));
            }
            parent = Some(self.required_node(segment.as_ref(), Scope::Children(parent))?);
        }
        parent.ok_or_else(|| {
            SceneError::Lookup("The node path is empty. Start with a root node name.".into())
        })
    }

    fn lookup(&self, name: &str, scope: Scope) -> SceneResult<Option<NodeId>> {
        if !valid_name(name) {
            return Err(SceneError::Name);
        }
        let mut matches = self
            .nodes()
            .filter(|(_, n)| n.name == name && scope.includes(n));
        let Some((first, _)) = matches.next() else {
            return Ok(None);
        };
        if let Some((second, _)) = matches.next() {
            let fix = match scope {
                Scope::Anywhere => {
                    "Use find_path with a unique parent, a NodeId, or rename one in Hierarchy."
                }
                Scope::Children(_) => "Rename one of the siblings in Hierarchy or use its NodeId.",
            };
            return Err(SceneError::Lookup(format!(
                "Multiple nodes named {name:?} {} (#{first}, #{second}). {fix}",
                scope.describe(self)
            )));
        }
        Ok(Some(first))
    }

    fn required_node(&self, name: &str, scope: Scope) -> SceneResult<NodeId> {
        self.lookup(name, scope)?.ok_or_else(|| {
            let nodes = || self.nodes().filter(|(_, n)| scope.includes(n));
            let mut msg = format!("No node named {name:?} {}.", scope.describe(self));
            if let Some((_, candidate)) = nodes().find(|(_, n)| n.name.eq_ignore_ascii_case(name)) {
                msg.push_str(&format!(
                    " Check capitalization. Found {:?}.",
                    candidate.name
                ));
            } else {
                let names = nodes()
                    .take(4)
                    .map(|(_, n)| format!("{:?}", n.name))
                    .collect::<Vec<_>>();
                if !names.is_empty() {
                    msg.push_str(&format!(" Names here include {}.", names.join(", ")));
                }
            }
            msg.push_str(" Check Hierarchy or update the name in your game code.");
            SceneError::Lookup(msg)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookup_handles_utf8_slashes_and_repeated_names_in_different_branches() -> SceneResult<()> {
        let mut scene = SceneDocument::new("Level")?;
        let (a, b, player) = scene.edit(|edit| {
            let a = edit.insert("팀 A/B", None)?;
            let b = edit.insert("팀 B", None)?;
            let player = edit.insert("Pilot", Some(a))?;
            edit.node(player)?.visible = false;
            edit.insert("Pilot", Some(b))?;
            Ok((a, b, player))
        })?;
        assert_eq!(scene.find("팀 A/B")?, a);
        assert_eq!(scene.find_path(["팀 A/B", "Pilot"])?, player);
        assert_eq!(scene.find_optional("Optional")?, None);
        let conflict = scene.find_optional("Pilot").unwrap_err().to_string();
        assert!(
            conflict.contains("#3") && conflict.contains("#4") && conflict.contains("find_path")
        );
        assert!(
            scene
                .find_path(["Pilot"])
                .unwrap_err()
                .to_string()
                .contains("root")
        );
        let case = scene
            .find_path(["팀 A/B", "pilot"])
            .unwrap_err()
            .to_string();
        assert!(case.contains("Pilot") && case.contains("팀 A/B"));
        assert!(scene.find_path(std::iter::empty::<&str>()).is_err());
        assert_eq!(scene.find_optional(" "), Err(SceneError::Name));
        scene.edit(|edit| {
            edit.insert("Pilot", Some(b))?;
            Ok(())
        })?;
        assert!(
            scene
                .find_path(["팀 B", "Pilot"])
                .unwrap_err()
                .to_string()
                .contains("siblings")
        );
        Ok(())
    }
}
