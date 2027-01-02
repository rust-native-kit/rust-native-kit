use super::*;
use glam::vec3;

fn follower(mode: TravelMode) -> RouteFollower {
    PatrolRoute::new([Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Y])
        .unwrap()
        .follower(mode, TravelPlane::Xy)
}

#[test]
fn corners_and_waits_use_remaining_time_at_any_tick_rate() {
    let route = PatrolRoute::new([
        RoutePoint {
            position: Vec3::X,
            wait_seconds: 0.25,
        },
        (Vec3::X + Vec3::Y).into(),
        (Vec3::X * 3. + Vec3::Y).into(),
    ])
    .unwrap();
    for hz in [1, 30, 60, 120, 144] {
        let mut agent = route.follower(TravelMode::Once, TravelPlane::Xy);
        let mut at = Vec3::Z * 9.;
        let mut count = 0;
        for _ in 0..hz {
            let step = agent.advance(at, 4., 1. / hz as f32).unwrap();
            assert!(!step.budget_exhausted);
            at += step.offset;
            count += step.arrivals;
        }
        assert!(at.abs_diff_eq(vec3(2., 1., 9.), 0.00002), "{hz} {at}");
        assert_eq!(count, 2);
        assert_eq!(agent.next_index(), Some(2));
    }
}
#[test]
fn one_shot_finishes_after_the_last_wait_and_can_restart() {
    for mode in [TravelMode::Loop, TravelMode::Once, TravelMode::PingPong] {
        let mut a = PatrolRoute::new([RoutePoint {
            position: Vec3::X,
            wait_seconds: 0.75,
        }])
        .unwrap()
        .follower(mode, TravelPlane::Xz);
        let step = a.advance(Vec3::Y, 2., 1.).unwrap();
        assert_eq!(step.offset, Vec3::X);
        assert_eq!(step.arrived, Some(0));
        assert_eq!(a.waiting_seconds(), 0.25);
        assert!(!a.finished());
        a.advance(Vec3::Y + Vec3::X, 2., 0.25).unwrap();
        assert!(a.finished());
        assert_eq!(a.advance(Vec3::ZERO, 2., 1.).unwrap(), RouteStep::default());
        a.restart();
        assert_eq!(a.destination(Vec3::Y), Some(Vec3::Y + Vec3::X));
    }
}

#[test]
fn repeats_and_reversals_never_double_count_endpoint_arrivals() {
    let mut a = follower(TravelMode::PingPong);
    let mut b = a.clone();
    let step = a.advance(Vec3::ZERO, 4., 1.).unwrap();
    assert_eq!(step.arrivals, 5);
    assert_eq!(step.arrived, Some(0));
    assert_eq!(step.offset, Vec3::ZERO);
    assert_eq!(a.next_index(), Some(1));
    assert_eq!(b.next_index(), Some(0));
    assert!(Arc::ptr_eq(&a.route().0, &b.route().0));
    assert_eq!(b.advance(Vec3::ZERO, 1., 1.).unwrap().offset, Vec3::X);
    let mut c = follower(TravelMode::Loop);
    let step = c.advance(Vec3::ZERO, 2.5, 1.).unwrap();
    assert_eq!(step.arrivals, 3);
    assert_eq!(c.next_index(), Some(0));
    assert!(((step.offset - (Vec3::X + Vec3::Y)).length() - 0.5).abs() < 1e-6);
}

#[test]
fn steering_does_not_skip_a_blocked_goal() {
    let mut agent = follower(TravelMode::Once);
    let a = agent.steer(Vec3::ZERO, 5., 1., 0.01).unwrap();
    assert_eq!((a.arrived, a.offset), (Some(0), Vec3::X));
    for _ in 0..20 {
        let b = agent.steer(Vec3::X * 0.25, 5., 1., 0.01).unwrap();
        assert_eq!((b.arrived, b.offset), (None, Vec3::X * 0.75));
        assert_eq!(agent.next_index(), Some(1));
    }
    let c = agent.steer(Vec3::X * 0.999, 5., 1., 0.01).unwrap();
    assert_eq!(c.arrived, Some(1));
    assert_eq!(agent.next_index(), Some(2));
}
#[test]
fn exact_one_second_trip_finishes_on_the_last_tick_at_multiple_origins() {
    for start in [Vec3::ZERO, Vec3::X * 64., Vec3::X * 100_000.] {
        for hz in [30, 60, 120, 144, 240] {
            let goal = start + Vec3::X;
            let mut f = PatrolRoute::new([goal])
                .unwrap()
                .follower(TravelMode::Once, TravelPlane::Xy);
            let mut p = start;
            for tick in 1..=hz {
                let step = f.advance(p, 1., 1. / hz as f32).unwrap();
                p += step.offset;
                assert_eq!(
                    step.arrived,
                    (tick == hz).then_some(0),
                    "at {start}, {hz} Hz tick {tick}, p={p}"
                );
            }
            assert!(f.finished());
            assert_eq!(p, goal);
        }
    }
}

#[test]
fn observed_position_wins_after_teleport_restart_or_blocked_steering() {
    let start = Vec3::X * 100_000.;
    let goal = start + Vec3::X;
    let mut f = PatrolRoute::new([goal])
        .unwrap()
        .follower(TravelMode::Once, TravelPlane::Xy);
    let first = f.advance(start, 1., 0.002).unwrap();
    assert_eq!(start + first.offset, start);
    let moved = f.advance(Vec3::ZERO, 1., 0.25).unwrap();
    assert_eq!(moved.offset, Vec3::X * 0.25);
    f.advance(start, 1., 0.002).unwrap();
    f.restart();
    assert_eq!(f.advance(start, 1., 0.002).unwrap(), first);
    assert_eq!(f.steer(start, 1., 1., 0.).unwrap().arrived, None);
    assert_eq!(f.steer(start, 1., 1., 0.).unwrap().arrived, None);
    assert_eq!(f.advance(start, 0., 1.).unwrap().offset, Vec3::ZERO);
    assert_eq!(f.advance(start, 1., 0.999).unwrap().arrived, None);
}

#[test]
fn pathological_routes_and_bad_motion_are_bounded() {
    assert!(matches!(
        PatrolRoute::new([] as [Vec3; 0]),
        Err(RouteError::Empty)
    ));
    assert!(matches!(
        PatrolRoute::new([Vec3::X, Vec3::NAN]),
        Err(RouteError::InvalidPoint(1))
    ));
    assert!(matches!(
        PatrolRoute::new(std::iter::repeat(Vec3::X)),
        Err(RouteError::TooLong)
    ));
    for bad in [-1., 86401., f32::NAN] {
        assert!(
            PatrolRoute::new([RoutePoint {
                position: Vec3::ZERO,
                wait_seconds: bad
            }])
            .is_err()
        );
    }
    let mut agent = PatrolRoute::new([Vec3::ZERO, Vec3::Z])
        .unwrap()
        .follower(TravelMode::Loop, TravelPlane::Xy);
    let step = agent.advance(Vec3::ZERO, 1., 1.).unwrap();
    assert!(step.budget_exhausted);
    assert_eq!(step.arrivals, RouteFollower::MAX_ARRIVALS);
    assert_eq!(step.offset, Vec3::ZERO);
    let mut a = follower(TravelMode::PingPong);
    for (at, speed, time) in [
        (Vec3::ZERO, -1., 0.5),
        (Vec3::NAN, 1., 1.),
        (Vec3::ZERO, f32::MAX, 2.),
        (Vec3::ZERO, 1., f32::NAN),
    ] {
        assert_eq!(a.advance(at, speed, time), Err(RouteError::InvalidMotion));
    }
    assert!(a.steer(Vec3::X, 1., 1., -1.).is_err());
    assert_eq!(a.advance(Vec3::ZERO, 2., 0.).unwrap(), RouteStep::default());
    assert_eq!(a.next_index(), Some(0));
}

#[test]
fn near_points_obey_the_arrival_guard_even_when_the_same_tick_visits_many() {
    let route = PatrolRoute::new([Vec3::ZERO, Vec3::Z, Vec3::X]).unwrap();
    let mut actor = route.follower(TravelMode::Once, TravelPlane::Xy);
    let at = Vec3::Z * 12.;
    let mut calls = 0;
    let step = actor
        .steer_if(at, 10., 0.05, 0.2, |candidate| {
            assert_eq!(candidate, at);
            calls += 1;
            calls == 1
        })
        .unwrap();
    assert_eq!(calls, 2);
    assert_eq!(step.arrivals, 1);
    assert_eq!(step.offset, Vec3::ZERO);
    assert_eq!(actor.next_index(), Some(1));
    let step = actor
        .steer_if(at, 10., 0.05, 0.2, |candidate| {
            assert_eq!(candidate, at);
            true
        })
        .unwrap();
    assert_eq!(step.arrived, Some(1));
    assert_eq!(step.offset, Vec3::X * 0.5);
    assert_eq!(actor.next_index(), Some(2));
    let step = actor
        .steer_if(at + Vec3::X * 0.9, 10., 0.05, 0.2, |_| false)
        .unwrap();
    assert_eq!(step.arrived, None);
    assert!(step.offset.x > 0.);
    assert!(!actor.finished());
}
