//! Editor operations that establish a playable character in one undo entry.
use super::*;

pub(crate) fn character(space: BodySpace) -> Character {
    match space {
        BodySpace::Planar => Character::platformer(),
        BodySpace::Spatial => Character::walker(),
    }
}
impl Editor {
    pub(super) fn player_warning(&self, player: &ScenePlayer) -> SceneResult<Option<String>> {
        let (space, i) = if self.rig.mode == ViewMode::Planar {
            (BodySpace::Planar, 0)
        } else {
            (BodySpace::Spatial, 1)
        };
        let Some(id) = player.local_character(space) else {
            return Ok(None);
        };
        let doc = self.history.scene();
        let Some(issue) = doc.physics_summary()?.support_issues[i] else {
            return Ok(None);
        };
        Ok(Some(format!(
            "{} (#{}): {}. {}",
            doc.node(id)?.name,
            id.0,
            issue.message(),
            issue.hint()
        )))
    }

    pub(super) fn fit_character(&self, id: NodeId, space: BodySpace) -> Body {
        let sprite = self.editing.sprite(id);
        let model = self.editing.model(id);
        let primitive = self
            .editing
            .node(id)
            .and_then(|n| n.primitive)
            .map(|p| p.shape);
        let mut body = character(space).body();
        if sprite.is_none() && model.is_none() && primitive.is_none() {
            return body;
        }
        // Fit in local units. Global scaling is applied once by the solver.
        let bounds = ColliderGeometry::fit_with_model(
            &Body::kinematic(space),
            primitive,
            sprite,
            model,
            Vec3::ONE,
        );
        body.offset = bounds.center;
        body.size = match space {
            BodySpace::Planar => bounds.size.with_z(1.),
            BodySpace::Spatial => {
                let d = bounds.size.min_element();
                Vec3::new(d, bounds.size.y, d)
            }
        }
        .max(Vec3::splat(0.0001));
        body
    }

    /// Replace a velocity track with local controls. No existing physics
    /// settings are overwritten. Undo restores the track and the old pose.
    pub fn make_player(&mut self) -> Result<NodeId> {
        let id = self.id()?;
        let selected = self.inspect()?.context("Select an object first")?;
        let space = selected.body_space;
        let c = character(space);
        let body = selected.character_body;
        self.edit("Make player", |e| {
            let n = e.node(id)?;
            if let Some(current) = n.read::<Character>(Character::KEY)? {
                n.set(
                    Character::KEY,
                    Character {
                        control: CharacterControl::Local,
                        follow: true,
                        ..current
                    },
                )?;
            } else {
                if !n.components.contains_key(Body::KEY) {
                    n.set(Body::KEY, body)?;
                }
                n.components.remove(Velocity::KEY);
                c.attach(n)?;
            }
            Ok(id)
        })
    }

    pub(super) fn add_player_and_floor(&mut self, tiles: bool) -> Result<NodeId> {
        let volume = !tiles && self.rig.mode == ViewMode::Spatial;
        let space = if volume {
            BodySpace::Spatial
        } else {
            BodySpace::Planar
        };
        if let Some(id) = self.editing.local_character(space) {
            let other = self.history.scene().node(id)?;
            bail!(
                "{} already has local controls. Duplicate it to make a scripted character, or switch Control to Script and turn off Follow camera first.",
                other.name
            );
        }
        let center = self.rig.center;
        let title = if tiles {
            "Add player on tiles"
        } else {
            "Add player and floor"
        };
        let player = self.edit(title, |e| {
            let id = if tiles {
                e.add_player_on_tiles(center.truncate().extend(0.))?
            } else {
                e.add_player_and_floor(space, center)?
            };
            e.select(Some(id));
            Ok(id)
        })?;
        if tiles {
            self.rig.mode = ViewMode::Planar;
            self.finish_painting();
        }
        Ok(player)
    }
}

// Copying an avatar, including a nested one, must never take the original's
// controls or camera. Keep all authored motion and collider tuning.
pub(super) fn duplicate(e: &mut Edit, source: NodeId) -> SceneResult<NodeId> {
    let copy = e.duplicate(source)?;
    for &id in copy.ids.values() {
        let n = e.node(id)?;
        if let Some(c) = n.read::<Character>(Character::KEY)?
            && (c.follow || c.control == CharacterControl::Local)
        {
            n.set(Character::KEY, c.scripted())?;
        }
    }
    Ok(copy.root)
}
