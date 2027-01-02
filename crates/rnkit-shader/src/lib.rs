//! Use the same WGSL parser as wgpu for offline checks and live reload.
//! Validation cannot guarantee device-specific limits or driver support.
#![forbid(unsafe_code)]
use naga::{
    AddressSpace, Module, ShaderStage, TypeInner,
    valid::{Capabilities, ModuleInfo, ValidationFlags, Validator},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

pub const MAX_SOURCE: usize = 2 * 1024 * 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Vertex,
    Fragment,
    Compute,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub stage: Stage,
    pub name: String,
    pub workgroup: [u32; 3],
    pub resources: Vec<(u32, u32)>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub group: u32,
    pub binding: u32,
    pub name: String,
    pub kind: Kind,
    pub bytes: u32,
    /// Compact index in its Metal buffer, texture or sampler namespace.
    pub metal_slot: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Uniform,
    Storage {
        writable: bool,
    },
    Texture {
        class: String,
        dimension: String,
        array: bool,
    },
    Sampler {
        comparison: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Interface {
    pub entries: Vec<Entry>,
    pub bindings: Vec<Binding>,
}
impl Interface {
    pub fn entry(&self, name: &str, stage: Stage) -> Option<&Entry> {
        self.entries
            .iter()
            .find(|e| e.name == name && e.stage == stage)
    }
    pub fn binding(&self, group: u32, binding: u32) -> Option<&Binding> {
        self.bindings
            .iter()
            .find(|b| b.group == group && b.binding == binding)
    }
}
/// Conservative application policy, independent of adapter negotiation.
/// Use a more restrictive preset if a device advertises smaller limits.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub groups: u32,
    pub bindings_per_group: u32,
    pub workgroup: [u32; 3],
    pub threads: u32,
    pub uniform_bytes: u32,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            groups: 4,
            bindings_per_group: 64,
            workgroup: [256, 256, 64],
            threads: 256,
            uniform_bytes: 16384,
        }
    }
}
impl Limits {
    pub fn desktop() -> Self {
        Self {
            threads: 1024,
            workgroup: [1024, 1024, 64],
            uniform_bytes: 65536,
            ..Self::default()
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderError(pub String);
impl fmt::Display for ShaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ShaderError {}
type Result<T> = std::result::Result<T, ShaderError>;
pub struct Program {
    module: Module,
    info: ModuleInfo,
    interface: Interface,
}
impl Program {
    pub fn parse(label: &str, source: &str, limits: Limits) -> Result<Self> {
        let fail = |m: &str| ShaderError(format!("{label} ({m})"));
        if source.len() > MAX_SOURCE {
            return Err(fail("WGSL source exceeds 2 MiB"));
        }
        let module = naga::front::wgsl::parse_str(source)
            .map_err(|e| ShaderError(e.emit_to_string_with_path(source, label)))?;
        let info = Validator::new(ValidationFlags::all(), Capabilities::default())
            .validate(&module)
            .map_err(|e| ShaderError(e.emit_to_string_with_path(source, label)))?;
        if module.entry_points.is_empty() {
            return Err(fail("no shader entry points"));
        }
        if !module.overrides.is_empty() {
            return Err(fail(
                "resolve WGSL overrides before exporting a fixed variant",
            ));
        }
        let mut layout = naga::proc::Layouter::default();
        layout
            .update(module.to_ctx())
            .map_err(|e| fail(&e.to_string()))?;
        let mut by_slot = BTreeMap::new();
        for (id, v) in module.global_variables.iter() {
            let Some(loc) = v.binding else {
                continue;
            };
            let key = (loc.group, loc.binding);
            if loc.group >= limits.groups || loc.binding >= limits.bindings_per_group {
                return Err(fail(&format!(
                    "binding {}:{} exceeds the selected profile",
                    key.0, key.1
                )));
            }
            if by_slot.insert(key, id).is_some() {
                return Err(fail("duplicate binding"));
            }
        }
        let mut bindings = Vec::with_capacity(by_slot.len());
        let mut slots = [0u8; 3];
        for (&(group, binding), &id) in &by_slot {
            let g = &module.global_variables[id];
            let mut bytes = 0;
            let (kind, index) = match g.space {
                AddressSpace::Uniform => {
                    bytes = layout[g.ty].size;
                    if bytes > limits.uniform_bytes {
                        return Err(fail("uniform buffer exceeds the selected profile"));
                    }
                    (Kind::Uniform, 0)
                }
                AddressSpace::Storage { access } => {
                    bytes = layout[g.ty].size;
                    (
                        Kind::Storage {
                            writable: access.contains(naga::StorageAccess::STORE),
                        },
                        0,
                    )
                }
                AddressSpace::Handle => match &module.types[g.ty].inner {
                    TypeInner::Sampler { comparison } => (
                        Kind::Sampler {
                            comparison: *comparison,
                        },
                        2,
                    ),
                    TypeInner::Image {
                        dim,
                        arrayed,
                        class,
                    } => (
                        Kind::Texture {
                            class: format!("{class:?}"),
                            dimension: format!("{dim:?}"),
                            array: *arrayed,
                        },
                        1,
                    ),
                    _ => return Err(fail("unsupported bound resource type")),
                },
                _ => return Err(fail("unsupported resource address space")),
            };
            let metal_slot = slots[index];
            slots[index] = metal_slot
                .checked_add(1)
                .ok_or_else(|| fail("too many resources"))?;
            bindings.push(Binding {
                group,
                binding,
                kind,
                bytes,
                metal_slot,
                name: g.name.clone().unwrap_or_default(),
            });
        }
        let mut entries = vec![];
        let mut names = BTreeSet::new();
        for (index, entry) in module.entry_points.iter().enumerate() {
            let name = entry.name.clone();
            if !names.insert(name.clone()) {
                return Err(fail("duplicate entry point name"));
            }
            let stage = match entry.stage {
                ShaderStage::Vertex => Stage::Vertex,
                ShaderStage::Fragment => Stage::Fragment,
                ShaderStage::Compute => Stage::Compute,
                _ => return Err(fail("only vertex, fragment and compute stages are enabled")),
            };
            let workgroup = entry.workgroup_size;
            if stage == Stage::Compute {
                let product = workgroup
                    .iter()
                    .fold(1u64, |a, &b| a.saturating_mul(u64::from(b)));
                if product == 0
                    || product > u64::from(limits.threads)
                    || workgroup
                        .into_iter()
                        .zip(limits.workgroup)
                        .any(|(axis, limit)| axis > limit)
                {
                    return Err(fail(&format!(
                        "compute entry {name:?} exceeds workgroup limit"
                    )));
                }
            }
            let function = info.get_entry_point(index);
            let resources = by_slot
                .iter()
                .filter_map(|(&key, &handle)| (!function[handle].is_empty()).then_some(key))
                .collect();
            entries.push(Entry {
                stage,
                name,
                workgroup,
                resources,
            });
        }
        Ok(Self {
            module,
            info,
            interface: Interface { bindings, entries },
        })
    }
    pub fn interface(&self) -> &Interface {
        &self.interface
    }
    pub fn module(&self) -> &Module {
        &self.module
    }
    pub fn info(&self) -> &ModuleInfo {
        &self.info
    }
}

#[cfg(feature = "export")]
mod export;
#[cfg(feature = "export")]
pub use export::SourceExport;

#[cfg(test)]
mod tests {
    use super::*;
    const SOURCE: &str = include_str!("../examples/restore.wgsl");
    #[test]
    fn active_resources_and_uniform_layout() {
        let p = Program::parse("fixture.wgsl", SOURCE, Limits::default()).unwrap();
        let f = p.interface();
        assert!(
            f.entry("sprite_vertex", Stage::Vertex)
                .unwrap()
                .resources
                .is_empty()
        );
        assert_eq!(
            f.entry("restore", Stage::Fragment).unwrap().resources,
            [(0, 0), (1, 0), (1, 1)]
        );
        assert_eq!(f.binding(0, 0).unwrap().bytes, 32);
        assert_eq!(
            f.binding(1, 1).unwrap().kind,
            Kind::Sampler { comparison: false }
        );
        assert!(
            Program::parse(
                "x",
                SOURCE,
                Limits {
                    uniform_bytes: 16,
                    ..Limits::default()
                }
            )
            .is_err()
        );
    }
    #[test]
    fn reject_invalid_code_oversized_workgroups_and_unresolved_variants() {
        let e = Program::parse("ember.wgsl", "@fragment fn broken(", Limits::default())
            .err()
            .unwrap();
        assert!(e.to_string().contains("ember.wgsl"));
        let source = "@compute @workgroup_size(32,16) fn build_grid() {}";
        assert!(Program::parse("grid", source, Limits::default()).is_err());
        assert!(Program::parse("grid", source, Limits::desktop()).is_ok());
        assert!(
            Program::parse(
                "bad",
                "override N: u32; @compute @workgroup_size(N) fn main() {}",
                Limits::default()
            )
            .is_err()
        );
    }
    #[test]
    #[cfg(feature = "export")]
    fn backend_writers_keep_all_stages_and_real_bindings() {
        let p = Program::parse("restore.wgsl", SOURCE, Limits::default()).unwrap();
        let msl = p.metal().unwrap();
        assert_eq!(msl.names.len(), 2);
        assert!(msl.source.contains("[[texture(0)]]") && msl.source.contains("[[sampler(0)]]"));
        let hlsl = p.hlsl().unwrap();
        assert_eq!(hlsl.names.len(), 2);
        assert!(hlsl.source.contains("register("));
        let spv = p.spirv().unwrap();
        assert_eq!(&spv[..4], &0x07230203_u32.to_le_bytes());
        assert_eq!(spv.len() % 4, 0);
        let normalized = p.wgsl().unwrap();
        assert!(Program::parse("rewritten.wgsl", &normalized, Limits::default()).is_ok());
    }
}
