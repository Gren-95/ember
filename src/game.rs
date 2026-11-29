//! The game itself, with no terminal in it: a flame on the ground that jumps,
//! stones that come at it faster and faster, and the score. Positions are in
//! terminal cells; x grows to the right, height grows up from the ground.

/// Column the flame stands in.
pub const FLAME_X: f64 = 6.0;
/// The flame's size in cells.
pub const FLAME_W: f64 = 2.0;
pub const FLAME_H: f64 = 2.0;
/// Pull down while in the air, cells per second².
const GRAVITY: f64 = 120.0;
/// Speed up when a jump starts, cells per second: about 4 cells high.
const JUMP: f64 = 31.0;
/// Stones' speed at the start and at most, cells per second.
const START_SPEED: f64 = 26.0;
const TOP_SPEED: f64 = 70.0;
/// Speed gained per second of play.
const SPEED_UP: f64 = 0.7;
/// Points per cell run.
const POINTS_PER_CELL: f64 = 0.25;

/// A stone: its left column, width and height in cells.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stone {
    pub x: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Waiting for the first jump.
    Ready,
    Running,
    /// Hit a stone; a jump starts again.
    Out,
}

/// A small random generator (xorshift), so the game needs no crates.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }

    /// A number from 0 up to 1.
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Debug, Clone)]
pub struct Game {
    pub phase: Phase,
    /// The flame's height above the ground and its upward speed.
    pub height: f64,
    pub rising: f64,
    pub stones: Vec<Stone>,
    pub speed: f64,
    pub distance: f64,
    pub best: u64,
    /// Columns of free run left before the next stone comes in.
    gap: f64,
    width: f64,
    rng: Rng,
}

impl Game {
    /// A game on a field `width` cells wide, with the best score so far.
    pub fn new(width: f64, best: u64, seed: u64) -> Self {
        Game {
            phase: Phase::Ready,
            height: 0.0,
            rising: 0.0,
            stones: Vec::new(),
            speed: START_SPEED,
            distance: 0.0,
            best,
            gap: width * 0.6,
            width,
            rng: Rng::new(seed),
        }
    }

    pub fn score(&self) -> u64 {
        (self.distance * POINTS_PER_CELL) as u64
    }

    pub fn on_ground(&self) -> bool {
        self.height <= 0.0
    }

    pub fn resize(&mut self, width: f64) {
        self.width = width;
    }

    /// Space or Up: start, jump, or start again after being out.
    pub fn jump(&mut self) {
        match self.phase {
            Phase::Ready => {
                self.phase = Phase::Running;
                self.rising = JUMP;
            }
            Phase::Running if self.on_ground() => self.rising = JUMP,
            Phase::Running => {}
            Phase::Out => {
                let (best, width) = (self.best, self.width);
                let seed = self.rng.0;
                *self = Game::new(width, best, seed);
                self.phase = Phase::Running;
            }
        }
    }

    /// Move everything on by `dt` seconds.
    pub fn step(&mut self, dt: f64) {
        if self.phase != Phase::Running {
            return;
        }
        // The flame: up, then pulled back down.
        self.rising -= GRAVITY * dt;
        self.height = (self.height + self.rising * dt).max(0.0);
        if self.on_ground() {
            self.rising = self.rising.max(0.0);
        }
        // The stones come in from the right edge, spaced by the speed.
        let moved = self.speed * dt;
        self.distance += moved;
        self.speed = (self.speed + SPEED_UP * dt).min(TOP_SPEED);
        for s in &mut self.stones {
            s.x -= moved;
        }
        self.stones.retain(|s| s.x + s.width > 0.0);
        self.gap -= moved;
        if self.gap <= 0.0 {
            let stone = self.next_stone();
            // A faster run leaves more room after a stone, so a jump fits.
            self.gap = stone.width + self.speed * (0.55 + self.rng.unit() * 0.9);
            self.stones.push(stone);
        }
        if self.hit() {
            self.phase = Phase::Out;
            self.best = self.best.max(self.score());
        }
    }

    fn next_stone(&mut self) -> Stone {
        let tall = self.rng.unit() < 0.35;
        Stone {
            x: self.width,
            width: 1.0 + (self.rng.unit() * 3.0).floor(),
            height: if tall { 2.0 } else { 1.0 },
        }
    }

    /// Whether the flame overlaps a stone.
    pub fn hit(&self) -> bool {
        self.stones.iter().any(|s| {
            let across = s.x < FLAME_X + FLAME_W && FLAME_X < s.x + s.width;
            across && self.height < s.height
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running(width: f64) -> Game {
        let mut g = Game::new(width, 0, 7);
        g.jump();
        g.height = 0.0;
        g.rising = 0.0;
        g
    }

    #[test]
    fn waits_then_a_jump_starts_the_run() {
        let mut g = Game::new(80.0, 0, 1);
        g.step(1.0);
        assert_eq!((g.phase, g.distance), (Phase::Ready, 0.0));
        g.jump();
        assert_eq!(g.phase, Phase::Running);
        assert!(g.rising > 0.0);
    }

    #[test]
    fn a_jump_rises_and_comes_back_down() {
        let mut g = running(80.0);
        g.jump();
        let mut top: f64 = 0.0;
        let mut t = 0.0;
        while t < 2.0 {
            g.step(1.0 / 120.0);
            top = top.max(g.height);
            t += 1.0 / 120.0;
            if g.phase == Phase::Out {
                break;
            }
        }
        // High enough to clear a tall stone, and back on the ground.
        assert!(top > 3.0 && top < 5.0, "top {top}");
        assert!(g.on_ground());
    }

    #[test]
    fn no_double_jump_in_the_air() {
        let mut g = running(80.0);
        g.jump();
        g.step(0.1);
        let rising = g.rising;
        g.jump();
        assert_eq!(g.rising, rising);
    }

    #[test]
    fn a_stone_under_the_flame_ends_the_run_and_keeps_the_best() {
        let mut g = running(80.0);
        g.distance = 400.0;
        g.stones.push(Stone {
            x: FLAME_X,
            width: 1.0,
            height: 1.0,
        });
        g.step(0.001);
        assert_eq!(g.phase, Phase::Out);
        assert_eq!(g.best, 100);
        // Jumping again starts a new run with the best kept.
        g.jump();
        assert_eq!((g.phase, g.best, g.score()), (Phase::Running, 100, 0));
    }

    #[test]
    fn high_enough_clears_a_stone() {
        let mut g = running(80.0);
        g.height = 2.5;
        g.stones.push(Stone {
            x: FLAME_X,
            width: 1.0,
            height: 2.0,
        });
        assert!(!g.hit());
    }

    #[test]
    fn stones_come_in_and_the_speed_grows() {
        let mut g = running(80.0);
        let start = g.speed;
        for _ in 0..200 {
            g.step(0.01);
            if g.phase == Phase::Out {
                break;
            }
        }
        assert!(g.speed > start);
        assert!(!g.stones.is_empty() || g.phase == Phase::Out);
        assert!(g.stones.iter().all(|s| s.width >= 1.0 && s.height >= 1.0));
    }

    #[test]
    fn random_numbers_stay_between_zero_and_one() {
        let mut r = Rng::new(42);
        assert!((0..1000).map(|_| r.unit()).all(|v| (0.0..1.0).contains(&v)));
    }
}
