//! Movement along shared waypoints. A follower owns its own clock and index.
//! Navigation, collision detection and route selection remain independent.
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::{fmt, sync::Arc};

/// Fixed axes preserve their current world coordinate even on arrival.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TravelPlane {
    Xy,
    Xz,
    #[default]
    Xyz,
}
impl TravelPlane {
    /// Project a goal onto the plane through `origin`.
    pub fn project(self, origin: Vec3, mut goal: Vec3) -> Vec3 {
        match self {
            Self::Xy => goal.z = origin.z,
            Self::Xz => goal.y = origin.y,
            Self::Xyz => {}
        }
        goal
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TravelMode {
    #[default]
    Once,
    Loop,
    PingPong,
}

/// An immutable location and an optional pause when reached.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoutePoint {
    pub position: Vec3,
    pub wait_seconds: f32,
}
impl From<Vec3> for RoutePoint {
    fn from(position: Vec3) -> Self {
        Self {
            position,
            wait_seconds: 0.,
        }
    }
}
impl From<&Vec3> for RoutePoint {
    fn from(position: &Vec3) -> Self {
        (*position).into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    Empty,
    TooLong,
    InvalidPoint(usize),
    InvalidMotion,
}
impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty=>f.write_str("Add at least one waypoint to this route."),
            Self::TooLong=>write!(f,"Split the route into sections of at most {} waypoints.",PatrolRoute::LIMIT),
            Self::InvalidPoint(i)=>write!(f,"Check waypoint {} for a finite position and a wait between 0 and 86400 seconds.",i+1),
            Self::InvalidMotion=>f.write_str("Use a finite position, nonnegative speed and time, and a representable step distance."),
        }
    }
}
impl std::error::Error for RouteError {}

/// Validated once and cheap to clone. A static route can be created directly
/// from the waypoints of a mesh path. Check for changes to the mesh in the
/// caller before reusing a path across navigation revisions.
#[derive(Debug, Clone)]
pub struct PatrolRoute(Arc<[RoutePoint]>);
impl PatrolRoute {
    pub const LIMIT: usize = 4096;
    pub const MAX_WAIT_SECONDS: f32 = 86400.;
    pub fn new(
        points: impl IntoIterator<Item = impl Into<RoutePoint>>,
    ) -> Result<Self, RouteError> {
        let mut stops = Vec::new();
        for point in points {
            if stops.len() >= Self::LIMIT {
                return Err(RouteError::TooLong);
            }
            let point = point.into();
            if !point.position.is_finite()
                || !(0.0..=Self::MAX_WAIT_SECONDS).contains(&point.wait_seconds)
            {
                return Err(RouteError::InvalidPoint(stops.len()));
            }
            stops.push(point);
        }
        if stops.is_empty() {
            return Err(RouteError::Empty);
        }
        Ok(Self(stops.into()))
    }
    pub fn points(&self) -> &[RoutePoint] {
        &self.0
    }
    /// With a single waypoint all modes stop there after one arrival.
    pub fn follower(&self, mode: TravelMode, plane: TravelPlane) -> RouteFollower {
        RouteFollower {
            route: self.clone(),
            mode,
            plane,
            next: Some(0),
            back: false,
            wait: 0.,
            precise: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RouteStep {
    /// World-space offset from the supplied position.
    pub offset: Vec3,
    /// Index of the last arrival in this step, including the first waypoint.
    pub arrived: Option<usize>,
    pub arrivals: u8,
    /// Excess time was discarded to bound work for short or coincident loops.
    pub budget_exhausted: bool,
}

/// One moving object's progress. Never shared implicitly with another object.
///
/// ```
/// use glam::Vec3;
/// use rnkit_game_navigation::{PatrolRoute,TravelMode,TravelPlane};
/// let route = PatrolRoute::new([Vec3::ZERO, Vec3::X, Vec3::Y])?;
/// let mut follower = route.follower(TravelMode::Once,TravelPlane::Xy);
/// let step = follower.advance(Vec3::ZERO, 2., 0.25)?;
/// assert_eq!(step.offset, Vec3::X * 0.5);
/// assert_eq!(follower.next_index(), Some(1));
/// # Ok::<_,rnkit_game_navigation::RouteError>(())
/// ```
#[derive(Debug, Clone)]
pub struct RouteFollower {
    route: PatrolRoute,
    mode: TravelMode,
    plane: TravelPlane,
    next: Option<usize>,
    back: bool,
    wait: f64,
    // Keep the sub-f32 part of a direct move only when the next observed
    // position agrees with it. A teleport or collision-driven step takes
    // precedence over the prediction.
    precise: Option<glam::DVec3>,
}
impl RouteFollower {
    pub const MAX_ARRIVALS: u8 = 64;
    pub fn route(&self) -> &PatrolRoute {
        &self.route
    }
    pub fn next_index(&self) -> Option<usize> {
        self.next
    }
    pub fn waiting_seconds(&self) -> f32 {
        self.wait as f32
    }
    pub fn finished(&self) -> bool {
        self.next.is_none() && self.wait == 0.
    }
    pub fn restart(&mut self) {
        self.next = Some(0);
        self.back = false;
        self.wait = 0.;
        self.precise = None;
    }
    pub fn destination(&self, at: Vec3) -> Option<Vec3> {
        self.next
            .map(|i| self.plane.project(at, self.route.0[i].position))
    }

    /// Kinematic motion on an unobstructed path. Apply the returned offset in
    /// full. Unused time carries across corners and pauses within this step.
    pub fn advance(&mut self, at: Vec3, speed: f32, seconds: f32) -> Result<RouteStep, RouteError> {
        self.run(at, speed, seconds, None, |_| true)
    }

    /// Ask for motion toward the next point and apply collision response in
    /// the caller. Only observed arrivals within `radius` advance the cursor.
    /// Supply the actual (possibly blocked) position again on the next step.
    pub fn steer(
        &mut self,
        at: Vec3,
        speed: f32,
        seconds: f32,
        radius: f32,
    ) -> Result<RouteStep, RouteError> {
        self.steer_if(at, speed, seconds, radius, |_| true)
    }

    /// Like `steer`, but a nearby stop counts only when `accept` permits it.
    /// The callback receives the position projected onto the travel plane.
    /// This can prevent false arrivals against thin walls or locked doors.
    /// It is checked separately for each coincident point. A rejected stop
    /// remains the destination. Apply collision response to the offset.
    pub fn steer_if(
        &mut self,
        at: Vec3,
        speed: f32,
        seconds: f32,
        radius: f32,
        accept: impl FnMut(Vec3) -> bool,
    ) -> Result<RouteStep, RouteError> {
        if !radius.is_finite() || radius < 0. {
            return Err(RouteError::InvalidMotion);
        }
        self.run(at, speed, seconds, Some(f64::from(radius)), accept)
    }

    fn arrive(&mut self, index: usize) {
        self.wait = f64::from(self.route.0[index].wait_seconds);
        let last = self.route.0.len() - 1;
        self.next = if last == 0 {
            None
        } else if self.back {
            if index == 0 {
                self.back = false;
                Some(1)
            } else {
                Some(index - 1)
            }
        } else if index < last {
            Some(index + 1)
        } else {
            match self.mode {
                TravelMode::Once => None,
                TravelMode::Loop => Some(0),
                TravelMode::PingPong => {
                    self.back = true;
                    Some(last - 1)
                }
            }
        };
    }
    fn run(
        &mut self,
        start: Vec3,
        speed: f32,
        seconds: f32,
        radius: Option<f64>,
        mut accept: impl FnMut(Vec3) -> bool,
    ) -> Result<RouteStep, RouteError> {
        if !start.is_finite()
            || speed < 0.
            || seconds < 0.
            || f64::from(speed) * f64::from(seconds) > f64::from(f32::MAX)
            || !(speed * seconds).is_finite()
        {
            return Err(RouteError::InvalidMotion);
        }
        let mut result = RouteStep::default();
        if seconds == 0. || self.finished() {
            return Ok(result);
        }
        let origin = self
            .precise
            .take()
            .filter(|last| radius.is_none() && last.as_vec3() == start)
            .unwrap_or_else(|| start.as_dvec3());
        let mut at = origin;
        let mut time = f64::from(seconds);
        let speed = f64::from(speed);
        loop {
            if self.wait > 0. {
                let consumed = time.min(self.wait);
                self.wait -= consumed;
                time -= consumed;
            }
            let Some(i) = self.next else { break };
            if time <= 0. {
                break;
            }
            if result.arrivals == Self::MAX_ARRIVALS {
                result.budget_exhausted = true;
                break;
            }
            let goal = self
                .plane
                .project(start, self.route.0[i].position)
                .as_dvec3();
            let delta = goal - at;
            let distance = delta.length();
            if let Some(radius) = radius {
                if distance > radius || !accept(goal.as_vec3()) {
                    if distance > 0. {
                        at += delta * (speed * time / distance).min(1.);
                    }
                    break;
                }
            } else if distance > 0. {
                if speed == 0. {
                    break;
                }
                if distance > speed * time {
                    at += delta * (speed * time / distance);
                    break;
                }
                at = goal;
                time = (time - distance / speed).max(0.);
            }
            self.arrive(i);
            result.arrived = Some(i);
            result.arrivals += 1;
        }
        if at != origin {
            result.offset = (at - start.as_dvec3()).as_vec3();
        }
        if radius.is_none() && !self.finished() {
            self.precise = Some(at);
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests;
