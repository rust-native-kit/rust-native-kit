//! What the game can read and steer. The physics is in `body/car.rs`.
use super::*;
use crate::scene::{SceneError, Vehicle};

/// Where a wheel is in this tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WheelState {
    /// Meters below its highest place.
    pub drop: f32,
    /// Radians around the axle.
    pub spin: f32,
    pub steer: f32,
    pub grounded: bool,
    /// Slides over the ground. Time for smoke and a sound.
    pub slides: bool,
}
#[derive(Component, Clone, Debug)]
pub struct SceneVehicle {
    pub(super) settings: Vehicle,
    pub(super) pending: Option<Input>,
    pub(super) wheels: [WheelState; 4],
    /// Forward speed in meters per second, negative backwards.
    pub(super) speed: f32,
    #[cfg_attr(not(feature = "physics3d"), allow(dead_code))]
    pub(super) steer: f32,
    #[cfg_attr(not(feature = "physics3d"), allow(dead_code))]
    pub(super) heading: Option<Vec3>,
}
impl SceneVehicle {
    pub fn settings(&self) -> &Vehicle {
        &self.settings
    }
    pub fn speed(&self) -> f32 {
        self.speed
    }
    pub fn wheels(&self) -> &[WheelState; 4] {
        &self.wheels
    }
}
pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Vehicle, _, _>(Vehicle::KEY, Vehicle::validate, |settings, e, _| {
            e.insert(SceneVehicle {
                settings: *settings,
                pending: None,
                wheels: Default::default(),
                speed: 0.,
                steer: 0.,
                heading: None,
            });
        })
        .expect("reserved vehicle component");
}
/// Children that show the wheels, with their places in the scene.
#[derive(Debug)]
pub(super) struct WheelParts {
    car: NodeId,
    parts: [Option<(NodeId, LocalTransform)>; 4],
}
impl WheelParts {
    pub(super) fn read(doc: &SceneDocument) -> SceneResult<Vec<Self>> {
        let mut all = Vec::new();
        for (car, node) in doc.nodes() {
            if !node.components.contains_key(Vehicle::KEY) {
                continue;
            }
            let parts = std::array::from_fn(|i| {
                let name = format!("Wheel {}", i + 1);
                let mut below = doc.nodes().filter(|(_, n)| n.parent() == Some(car));
                let found = below.find(|(_, n)| n.name == name);
                found.map(|(id, n)| (id, n.local))
            });
            all.push(Self { car, parts });
        }
        Ok(all)
    }
}
impl ScenePlayer {
    pub fn vehicle(&self, id: NodeId) -> Option<&SceneVehicle> {
        self.world().get(self.instance.entity(id)?)
    }
    /// Drive a car in the next tick: `direction.y` is -1 for full speed and 1
    /// for braking and backwards, `direction.x` steers, `action` is the hand
    /// brake.
    pub fn queue_vehicle(&mut self, id: NodeId, input: Input) -> SceneResult<()> {
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        let car = self.sim.world_mut().get_mut::<SceneVehicle>(entity);
        let mut car =
            car.ok_or_else(|| SceneError::Component(id, "Attach a vehicle first.".into()))?;
        car.pending = Some(input);
        Ok(())
    }
    pub(super) fn step_wheels(&mut self) {
        let cars = std::mem::take(&mut self.wheel_parts);
        for car in &cars {
            let Some(wheels) = self.vehicle(car.car).map(|car| car.wheels) else {
                continue;
            };
            for (wheel, part) in wheels.iter().zip(&car.parts) {
                let Some((id, rest)) = part else { continue };
                let mut pose = *rest;
                pose.translation.y -= wheel.drop;
                pose.rotation = Quat::from_rotation_y(wheel.steer)
                    * Quat::from_rotation_x(wheel.spin)
                    * rest.rotation;
                let _ = self.queue_local(*id, pose);
            }
        }
        self.wheel_parts = cars;
    }
}
