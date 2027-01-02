//! Input from the editor surface arrives at 120 Hz. A 60 Hz play session
//! must see taps that happened between two of its own simulation ticks.
use super::{GameScene, Input, TickRate, Viewport};

#[derive(Default)]
pub(super) struct PreviewClock {
    phase: u32,
    pending: Input,
}

impl PreviewClock {
    const HZ: u32 = Viewport::TICK_RATE.hz();

    pub(super) fn advance(&mut self, rate: TickRate, input: Input, mut step: impl FnMut(Input)) {
        // The host has already normalized the vector. Only edges accumulate.
        self.pending.direction = input.direction;
        self.pending.action |= input.action;
        self.pending.secondary |= input.secondary;
        self.pending.reset |= input.reset;
        self.phase += rate.hz();
        let due = self.phase / Self::HZ;
        self.phase %= Self::HZ;
        for _ in 0..due.min(rate.max_steps()) {
            step(self.pending);
            self.pending = Input {
                direction: input.direction,
                ..Default::default()
            };
        }
    }
    pub(super) fn alpha(&self, rate: TickRate, outer: f32) -> f32 {
        (self.phase as f32 + outer * rate.hz() as f32) / Self::HZ as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_game::prelude::Vec2;
    #[test]
    fn taps_between_preview_ticks_reach_exactly_one_tick() {
        let mut clock = PreviewClock::default();
        let mut seen = vec![];
        let rate = TickRate::HZ_60;
        let press = Input {
            direction: Vec2::Y,
            action: true,
            reset: true,
            ..Default::default()
        };
        let held = Input {
            direction: Vec2::X,
            ..Default::default()
        };
        clock.advance(rate, press, |i| seen.push(i));
        assert!(seen.is_empty());
        assert_eq!(clock.alpha(rate, 0.5), 0.75);
        clock.advance(
            rate,
            Input {
                secondary: true,
                ..held
            },
            |i| seen.push(i),
        );
        assert_eq!(clock.alpha(rate, 0.5), 0.25);
        for _ in 0..2 {
            clock.advance(rate, held, |i| seen.push(i));
        }
        assert_eq!(
            seen,
            [
                Input {
                    direction: Vec2::X,
                    action: true,
                    secondary: true,
                    reset: true
                },
                held
            ]
        );
        clock.advance(rate, press, |_| panic!("early tick"));
        clock = PreviewClock::default();
        clock.advance(TickRate::HZ_120, held, |i| assert_eq!(i, held));
    }

    #[test]
    fn independent_simulation_rates_never_repeat_edges() {
        for rate in [
            TickRate::HZ_30,
            TickRate::HZ_60,
            TickRate::HZ_90,
            TickRate::HZ_120,
            TickRate::HZ_144,
        ] {
            let mut ticks = 0;
            let mut actions = 0;
            let mut clock = PreviewClock::default();
            for i in 0..120 {
                clock.advance(
                    rate,
                    Input {
                        action: i % 10 == 0,
                        ..Default::default()
                    },
                    |p| {
                        ticks += 1;
                        actions += u32::from(p.action);
                    },
                );
            }
            assert_eq!((ticks, actions), (rate.hz(), 12));
        }
    }
}
