//! Backend artifacts for inspection and packaging. Source export does not
//! replace the platform's own driver or offline pipeline compiler.
use super::{Kind, Program, Result, ShaderError};
use naga::{
    ResourceBinding,
    back::{hlsl, msl, spv, wgsl},
};
use std::collections::BTreeMap;
pub struct SourceExport {
    pub source: String,
    /// Original entry point -> backend entry point (reserved names may change).
    pub names: BTreeMap<String, String>,
}
fn issue(e: impl std::fmt::Debug) -> ShaderError {
    ShaderError(format!("{e:?}"))
}
impl Program {
    pub fn wgsl(&self) -> Result<String> {
        wgsl::write_string(&self.module, &self.info, wgsl::WriterFlags::empty()).map_err(issue)
    }
    pub fn spirv(&self) -> Result<Vec<u8>> {
        let mut options = spv::Options {
            fake_missing_bindings: false,
            ..Default::default()
        };
        for b in &self.interface.bindings {
            let key = ResourceBinding {
                group: b.group,
                binding: b.binding,
            };
            options.binding_map.insert(
                key,
                spv::BindingInfo {
                    descriptor_set: b.group,
                    binding: b.binding,
                    binding_array_size: None,
                },
            );
        }
        let words = spv::write_vec(&self.module, &self.info, &options, None).map_err(issue)?;
        Ok(words.into_iter().flat_map(u32::to_le_bytes).collect())
    }

    pub fn metal(&self) -> Result<SourceExport> {
        let mut options = msl::Options {
            lang_version: (2, 3),
            fake_missing_bindings: false,
            ..Default::default()
        };
        for ep in &self.interface.entries {
            let mut resources = msl::EntryPointResources {
                sizes_buffer: Some(30),
                ..Default::default()
            };
            for &(group, binding) in &ep.resources {
                let b = self.interface.binding(group, binding).unwrap();
                let slot = b.metal_slot;
                let mut target = msl::BindTarget::default();
                match &b.kind {
                    Kind::Uniform | Kind::Storage { .. } => {
                        if slot >= 30 {
                            return Err(ShaderError(
                                "Metal buffer slot 30 is reserved for sizes".into(),
                            ));
                        }
                        target.buffer = Some(slot);
                        target.mutable = matches!(b.kind, Kind::Storage { writable: true });
                    }
                    Kind::Sampler { .. } => {
                        if slot >= 16 {
                            return Err(ShaderError("Metal sampler count exceeds 16".into()));
                        }
                        target.sampler = Some(msl::BindSamplerTarget::Resource(slot));
                    }
                    Kind::Texture { .. } => target.texture = Some(slot),
                }
                resources
                    .resources
                    .insert(ResourceBinding { group, binding }, target);
            }
            options
                .per_entry_point_map
                .insert(ep.name.clone(), resources);
        }
        let (source, info) =
            msl::write_string(&self.module, &self.info, &options, &Default::default())
                .map_err(issue)?;
        self.export(source, info.entry_point_names)
    }

    /// The original WGSL group maps to the HLSL register space. Naga uses
    /// sampler heaps, with group-specific index buffers at t0 in spaces 128+.
    pub fn hlsl(&self) -> Result<SourceExport> {
        let mut options = hlsl::Options {
            shader_model: hlsl::ShaderModel::V6_0,
            fake_missing_bindings: false,
            ..Default::default()
        };
        for b in &self.interface.bindings {
            let group = b.group;
            if group >= 128 {
                return Err(ShaderError("HLSL register space out of range".into()));
            }
            let key = ResourceBinding {
                group,
                binding: b.binding,
            };
            let target = hlsl::BindTarget {
                space: group as u8,
                register: b.binding,
                binding_array_size: None,
                dynamic_storage_buffer_offsets_index: None,
                restrict_indexing: true,
            };
            if matches!(b.kind, Kind::Sampler { .. }) {
                options.sampler_buffer_binding_map.insert(
                    hlsl::SamplerIndexBufferKey { group },
                    hlsl::BindTarget {
                        space: 128 + group as u8,
                        register: 0,
                        ..target
                    },
                );
            }
            options.binding_map.insert(key, target);
        }
        let mut source = String::new();
        let pipe = hlsl::PipelineOptions::default();
        let info = hlsl::Writer::new(&mut source, &options, &pipe)
            .write(&self.module, &self.info, None)
            .map_err(issue)?;
        self.export(source, info.entry_point_names)
    }

    fn export<E: std::fmt::Debug>(
        &self,
        source: String,
        identifiers: Vec<std::result::Result<String, E>>,
    ) -> Result<SourceExport> {
        if identifiers.len() != self.interface.entries.len() {
            return Err(ShaderError("backend omitted a stage".into()));
        }
        let mut names = BTreeMap::new();
        for (ep, name) in self.interface.entries.iter().zip(identifiers) {
            names.insert(ep.name.clone(), name.map_err(issue)?);
        }
        Ok(SourceExport { source, names })
    }
}
