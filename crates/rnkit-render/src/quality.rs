use std::time::Duration;

/// Content may override every field. The policy does not change display
/// settings until the game applies a returned budget to its renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GraphicsTier {
    Economy,
    Balanced,
    High,
    Ultra,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphicsBudget {
    pub render_scale: f32,
    pub shadow_map: u32,
    pub cascades: u8,
    pub particles: usize,
    pub texture_bytes: usize,
    pub lod_bias: f32,
    pub bloom: bool,
}
impl GraphicsTier {
    pub fn budget(self) -> GraphicsBudget {
        use GraphicsTier::*;
        let (render_scale, shadow_map, cascades, particles, memory, lod_bias, bloom) = match self {
            Economy => (0.65, 512, 1, 128, 64, 1.6, false),
            Balanced => (0.80, 1024, 1, 384, 128, 1.25, true),
            High => (1., 2048, 2, 1024, 256, 1., true),
            Ultra => (1., 4096, 4, 4096, 512, 0.8, true),
        };
        GraphicsBudget {
            render_scale,
            shadow_map,
            cascades,
            particles,
            texture_bytes: memory * 1024 * 1024,
            lod_bias,
            bloom,
        }
    }
}
const LEVELS: [GraphicsTier; 4] = [
    GraphicsTier::Economy,
    GraphicsTier::Balanced,
    GraphicsTier::High,
    GraphicsTier::Ultra,
];

/// Supply *busy* time, excluding present waits. Require sustained pressure
/// before changing tiers. A solitary shader compilation is not a downgrade.
pub struct QualityController {
    ceiling: GraphicsTier,
    tier: GraphicsTier,
    budget: f32,
    over: f32,
    under: f32,
    cooldown: f32,
}
impl QualityController {
    pub fn new(start: GraphicsTier, max: GraphicsTier, fps: u32) -> Self {
        Self {
            tier: start.min(max),
            ceiling: max,
            budget: 1. / fps.clamp(1, 1000) as f32,
            over: 0.,
            under: 0.,
            cooldown: 0.,
        }
    }
    pub fn tier(&self) -> GraphicsTier {
        self.tier
    }
    pub fn sample(&mut self, busy: Duration, elapsed: Duration) -> Option<GraphicsTier> {
        if elapsed.is_zero() || elapsed.as_secs_f32() > 0.25 || busy.is_zero() {
            return None;
        }
        let dt = elapsed.as_secs_f32();
        if self.cooldown > 0. {
            self.cooldown -= dt;
            return None;
        }
        let pressure = busy.as_secs_f32() / self.budget;
        self.over = if pressure > 1.04 {
            self.over + dt
        } else {
            (self.over - 2. * dt).max(0.)
        };
        self.under = if pressure < 0.72 {
            self.under + dt
        } else {
            (self.under - 4. * dt).max(0.)
        };
        let next = if self.over >= 0.5 && self.tier > GraphicsTier::Economy {
            LEVELS[self.tier as usize - 1]
        } else if self.under >= 4. && self.tier < self.ceiling {
            LEVELS[self.tier as usize + 1]
        } else {
            return None;
        };
        self.tier = next;
        self.cooldown = 2.;
        self.over = 0.;
        self.under = 0.;
        Some(next)
    }
}
/// Descending screen-space diameter thresholds, e.g. [150,40] for three
/// detail levels. Keep a margin between the up and down thresholds.
pub fn choose_lod(pixels: f32, levels: &[f32], last: usize, margin: f32) -> usize {
    let mut level = last.min(levels.len());
    let margin = margin.clamp(0., 0.9);
    while level < levels.len() && pixels < levels[level] * (1. - margin) {
        level += 1;
    }
    while level > 0 && pixels > levels[level - 1] * (1. + margin) {
        level -= 1;
    }
    level
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pressure_hysteresis_and_ceiling() {
        use GraphicsTier::*;
        let mut q = QualityController::new(High, High, 60);
        let d = Duration::from_millis;
        assert_eq!(q.sample(d(62), d(62)), None);
        for _ in 0..30 {
            q.sample(d(23), d(23));
        }
        assert_eq!(q.tier(), Balanced);
        for _ in 0..200 {
            q.sample(d(7), d(16));
        }
        assert_eq!(q.tier(), Balanced);
        for _ in 0..800 {
            q.sample(d(7), d(16));
        }
        assert_eq!(q.tier(), High);
        assert_eq!(choose_lod(38., &[150., 40.], 1, 0.1), 1);
        assert_eq!(choose_lod(42., &[150., 40.], 2, 0.1), 2);
        assert_eq!(choose_lod(200., &[150., 40.], 2, 0.1), 0);
    }
}
