//! Desktop and mobile device lifecycle. A failure to acquire sound output
//! is recoverable. The game remains responsive and can explicitly retry.
use super::Audio;
use bevy::{ecs::system::NonSendMut, prelude::*};
use bevy_seedling::firewheel::cpal::cpal::ErrorKind;
use bevy_seedling::{
    SeedlingCorePlugin, SeedlingSystems,
    context::{AudioContext, PreStreamRestartEvent, SampleRate, StreamRestartEvent},
    platform::{
        AudioStreamConfig, RestartAudioStream,
        cpal::{CpalConfig, CpalStream, IoStreamError},
        initialize_stream,
    },
    prelude::SeedlingStartupSystems,
};
use std::{
    num::NonZeroU32,
    time::{Duration, Instant},
};

pub struct GameAudioPlugin;
/// Public policy separate from the physical output configuration.
#[derive(Resource, Clone, Copy, Debug)]
pub struct DevicePolicy {
    pub enabled: bool,
    /// None requests manual recovery with RestartAudioStream. Avoid retrying every frame.
    pub retry: Option<Duration>,
}
impl Default for DevicePolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            retry: Some(Duration::from_secs(4)),
        }
    }
}
#[derive(Default, Resource, Debug)]
pub struct DeviceStatus {
    pub running: bool,
    pub sample_rate: u32,
    pub max_block_frames: u32,
    pub starts: u32,
    pub failures: u32,
    pub xruns: u64,
    pub last_error: Option<String>,
}
#[derive(Default)]
struct Device {
    stream: Option<CpalStream>,
    next: Option<Instant>,
}
impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(SeedlingCorePlugin)
            .init_resource::<DevicePolicy>()
            .init_resource::<AudioStreamConfig<CpalConfig>>()
            .init_resource::<DeviceStatus>()
            .init_non_send::<Device>()
            .add_observer(restart)
            .add_systems(
                PostStartup,
                start.in_set(SeedlingStartupSystems::StreamInitialization),
            )
            .add_systems(Last, poll.in_set(SeedlingSystems::PollStream));
    }
}
fn restart(_: On<RestartAudioStream>, mut policy: ResMut<DevicePolicy>) {
    policy.set_changed();
}

impl Device {
    fn begin(
        &mut self,
        context: &mut AudioContext,
        config: &CpalConfig,
        policy: &DevicePolicy,
        status: &mut DeviceStatus,
    ) {
        self.next = None;
        status.running = false;
        status.sample_rate = 0;
        status.max_block_frames = 0;
        if !policy.enabled {
            return;
        }
        let cfg = config.clone();
        match context.with(move |c| CpalStream::new(c, cfg).map_err(|e| e.to_string())) {
            Ok(stream) => {
                status.running = true;
                status.last_error = None;
                status.starts = status.starts.saturating_add(1);
                status.sample_rate = stream.info().sample_rate.get();
                status.max_block_frames = stream.info().max_block_frames.get();
                self.stream = Some(stream);
            }
            Err(message) => {
                if status.last_error.as_ref() != Some(&message) {
                    eprintln!("Audio device unavailable ({message})");
                }
                status.last_error = Some(message);
                status.failures = status.failures.saturating_add(1);
                self.next = policy
                    .retry
                    .and_then(|d| Instant::now().checked_add(d.max(Duration::from_millis(500))));
            }
        }
    }
}
fn availability(control: Option<Res<Audio>>, status: &DeviceStatus) {
    if let Some(audio) = control {
        audio
            .0
            .online
            .store(status.running, std::sync::atomic::Ordering::Release);
    }
}
fn start(
    mut device: NonSendMut<Device>,
    mut context: ResMut<AudioContext>,
    config: Res<AudioStreamConfig<CpalConfig>>,
    policy: Res<DevicePolicy>,
    mut status: ResMut<DeviceStatus>,
    audio: Option<Res<Audio>>,
    commands: Commands,
) {
    device.begin(&mut context, &config.0, &policy, &mut status);
    availability(audio, &status);
    // Seedling sample loaders also need a nominal rate without a physical sink.
    let rate = NonZeroU32::new(status.sample_rate).unwrap_or(NonZeroU32::new(48000).unwrap());
    initialize_stream(SampleRate::new(rate), commands);
}

#[derive(bevy::ecs::system::SystemParam)]
struct Monitor<'w> {
    stream: NonSendMut<'w, Device>,
    status: ResMut<'w, DeviceStatus>,
    policy: Res<'w, DevicePolicy>,
    config: Res<'w, AudioStreamConfig<CpalConfig>>,
    rate: Res<'w, SampleRate>,
    audio: Option<Res<'w, Audio>>,
}
fn poll(
    mut m: Monitor,
    mut context: ResMut<AudioContext>,
    mut commands: Commands,
    mut first: Local<bool>,
) {
    let mut lost = false;
    if let Some(stream) = m.stream.stream.as_mut() {
        for e in stream.poll_status() {
            let IoStreamError::Output(error) = e else {
                continue;
            };
            match error.kind() {
                ErrorKind::Xrun => {
                    m.status.xruns = m.status.xruns.saturating_add(1);
                }
                ErrorKind::DeviceChanged => {}
                ErrorKind::StreamInvalidated
                | ErrorKind::DeviceNotAvailable
                | ErrorKind::DeviceBusy
                | ErrorKind::HostUnavailable => {
                    lost = true;
                }
                _ => m.status.last_error = Some(error.to_string()),
            }
        }
        lost |= !stream.output_stream_ok();
    }
    let changed = *first && (m.config.is_changed() || m.policy.is_changed());
    *first = true;
    let retry = m.stream.next.is_some_and(|n| Instant::now() >= n);
    if !lost && !changed && !retry {
        return;
    }
    commands.trigger(PreStreamRestartEvent);
    let previous_rate = m.rate.get();
    m.stream.stream.take();
    m.stream
        .begin(&mut context, &m.config.0, &m.policy, &mut m.status);
    availability(m.audio, &m.status);
    if let Some(current_rate) = NonZeroU32::new(m.status.sample_rate) {
        m.rate.set(current_rate);
        commands.trigger(StreamRestartEvent {
            previous_rate,
            current_rate,
        });
    }
}
