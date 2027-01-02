use super::*;
pub(super) fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}
pub(super) fn rgb(s: &str) -> Option<[u8; 3]> {
    let raw = s.trim().strip_prefix('#').unwrap_or(s.trim());
    if raw.len() != 6 || !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let [_, r, g, b] = u32::from_str_radix(raw, 16).ok()?.to_be_bytes();
    Some([r, g, b])
}
pub(super) type Triple = [State<String>; 3];
fn number(v: f32) -> String {
    if v == 0. {
        String::from("0")
    } else {
        v.to_string()
    }
}
fn vector(values: Vec3) -> Triple {
    values.to_array().map(|n| state(|| number(n)))
}
fn triple(label: &str, field: Triple) -> Result<Vec3> {
    let get = |i: usize| -> Result<f32> {
        let axis = ["X", "Y", "Z"][i];
        let v: f32 = field[i]
            .get()
            .trim()
            .parse()
            .with_context(|| format!("{label} {axis} needs a number"))?;
        ensure!(v.is_finite(), "{label} {axis} must be finite");
        Ok(v)
    };
    Ok(Vec3::new(get(0)?, get(1)?, get(2)?))
}
fn set_vector(fields: Triple, values: Vec3) {
    for (field, v) in fields.into_iter().zip(values.to_array()) {
        field.set_if_changed(number(v));
    }
}
use rnkit_game::scene::{AssetId, SoundBus, SoundSource};

#[derive(Clone, Copy)]
pub(super) struct SoundForm {
    pub listener: State<bool>,
    pub clip: State<String>,
    pub bus: State<SoundBus>,
    pub gain: State<String>,
    pub priority: State<String>,
    pub looping: State<bool>,
    pub spatial: State<bool>,
    pub near: State<String>,
    pub far: State<String>,
}
impl SoundForm {
    fn new(p: Option<&Inspector>) -> Self {
        let s = p.and_then(|v| v.sound.as_ref());
        let v = s.map(|s| s.settings).unwrap_or_default();
        Self {
            listener: state(|| p.is_some_and(|v| v.listener)),
            clip: state(|| s.map(|s| s.clip.id.to_string()).unwrap_or_default()),
            bus: state(|| v.bus),
            gain: state(|| number(v.gain)),
            priority: state(|| v.priority.to_string()),
            looping: state(|| v.looping),
            spatial: state(|| v.spatial),
            near: state(|| number(v.near)),
            far: state(|| number(v.far)),
        }
    }
    fn reset(self, p: Option<&Inspector>) {
        let s = p.and_then(|v| v.sound.as_ref());
        let v = s.map(|s| s.settings).unwrap_or_default();
        self.listener.set_if_changed(p.is_some_and(|v| v.listener));
        self.clip
            .set_if_changed(s.map(|s| s.clip.id.to_string()).unwrap_or_default());
        self.bus.set_if_changed(v.bus);
        self.gain.set_if_changed(number(v.gain));
        self.priority.set_if_changed(v.priority.to_string());
        self.looping.set_if_changed(v.looping);
        self.spatial.set_if_changed(v.spatial);
        self.near.set_if_changed(number(v.near));
        self.far.set_if_changed(number(v.far));
    }
    fn read(self) -> Result<Option<SoundSource>> {
        let value = self.clip.get();
        if value.trim().is_empty() {
            return Ok(None);
        }
        let mut s = SoundSource::new(AssetId::new(value.trim()).context("Invalid audio asset ID")?);
        s.settings.bus = self.bus.get();
        s.settings.gain = self
            .gain
            .get()
            .trim()
            .parse()
            .context("Enter gain from 0 to 4")?;
        s.settings.priority = self
            .priority
            .get()
            .trim()
            .parse()
            .context("Priority must be 0–255")?;
        s.settings.looping = self.looping.get();
        s.settings.spatial = self.spatial.get();
        s.settings.near = self
            .near
            .get()
            .trim()
            .parse()
            .context("Enter the near distance")?;
        s.settings.far = self
            .far
            .get()
            .trim()
            .parse()
            .context("Enter the far distance")?;
        s.validate().map_err(anyhow::Error::msg)?;
        Ok(Some(s))
    }
}
#[derive(Clone, Copy)]
pub(super) struct Form {
    pub(super) custom: Option<components::Fields>,
    pub(super) sound: SoundForm,
    pub(super) name: State<String>,
    pub(super) parent: State<String>,
    pub(super) position: Triple,
    pub(super) rotation: Triple,
    pub(super) scale: Triple,
    pub(super) linear: Triple,
    pub(super) spin: Triple,
    pub(super) color: State<String>,
    pub(super) roughness: State<String>,
    pub(super) metallic: State<String>,
}
impl Form {
    pub(super) fn new(
        p: Option<&Inspector>,
        catalog: &rnkit_game::scene::ComponentCatalog,
    ) -> Self {
        let pose = p.map(|n| n.position).unwrap_or_default();
        let v = p.and_then(|n| n.velocity).unwrap_or_default();
        let material = p.and_then(|n| n.primitive).unwrap_or_default();
        Self {
            custom: components::Fields::new(catalog, p),
            sound: SoundForm::new(p),
            name: state(|| p.map(|n| n.name.clone()).unwrap_or_default()),
            parent: state(|| {
                p.and_then(|n| n.parent)
                    .map(|i| i.0.to_string())
                    .unwrap_or_default()
            }),
            position: vector(pose),
            rotation: vector(p.map(|n| n.degrees).unwrap_or_default()),
            scale: vector(p.map(|n| n.scale).unwrap_or(Vec3::ONE)),
            linear: vector(v.linear),
            spin: vector(v.angular * (180. / std::f32::consts::PI)),
            color: state(|| hex(material.color)),
            roughness: state(|| material.roughness.to_string()),
            metallic: state(|| material.metallic.to_string()),
        }
    }
    pub(super) fn reset(self, p: Option<&Inspector>) {
        if let Some(custom) = self.custom {
            custom.reset(p);
        }
        self.sound.reset(p);
        self.name
            .set_if_changed(p.map(|n| n.name.clone()).unwrap_or_default());
        self.parent.set_if_changed(
            p.and_then(|n| n.parent)
                .map(|n| n.0.to_string())
                .unwrap_or_default(),
        );
        set_vector(self.position, p.map(|v| v.position).unwrap_or_default());
        set_vector(self.rotation, p.map(|v| v.degrees).unwrap_or_default());
        set_vector(self.scale, p.map(|v| v.scale).unwrap_or(Vec3::ONE));
        let v = p.and_then(|n| n.velocity).unwrap_or_default();
        set_vector(self.linear, v.linear);
        set_vector(self.spin, v.angular * (180. / std::f32::consts::PI));
        let m = p.and_then(|n| n.primitive).unwrap_or_default();
        self.color.set(hex(m.color));
        self.metallic.set(m.metallic.to_string());
        self.roughness.set(m.roughness.to_string());
    }
    pub(super) fn parse(self, mut p: Inspector) -> Result<Inspector> {
        let name = self.name.get();
        if name != p.name {
            p.name = name.trim().to_owned();
        }
        ensure!(!p.name.is_empty(), "Name cannot be empty");
        ensure!(
            p.name.len() <= 256 && !p.name.chars().any(char::is_control),
            "Use a name of up to 256 bytes without control characters"
        );
        let parent = self.parent.get();
        p.parent = if parent.trim().is_empty() {
            None
        } else {
            Some(NodeId(
                parent
                    .trim()
                    .strip_prefix('#')
                    .unwrap_or(parent.trim())
                    .parse()
                    .context("Enter a parent node ID or leave blank")?,
            ))
        };
        ensure!(p.parent != Some(p.id), "An object cannot be its own parent");
        p.position = triple("Position", self.position)?;
        p.degrees = triple("Rotation", self.rotation)?;
        p.scale = triple("Scale", self.scale)?;
        for (i, value) in p.scale.to_array().into_iter().enumerate() {
            ensure!(
                value.abs() >= 1e-6,
                "Scale {} cannot be zero",
                ["X", "Y", "Z"][i]
            );
        }
        let linear = triple("Velocity", self.linear)?;
        let spin = triple("Spin", self.spin)?;
        let original = p.velocity.unwrap_or_default();
        let angular = if spin == original.angular * (180. / std::f32::consts::PI) {
            original.angular
        } else {
            spin * (std::f32::consts::PI / 180.)
        };
        p.velocity = if angular == original.angular && linear == original.linear {
            p.velocity
        } else if angular == Vec3::ZERO && linear == Vec3::ZERO {
            None
        } else {
            Some(Velocity { linear, angular })
        };
        if let Some(m) = &mut p.primitive {
            m.color = rgb(&self.color.get()).context("Enter a 6-digit RGB color, e.g. #A7B7FF")?;
            m.metallic = self
                .metallic
                .get()
                .trim()
                .parse()
                .context("Metallic must be 0–255")?;
            m.roughness = self
                .roughness
                .get()
                .trim()
                .parse()
                .context("Roughness must be 0–255")?;
        }
        p.sound = self.sound.read()?;
        p.listener = self.sound.listener.get();
        Ok(p)
    }
}
