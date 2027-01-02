//! glTF indices are stable on disk. The inspector exposes the author's
//! names, duration, and only the clips with targets in the current scene.
use super::*;
use rnkit_game::scene::ModelInfo;

fn title(info: &ModelInfo, field: &str, index: usize) -> String {
    let (prefix, name) = if field == "scene" {
        (
            "Scene",
            info.scenes.get(index).and_then(|s| s.name.as_deref()),
        )
    } else {
        (
            "Clip",
            info.clips.get(index).and_then(|s| s.name.as_deref()),
        )
    };
    let label = name
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| {
            n.chars()
                .filter(|c| !c.is_control())
                .take(80)
                .collect::<String>()
        })
        .unwrap_or_else(|| prefix.to_owned());
    if field == "clip"
        && let Some(clip) = info.clips.get(index)
    {
        return format!("{label}   ·   {:.2} s   #{index}", clip.duration);
    }
    format!("{label}   #{index}")
}

impl Panel {
    fn model_input(self, p: &Inspector, field: &str) -> Option<Input> {
        let (index, spec) = p
            .catalog()?
            .get(Model3D::KEY)?
            .fields
            .iter()
            .enumerate()
            .find(|(_, spec)| spec.key == field)?;
        Some(Input {
            panel: self,
            index,
            spec: spec.clone(),
            key: (Model3D::KEY.to_owned(), field.to_owned()),
            before: p.field_text(Model3D::KEY, field)?,
            value: self.fields.inputs.with(|v| v[index]),
        })
    }

    fn scene_index(self, p: &Inspector) -> Option<u16> {
        self.model_input(p, "scene")?.value.with(|v| v.parse().ok())
    }

    pub(super) fn has_animation(self, p: &Inspector) -> bool {
        self.scene_index(p)
            .zip(p.model_info())
            .is_some_and(|(i, info)| info.first_clip(i).is_some())
    }

    pub(super) fn model_choices(
        self,
        p: &Inspector,
        field: &str,
        mut add: impl FnMut(usize, String, String) -> bool,
    ) {
        let Some(info) = p.model_info() else {
            return;
        };
        if field == "scene" {
            for (index, scene) in info.scenes.iter().enumerate() {
                if scene.bounds.is_some() && add(0, title(info, field, index), index.to_string()) {
                    break;
                }
            }
        } else if let Some(scene) = self.scene_index(p) {
            for (index, clip) in info.clips.iter().enumerate() {
                if clip.scenes.contains(&scene)
                    && add(0, title(info, field, index), index.to_string())
                {
                    break;
                }
            }
        }
    }

    pub(super) fn model_caption(self, field: &str, raw: &str) -> String {
        self.ui.snapshot.with(|s| {
            let Some(p) = &s.form else {
                return String::new();
            };
            let Some(info) = p.model_info() else {
                return format!("#{raw}   ·   Check GLB");
            };
            if field == "clip" && !self.has_animation(p) {
                return "No animation".to_owned();
            }
            let Ok(index) = raw.parse() else {
                return "Choose…".to_owned();
            };
            title(info, field, index)
        })
    }

    /// Update dependent fields in the same sparse draft, never while
    /// holding a read borrow of UI state. Apply still creates one undo step.
    pub(super) fn model_pick(self, input: &Input, value: &str) {
        let Some(p) = self.ui.snapshot.with(|s| s.form.clone()) else {
            return;
        };
        let Some(info) = p.model_info() else { return };
        let Some(clip) = self.model_input(&p, "clip") else {
            return;
        };
        let Some(mode) = self.model_input(&p, "playback") else {
            return;
        };
        if input.key.1 == "scene" {
            let Ok(scene) = value.parse::<u16>() else {
                return;
            };
            let valid = clip
                .value
                .with(|s| s.parse::<usize>().ok())
                .and_then(|i| info.clips.get(i))
                .is_some_and(|c| c.scenes.contains(&scene));
            if !valid {
                if let Some(index) = info.first_clip(scene) {
                    clip.change(index.to_string());
                } else {
                    clip.change("0".into());
                    mode.change("still".into());
                }
            }
        } else if input.key.1 == "clip" && mode.value.with(|s| s == "still") {
            mode.change("loop".into());
            self.ui
                .report("Playback set to Loop. Choose Still for the rest pose.".into());
        }
    }
}
