// Downward speed in blocks per second. Shared by independent creatures,
// the player and the current mount, so the landing pose follows actual contact.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Fall {
    pub down: f32,
    pub forward: f32,
    recovery: f32,
    impact: f32,
}
pub const GRAVITY: f32 = 23.;
pub const TERMINAL: f32 = 37.;
const RECOVERY: f32 = 0.24;
impl Fall {
    pub fn valid(self) -> bool {
        (0. ..=TERMINAL).contains(&self.down)
            && (0. ..=5.).contains(&self.forward)
            && (0. ..=RECOVERY).contains(&self.recovery)
            && (0. ..=1.).contains(&self.impact)
    }
    pub fn tick(&mut self, dt: f32) {
        self.recovery = (self.recovery - dt).max(0.);
    }
    pub fn land(&mut self) {
        if self.down > 2. {
            self.impact = (self.down / 9.).min(1.);
            self.recovery = RECOVERY;
        }
        self.down = 0.;
        self.forward = 0.;
    }
    pub fn air(self) -> f32 {
        (self.down / 4.8).min(1.)
    }
    pub fn crouch(self) -> f32 {
        // Quick compression followed by a slower return to standing.
        let t = 1. - self.recovery / RECOVERY;
        self.impact * 6.75 * t * (1. - t) * (1. - t)
    }
}
