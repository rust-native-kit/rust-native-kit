//! RNKit game development API. Game rules also work without a renderer.
#![forbid(unsafe_code)]
pub use bevy;
use bevy::prelude::*;
pub use rnkit_game_ai as ai;
pub use rnkit_game_animation as animation;
pub use rnkit_game_assets as assets;
pub use rnkit_game_inspect as inspect;
pub use rnkit_game_inspect::{InputReport, InputScript};
pub use rnkit_game_navigation as navigation;
#[cfg(feature = "net")]
pub use rnkit_game_net as net;
#[cfg(feature = "net-online")]
pub use rnkit_game_online as online;
pub use rnkit_game_save as save;
/// Dialogue, items, quests and languages. [`Book`](story::Book) holds what
/// was written, and [`TalkBox`](story::TalkBox) shows a conversation.
pub mod story {
    pub use crate::bag_view::{BagEvent, BagView};
    pub use crate::book::Book;
    pub use crate::talk_box::TalkBox;
    pub use rnkit_game_story::*;
}
/// Dungeons and caves from a seed, and dice that can be saved.
pub mod generate {
    pub use crate::lay::lay_plan;
    pub use rnkit_game_generate::*;
}
mod bag_view;
mod book;
mod lay;
mod talk_box;
pub mod ui {
    #[cfg(feature = "2d")]
    pub use crate::hud_paint::draw_hud;
    pub use rnkit_game_ui::*;
}
#[cfg(feature = "2d")]
mod hud_paint;
pub use rnkit_particles as particles;
pub use rnkit_render as render;
#[cfg(feature = "shader")]
pub use rnkit_shader as shader;
use std::time::Duration;
#[cfg(all(feature = "window", any(feature = "2d", feature = "3d")))]
pub mod streaming;
#[cfg(all(feature = "native", target_os = "android"))]
pub use rnkit_game_android as android;
#[cfg(all(feature = "native", any(target_os = "ios", target_os = "macos")))]
pub use rnkit_game_apple as apple;
pub use rnkit_game_core::{
    DT, Frames, Game, GameTick, HZ, Input, MAX_STEPS, Session, Simulation, TickRate, TickStage,
    TickTime, TickWorld, combat,
};
#[cfg(feature = "window")]
pub use rnkit_game_host as host;
pub use rnkit_game_input as input;
pub use rnkit_game_scene as level;
#[cfg(all(feature = "native", windows))]
pub use rnkit_game_windows as windows;
pub use rnkit_gpu::{self as gpu, FrameControl, FrameStats, RenderMode, viewport};
#[cfg(feature = "2d")]
pub use rnkit_render2d as sprites;
#[cfg(feature = "3d")]
pub use rnkit_render3d as model;
#[cfg(feature = "native")]
pub mod native;
#[cfg(all(test, any(feature = "2d", feature = "3d")))]
mod shader_lifetime;
#[cfg(feature = "audio")]
pub use rnkit_game_audio as audio;
pub use rnkit_physics2d as physics2d;
pub use rnkit_physics3d as physics3d;

/// Install from GameScene::install_simulation for the same tick as game
/// logic. An independent Bevy app without an RNKit clock uses FixedUpdate.
/// Keep the bodies for the two dimensions on separate entities.
#[derive(Default)]
pub struct PhysicsPlugin;
#[cfg(all(feature = "window", any(feature = "physics2d", feature = "physics3d")))]
fn physics_active(controls: Option<Res<host::Controls>>) -> bool {
    controls.is_none_or(|c| !c.paused && !c.suspended && !c.remote)
}
impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        let managed = app
            .world()
            .contains_resource::<rnkit_game_core::schedule::TickRequest>();
        #[cfg(any(feature = "physics2d", feature = "physics3d"))]
        let delta = app
            .world()
            .get_resource::<TickTime>()
            .map_or(DT, TickTime::delta);
        if !managed {
            app.insert_resource(Time::<Fixed>::from_hz(HZ as f64));
            if let Some(mut clock) = app.world_mut().get_resource_mut::<Time<Virtual>>() {
                let limit = Duration::from_secs_f64(MAX_STEPS as f64 / HZ as f64);
                if clock.max_delta() > limit {
                    clock.set_max_delta(limit);
                }
            }
        }
        #[cfg(feature = "physics2d")]
        {
            use physics2d::prelude::*;
            app.insert_resource(TimestepMode::Fixed {
                dt: delta,
                substeps: 1,
            });
            let physics = RapierPhysicsPlugin::<NoUserData>::default();
            if managed {
                app.add_plugins(physics.in_schedule(GameTick))
                    .configure_sets(
                        GameTick,
                        (
                            PhysicsSet::SyncBackend,
                            PhysicsSet::StepSimulation,
                            PhysicsSet::Writeback,
                        )
                            .in_set(TickStage::Physics2d),
                    );
            } else {
                app.add_plugins(physics.in_fixed_schedule());
                #[cfg(feature = "window")]
                app.configure_sets(
                    FixedUpdate,
                    PhysicsSet::StepSimulation.run_if(physics_active),
                );
            }
        }
        #[cfg(feature = "physics3d")]
        {
            use physics3d::prelude::*;
            app.insert_resource(TimestepMode::Fixed {
                dt: delta,
                substeps: 1,
            });
            let physics = RapierPhysicsPlugin::<NoUserData>::default();
            if managed {
                app.add_plugins(physics.in_schedule(GameTick))
                    .configure_sets(
                        GameTick,
                        (
                            PhysicsSet::SyncBackend,
                            PhysicsSet::StepSimulation,
                            PhysicsSet::Writeback,
                        )
                            .in_set(TickStage::Physics3d),
                    );
            } else {
                app.add_plugins(physics.in_fixed_schedule());
                #[cfg(feature = "window")]
                app.configure_sets(
                    FixedUpdate,
                    PhysicsSet::StepSimulation.run_if(physics_active),
                );
            }
        }
    }
}

#[cfg(feature = "window")]
mod controls;
#[cfg(feature = "window")]
pub use controls::{ActionMap, Button};
#[cfg(all(feature = "window", any(feature = "2d", feature = "3d")))]
mod measure;
#[cfg(all(feature = "window", any(feature = "2d", feature = "3d")))]
pub use measure::{Capture, LiveProfiler, ProfileReady};
#[cfg(all(feature = "window", feature = "2d", feature = "3d"))]
mod resolution;
#[cfg(all(feature = "window", feature = "2d", feature = "3d"))]
pub use resolution::{RenderScale, ResolutionPlugin};
mod bridge;
#[cfg(feature = "window")]
pub mod checkpoint;
#[cfg(all(feature = "window", any(feature = "2d", feature = "3d")))]
mod cover;
#[cfg(all(feature = "window", any(feature = "2d", feature = "3d")))]
pub use cover::cover_until_ready;
mod curtain;
#[cfg(any(
    test,
    all(
        feature = "native",
        any(feature = "2d", feature = "3d"),
        any(target_os = "macos", target_os = "ios", target_os = "android", windows)
    )
))]
mod demand;
mod instantiate;
mod later;
mod levels;
pub use later::Later;
mod playback;
pub mod scene;
mod scene_frame;
mod scene_lens;
#[cfg(all(feature = "3d", feature = "window"))]
mod scene_render;
mod scene_sound;
mod testing;
#[cfg(all(feature = "window", feature = "2d"))]
pub use scene::overlay_camera;
pub use scene::{
    CanvasSamples, DeliveryError, FrameTime, GameContext, GameHandle, GameScene, QueueStats,
    RecordingStatus, SceneRunner,
};
pub use testing::{SceneTest, SceneTestError};
#[cfg(all(
    feature = "native",
    any(target_os = "macos", target_os = "ios", target_os = "android", windows)
))]
mod view;
#[cfg(all(
    feature = "native",
    any(target_os = "macos", target_os = "ios", target_os = "android", windows)
))]
pub use view::{GameView, game_view, try_game_view};

/// Gameplay names that are safe to import alongside rust_native::prelude.
pub mod prelude {
    // Bevy's derive macros resolve this module name when the application
    // imports Bevy through the RNKit facade instead of a direct dependency.
    #[cfg(feature = "window")]
    pub use crate::ActionMap;
    pub use crate::ai::{Agent, Behavior, Tactics};
    pub use crate::animation::{Animator, Sequence};
    pub use crate::assets::{Region, Texture};
    #[cfg(feature = "audio")]
    pub use crate::audio::Occlusion;
    pub use crate::input::{Action, Actions, Contact, PointerBuffer, PointerEvent, PointerStats};
    pub use crate::navigation::{
        FlowField, GridError, NavGrid, Pathfinder, PatrolRoute, RouteFollower, RoutePoint,
        TravelMode, TravelPlane,
    };
    pub use crate::particles::{Effect, EffectPlayer, Particle, ParticleSample, Particles, Spread};
    pub use crate::render::{Follow2d, GraphicsTier, Lens2d, OrbitCamera};
    pub use crate::save::{SaveData, SaveWriter, Slot};
    pub use crate::scene::{
        Ambient2D, AnimationEvent, AnimatorGraph, AnimatorState, AnimatorTransition, Body,
        BodyKind, BodyShape, BodySpace, Brain, BrainEvent, ChangeStyle, Character,
        CharacterControl, CharacterMode, CharacterState, Collider, ColliderGeometry, Collision,
        CollisionMesh, ComponentCatalog, ComponentRegistry, ContactPoint, Curtain, Decal3D,
        DrawDistance, Ease, Environment, ExitTrigger, Joint, JointKind, LevelExit, Levels, Light2D,
        Light3D, LightKind, LinkKind, LocalTransform, Model3D, ModelAsset, ModelBounds, ModelClip,
        ModelInfo, ModelPlayback, ModelScene, NavigationLink, NodeId, Patrol, PatrolDrive,
        PatrolIntent, Picture, Prefab, Reach, ReachKind, ReverbZone, Scatter3D, SceneBody,
        SceneBodyStats, SceneCamera, SceneChange, SceneCharacter, SceneCollisions, SceneDocument,
        SceneEmitter, SceneError, SceneFrame, SceneJoint, SceneLens, SceneModel,
        SceneParticleStats, ScenePatrol, ScenePlayer, SceneResult, SceneSprite, SceneTileMap,
        SceneTileStats, SceneTween, SceneWidget, Sculpt, SoundBus, SoundGroup, SoundListener,
        SoundSettings, SoundSource, SoundZone, Sprite2D, SpriteImage, SpritePlayback, Surface3D,
        Terrain, TerrainLayer, TileArchive, TileArchiveBuilder, TileChunk, TileGrid, TileLoadStats,
        TileMap2D, TileNavigation, TilePath, TilePathError, TilePathState, TilePathStats,
        TileProjection, TileRect, TileRoute, TileSheet, TileStream, TileStyle, TileWindow, Tween,
        TweenRepeat, Waypoint,
    };
    #[cfg(feature = "audio")]
    pub use crate::scene::{SceneSounds, SoundRay};
    #[cfg(feature = "2d")]
    pub use crate::sprites::{Clip, Draw2D};
    pub use crate::ui::{
        Arrangement, Feel, Hud, Insets, PadButton, TouchPad, UiCommand, UiDrag, UiDrop, UiEvent,
        UiEventKind, UiSource, Widget, WidgetId, WidgetKind, WidgetNode, WidgetTree, WidgetView,
    };
    pub use crate::viewport::{GameViewport, ViewFit};
    pub use crate::{
        CanvasSamples, DeliveryError, FrameControl, FrameStats, FrameTime, Game, GameContext,
        GameHandle, GameScene, Input, InputReport, InputScript, RecordingStatus, RenderMode,
        SceneRunner, SceneTest, SceneTestError, Session,
    };
    pub use crate::{GameTick, Simulation, TickRate, TickStage, TickTime, TickWorld};
    #[cfg(all(
        feature = "native",
        any(target_os = "macos", target_os = "ios", target_os = "android", windows)
    ))]
    pub use crate::{GameView, game_view, try_game_view};
    #[cfg(any(feature = "2d", feature = "3d"))]
    pub use bevy::color::Color as Ink;
    pub use bevy::ecs as bevy_ecs;
    pub use bevy::math::{Rect, Vec2, Vec3, vec2, vec3};
}
