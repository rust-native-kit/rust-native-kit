//! Connect the same mixer used for offline rendering to one Firewheel node.
//! Bevy owns the graph. There is no second device or independent device clock.
use super::{Audio, Mixer, SoundBank};
use bevy::prelude::*;
use bevy_seedling::{
    firewheel::{
        StreamInfo,
        channel_config::{ChannelConfig, ChannelCount},
        node::{
            AudioNode, AudioNodeInfo, AudioNodeProcessor, ConstructProcessorContext, EmptyConfig,
            NodeError, ProcBuffers, ProcExtra, ProcInfo, ProcStreamCtx, ProcessStatus,
        },
    },
    prelude::{Connect, MainBus, RegisterNode},
};
use std::sync::{Arc, atomic::AtomicBool};

#[derive(Component, Clone)]
struct OutputNode(Audio, Arc<SoundBank>);

#[derive(Resource)]
struct OutputBank(Arc<SoundBank>, Audio);
impl Drop for OutputBank {
    fn drop(&mut self) {
        // The graph can outlive world resources during asynchronous teardown.
        // Invalidate producer handles before the last sample reference dies.
        self.1.0.close();
    }
}

#[derive(Resource, Default)]
struct HostOutput {
    pause: Option<Arc<AtomicBool>>,
}

/// Expose device settings before the scene is installed. Leave the graph
/// and hardware untouched until a non-empty bank is registered. Cargo
/// feature unification alone must never open a device for another scene.
pub fn prepare_host(app: &mut App) {
    use bevy_seedling::platform::{AudioStreamConfig, cpal::CpalConfig};
    app.init_resource::<super::DevicePolicy>()
        .init_resource::<super::DeviceStatus>()
        .init_resource::<AudioStreamConfig<CpalConfig>>()
        .init_resource::<HostOutput>();
}

/// Connect the native view's independent lifecycle to this host.
pub fn prepare_view(app: &mut App, pause: Arc<AtomicBool>) {
    prepare_host(app);
    app.world_mut().resource_mut::<HostOutput>().pause = Some(pause);
}

impl AudioNode for OutputNode {
    type Configuration = EmptyConfig;
    fn info(&self, _: &Self::Configuration) -> Result<AudioNodeInfo, NodeError> {
        Ok(AudioNodeInfo::new()
            .debug_name("RNKit mixer")
            .channel_config(ChannelConfig::new(ChannelCount::ZERO, ChannelCount::STEREO)))
    }
    fn construct_processor(
        &self,
        _: &Self::Configuration,
        cx: ConstructProcessorContext,
    ) -> Result<impl AudioNodeProcessor, NodeError> {
        Ok(Processor {
            mixer: Mixer::new(self.0.0.clone(), self.1.clone()),
            rate: cx.stream_info.sample_rate.get(),
        })
    }
}
struct Processor {
    mixer: Mixer,
    rate: u32,
}
impl AudioNodeProcessor for Processor {
    fn new_stream(&mut self, stream: &StreamInfo, _: &mut ProcStreamCtx) {
        self.rate = stream.sample_rate.get();
    }
    fn process(
        &mut self,
        _: &ProcInfo,
        ProcBuffers { outputs, .. }: ProcBuffers,
        _: &mut ProcExtra,
    ) -> ProcessStatus {
        let [left, right] = outputs else {
            return ProcessStatus::ClearAllOutputs;
        };
        self.mixer.mix(self.rate, left, right);
        ProcessStatus::OutputsModified
    }
}
/// Register a single bank before startup. RNKit prepares both the standalone
/// host and embedded views. A custom host may register GameAudioPlugin.
pub fn install(app: &mut App, bank: SoundBank, voices: usize) -> std::io::Result<Audio> {
    if app.world().contains_resource::<Audio>() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "audio mixer already installed",
        ));
    }
    if bank.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "register at least one clip or stream before installing game audio",
        ));
    }
    // Delay the graph, worker and physical output until the scene opts in.
    if app.world().contains_resource::<HostOutput>()
        && !app.is_plugin_added::<bevy_seedling::SeedlingCorePlugin>()
    {
        app.add_plugins(super::GameAudioPlugin);
    }
    if !app.is_plugin_added::<bevy_seedling::SeedlingCorePlugin>() {
        return Err(std::io::Error::other(
            "install GameAudioPlugin or SeedlingPlugins before adding the mixer",
        ));
    }
    let bank = Arc::new(bank);
    let mut state = super::Shared::new(&bank, voices.clamp(1, 256));
    state.managed_by_world = true;
    state.host_pause = app
        .world()
        .get_resource::<HostOutput>()
        .and_then(|v| v.pause.clone());
    let audio = Audio(Arc::new(state));
    app.register_simple_node::<OutputNode>()
        .insert_resource(OutputBank(bank, audio.clone()))
        .insert_resource(audio.clone())
        .add_systems(Startup, attach);
    Ok(audio)
}
fn attach(mut commands: Commands, audio: Res<Audio>, bank: Res<OutputBank>) {
    commands
        .spawn(OutputNode(audio.clone(), bank.0.clone()))
        .connect(MainBus);
}
