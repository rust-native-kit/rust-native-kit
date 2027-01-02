//! Studio presets are ordinary scene components. A single undo removes the
//! entire creation and they work without project-specific metadata.
use super::*;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectPreset {
    HudButton,
    HudMeter,
    HudLabel,
    HudPanel,
    Dialogue,
    Bag,
    Particles,
    Patrol,
    AttachRoute,
    Waypoint,
    PlayerAndFloor,
    PlayerOnTiles,
    MakePlayer,
    TouchControls,
    DynamicBall,
    FixedFloor,
    Tilemap,
    Terrain,
    Decal,
    ReflectionProbe,
    Water,
    Grass,
    PointLight,
    SpotLight,
    Sun,
    Environment,
}
impl ObjectPreset {
    fn title(self) -> &'static str {
        match self {
            Self::HudButton => "Interact",
            Self::HudMeter => "Progress",
            Self::HudLabel => "Label",
            Self::HudPanel => "Panel",
            Self::Dialogue => "Dialogue",
            Self::Bag => "Bag",
            Self::Particles => "Particles",
            Self::Patrol => "Patrol",
            Self::AttachRoute => "Route",
            Self::Waypoint => "Point",
            Self::PlayerAndFloor | Self::PlayerOnTiles | Self::MakePlayer => "Player",
            Self::TouchControls => "Move",
            Self::DynamicBall => "Ball",
            Self::FixedFloor => "Floor",
            Self::Tilemap => "Tilemap",
            Self::Terrain => "Terrain",
            Self::Decal => "Decal",
            Self::ReflectionProbe => "Reflection probe",
            Self::Water => "Water",
            Self::Grass => "Grass",
            Self::PointLight => "Point light",
            Self::SpotLight => "Spot light",
            Self::Sun => "Sun",
            Self::Environment => "Environment",
        }
    }
    fn widget(self, n: usize) -> Widget {
        let index = (n % 5) as f32;
        match self {
            Self::HudButton => Widget {
                offset: vec2(-24., -24. - index * 56.),
                ..Widget::default()
            },
            Self::HudMeter => Widget {
                kind: WidgetKind::Meter,
                label: "75%".into(),
                value: 0.75,
                anchor: Vec2::ZERO,
                pivot: Vec2::ZERO,
                size: vec2(210., 26.),
                offset: vec2(24., 24. + index * 34.),
                fill: [25, 40, 55],
                accent: [10, 138, 126],
                font_size: 14.,
                ..Widget::default()
            },
            Self::HudLabel => Widget {
                kind: WidgetKind::Label,
                label: "Label".into(),
                anchor: vec2(0., 1.),
                pivot: vec2(0., 1.),
                size: vec2(144., 36.),
                offset: vec2(24., -24. - index * 44.),
                ..Widget::default()
            },
            Self::HudPanel => Widget {
                size: vec2(256., 192.),
                stretch: Vec2::ZERO,
                anchor: Vec2::splat(0.5),
                pivot: Vec2::splat(0.5),
                offset: Vec2::splat(index * 16.),
                radius: 14.,
                padding: 12.,
                children: Arrangement::Column,
                opacity: 0.9,
                ..Widget::panel()
            },
            Self::Dialogue
            | Self::Bag
            | Self::Particles
            | Self::Patrol
            | Self::AttachRoute
            | Self::Waypoint
            | Self::PlayerAndFloor
            | Self::PlayerOnTiles
            | Self::MakePlayer
            | Self::TouchControls
            | Self::DynamicBall
            | Self::Tilemap
            | Self::Terrain
            | Self::Decal
            | Self::ReflectionProbe
            | Self::Water
            | Self::Grass
            | Self::PointLight
            | Self::SpotLight
            | Self::Sun
            | Self::Environment
            | Self::FixedFloor => unreachable!(),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct HudDrag {
    id: NodeId,
    pointer: u64,
    start: Vec2,
    hud: Hud,
    rect: Rect,
    offset: Vec2,
    size: Vec2,
    resize: Option<Vec2>,
}
impl Editor {
    pub fn add_preset(&mut self, preset: ObjectPreset) -> Result<NodeId> {
        match preset {
            ObjectPreset::Tilemap => return self.add_tilemap(),
            ObjectPreset::Terrain => return self.add_terrain(),
            ObjectPreset::Decal => return self.add_decal(),
            ObjectPreset::ReflectionProbe => return self.add_probe(),
            ObjectPreset::Water => return self.add_water(),
            ObjectPreset::Grass => return self.add_grass(),
            ObjectPreset::PlayerAndFloor => return self.add_player_and_floor(false),
            ObjectPreset::PlayerOnTiles => return self.add_player_and_floor(true),
            ObjectPreset::MakePlayer => return self.make_player(),
            ObjectPreset::TouchControls => {
                let space = if self.rig.mode == ViewMode::Planar {
                    BodySpace::Planar
                } else {
                    BodySpace::Spatial
                };
                let id=self.editing.local_character(space).context("Choose Create → Add player and floor first, or switch to the view with your local player.")?;
                return self.edit("Add touch controls", |e| {
                    let stick = e.add_touch_controls(id)?;
                    e.select(Some(stick));
                    Ok(stick)
                });
            }
            ObjectPreset::Dialogue | ObjectPreset::Bag => {
                // The code of the game finds the panel by this name.
                let name = preset.title();
                if self.player().ui().id(name).is_ok() {
                    anyhow::bail!("This scene has a {name} panel already.");
                }
                let panel = Prefab::from_scene(if preset == ObjectPreset::Bag {
                    SceneDocument::bag()?
                } else {
                    SceneDocument::dialogue()?
                })?;
                return self.edit(&format!("Add {name}"), |e| {
                    let id = e.instantiate(&panel, None)?.root;
                    e.select(Some(id));
                    Ok(id)
                });
            }
            ObjectPreset::Patrol => return self.add_patrol(false),
            ObjectPreset::AttachRoute => return self.add_patrol(true),
            ObjectPreset::Waypoint => return self.add_waypoint(),
            ObjectPreset::PointLight
            | ObjectPreset::SpotLight
            | ObjectPreset::Sun
            | ObjectPreset::Environment => return self.add_light(preset),
            _ => {}
        }
        let names: HashSet<_> = self
            .history
            .scene()
            .nodes()
            .map(|(_, n)| n.name.as_str())
            .collect();
        let title = preset.title();
        let mut name = title.to_owned();
        let mut number = 2;
        while names.contains(name.as_str()) {
            name = format!("{title} {number}");
            number += 1;
        }
        let center = self.rig.center;
        let volume = self.rig.mode == ViewMode::Spatial;
        if matches!(preset, ObjectPreset::DynamicBall | ObjectPreset::FixedFloor) {
            let space = if volume {
                BodySpace::Spatial
            } else {
                BodySpace::Planar
            };
            let (shape, color, body, height, scale) = if preset == ObjectPreset::DynamicBall {
                (
                    if volume { Shape::Sphere } else { Shape::Disc },
                    [255, 161, 69],
                    Body::dynamic(space),
                    1.5,
                    Vec3::ONE,
                )
            } else {
                (
                    if volume { Shape::Box } else { Shape::Rectangle },
                    [87, 133, 188],
                    Body::fixed(space),
                    -1.5,
                    vec3(7., 0.5, if volume { 4. } else { 1. }),
                )
            };
            return self.edit("Add rigid body", |e| {
                let id = e.insert(name, None)?;
                let node = e.node(id)?;
                node.local.translation = center + height * Vec3::Y;
                node.local.scale = scale;
                node.set(Primitive::KEY, Primitive::new(shape, color))?;
                node.set(Body::KEY, body)?;
                e.select(Some(id));
                Ok(id)
            });
        }
        if preset == ObjectPreset::Particles {
            return self.edit("Add particle emitter", |e| {
                let id = e.insert(name, None)?;
                let node = e.node(id)?;
                node.local.translation = center;
                node.set(
                    Effect::KEY,
                    Effect {
                        spread: if volume {
                            Spread::Volume
                        } else {
                            Spread::Planar
                        },
                        ..Effect::default()
                    },
                )?;
                e.select(Some(id));
                Ok(id)
            });
        }
        let tree = self.player().ui();
        let parent = self.selected().filter(|id| {
            preset != ObjectPreset::HudPanel
                && tree.get(id.0).is_some_and(|w| w.kind == WidgetKind::Panel)
        });
        let mut widget = preset.widget(number - 2);
        if parent.is_some() {
            widget.anchor = Vec2::ZERO;
            widget.pivot = Vec2::ZERO;
            widget.offset = Vec2::ZERO;
            widget.size.x = 0.;
            widget.stretch.x = 1.;
        }
        self.edit("Add HUD widget", |e| {
            let id = e.insert(name, parent)?;
            e.node(id)?.set(Widget::KEY, widget)?;
            e.select(Some(id));
            Ok(id)
        })
    }
    pub(super) fn unused_name(&self, title: &str) -> String {
        let scene = self.history.scene();
        let names: HashSet<_> = scene.nodes().map(|(_, n)| n.name.as_str()).collect();
        std::iter::once(title.to_owned())
            .chain((2..).map(|n| format!("{title} {n}")))
            .find(|name| !names.contains(name.as_str()))
            .expect("a scene has fewer nodes than numbers")
    }
    pub fn hud(&self) -> Option<Hud> {
        if let Some(frame) = self.rig.frame() {
            Some(Hud {
                safe: frame.safe_area(),
                scale: frame.scale(),
            })
        } else {
            Hud::new(self.rig.size, Insets::default(), 1.)
        }
    }
    /// Called after viewport commands so this tick sees the final screen
    /// preset and the replacement scene (including Undo and Play).
    pub fn prepare_hud(&mut self, reset: bool) {
        if reset {
            self.cancel_hud_drag();
        }
        if self.player().ui().is_empty() {
            return;
        }
        let hud = self.hud();
        let playing = self.state == Playback::Playing;
        let player = self.live.as_mut().unwrap_or(&mut self.editing);
        if playing {
            let _ = player.begin_ui(hud, reset);
        } else {
            let mut tree = player.ui_mut();
            if reset {
                tree.cancel_all();
            }
            if let Some(hud) = hud {
                if tree.layout(hud).is_err() {
                    tree.suspend();
                }
            } else {
                tree.suspend();
            }
        }
    }
    pub fn selected_hud_rect(&self) -> Option<Rect> {
        let id = self.selected()?.0;
        self.player()
            .ui()
            .views()
            .find(|v| v.id == id)
            .map(|v| v.visible_rect)
    }
    pub(super) fn cancel_hud_drag(&mut self) {
        if let Some(d) = self.hud_drag.take() {
            let _ = self.editing.ui_mut().set_geometry(d.id.0, d.offset, d.size);
        }
    }
    fn move_hud(&mut self, d: HudDrag, event: PointerEvent) -> Result<()> {
        if event.id != d.pointer {
            return Ok(());
        }
        if event.phase == Contact::Cancel
            || !event.position.is_finite()
            || self.hud() != Some(d.hud)
        {
            self.cancel_hud_drag();
            return Ok(());
        }
        let mut delta = (event.position - d.start) / d.hud.scale;
        if self.snap {
            delta = (delta / 4.).round() * 4.;
        }
        let (offset, size) = if let Some(pivot) = d.resize {
            let change = delta.max(Vec2::splat(8.) - d.rect.size() / d.hud.scale);
            (d.offset + change * pivot, d.size + change)
        } else {
            (d.offset + delta, d.size)
        };
        let preview = self.editing.ui_mut().set_geometry(d.id.0, offset, size);
        if let Err(err) = preview {
            self.cancel_hud_drag();
            return Err(err.into());
        }
        if event.phase != Contact::Up {
            return Ok(());
        }
        self.cancel_hud_drag();
        if offset == d.offset && size == d.size {
            return Ok(());
        }
        self.edit(
            if d.resize.is_some() {
                "Resize HUD"
            } else {
                "Move HUD"
            },
            |edit| {
                let node = edit.node(d.id)?;
                if let Some(mut widget) = node.read::<Widget>(Widget::KEY)? {
                    widget.offset = offset;
                    widget.size = size;
                    node.set(Widget::KEY, widget)?;
                }
                Ok(())
            },
        )?;
        self.prepare_hud(false);
        Ok(())
    }
    pub(crate) fn hud_pointer(&mut self, event: PointerEvent) -> Result<bool> {
        if self.state == Playback::Playing
            && let Some(live) = self.live.as_mut()
        {
            return Ok(live.ui_mut().pointer(event));
        }
        if let Some(d) = self.hud_drag {
            self.move_hud(d, event)?;
            return Ok(true);
        }
        if event.phase != Contact::Down
            || matches!(self.tool, Tool::Pan | Tool::Orbit)
            || self.drag.is_some()
            || !event.position.is_finite()
        {
            return Ok(false);
        }
        let Some(hud) = self.hud() else {
            return Ok(false);
        };
        let handle = self
            .selected_hud_rect()
            .filter(|r| event.position.distance(r.max) <= 10.);
        let hit = if handle.is_some() {
            self.selected()
        } else {
            self.player()
                .ui()
                .views()
                .rev()
                .find(|v| {
                    event.position.cmpge(v.visible_rect.min).all()
                        && event.position.cmplt(v.visible_rect.max).all()
                })
                .map(|v| NodeId(v.id))
        };
        let Some(id) = hit else { return Ok(false) };
        self.select(Some(id))?;
        if self.state == Playback::Editing {
            let tree = self.editing.ui();
            if let Some(v) = tree.views().find(|v| v.id == id.0) {
                self.hud_drag = Some(HudDrag {
                    id,
                    pointer: event.id,
                    start: event.position,
                    hud,
                    rect: v.rect,
                    offset: v.widget.offset,
                    size: v.widget.size,
                    resize: handle.and_then(|_| tree.resize_pivot(id.0)),
                });
            }
        }
        Ok(true)
    }
}
