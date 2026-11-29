//! The game itself, with no terminal in it: Ember the cat on the ground, who
//! jumps and ducks; stones and birds that come at her faster and faster; the
//! score. It starts like the classic browser runner: the cat stands on a
//! short stretch of ground, the first jump rolls the ground out and the run
//! begins. Positions are in terminal cells; x grows to the right, height up
//! from the ground.

/// Column Ember stands in, and her size in cells (ducking she is one lower).
pub const CAT_X: f64 = 6.0;
pub const CAT_W: f64 = 5.0;
pub const CAT_H: f64 = 3.0;
pub const DUCK_H: f64 = 2.0;
/// Pull down in the air, cells per second², and more while ducking.
const GRAVITY: f64 = 130.0;
const DUCK_GRAVITY: f64 = 320.0;
/// Speed up when a jump starts, cells per second: about 5 cells high.
const JUMP: f64 = 36.0;
/// Seconds a duck lasts after its key; a held key repeats it.
const DUCK_FOR: f64 = 0.16;
/// Stones' speed at the start and at most, cells per second.
const START_SPEED: f64 = 28.0;
const TOP_SPEED: f64 = 75.0;
/// Speed gained per second of play.
const SPEED_UP: f64 = 0.8;
/// Points per cell run.
const POINTS_PER_CELL: f64 = 0.2;
/// Seconds the ground takes to roll out at the start.
const INTRO: f64 = 0.6;
/// Birds come once the score passes this.
const BIRDS_FROM: u64 = 150;
/// The score flashes when it passes a multiple of this, for FLASH seconds.
pub const MILESTONE: u64 = 100;
const FLASH: f64 = 1.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// On the ground.
    Stone,
    /// In the air: low ones are jumped, middle ones ducked under, high ones
    /// pass over her.
    Bird,
}

/// Something in the way: its left column, size and how high its bottom is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Obstacle {
    pub kind: Kind,
    pub x: f64,
    pub width: f64,
    pub height: f64,
    pub bottom: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Standing on a short bit of ground, waiting for the first jump.
    Ready,
    /// The ground rolls out: `0` to `1`.
    Intro(f64),
    Running,
    /// Hit something; a jump starts again.
    Out,
}

/// How Ember looks now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    Stand,
    /// Running, on one foot or the other.
    Run(bool),
    Jump,
    Duck(bool),
    Hit,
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
    /// Ember's height above the ground and upward speed.
    pub height: f64,
    pub rising: f64,
    /// Seconds of ducking left.
    pub ducking: f64,
    pub obstacles: Vec<Obstacle>,
    pub speed: f64,
    pub distance: f64,
    pub best: u64,
    /// Seconds the score still flashes for.
    pub flash: f64,
    /// Seconds since the game started, for the animations.
    pub clock: f64,
    /// Columns of free run before the next obstacle comes in.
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
            ducking: 0.0,
            obstacles: Vec::new(),
            speed: START_SPEED,
            distance: 0.0,
            best,
            flash: 0.0,
            clock: 0.0,
            gap: width * 0.5,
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

    /// Her height now: lower while ducking on the ground.
    pub fn cat_height(&self) -> f64 {
        if self.ducking > 0.0 && self.on_ground() {
            DUCK_H
        } else {
            CAT_H
        }
    }

    pub fn pose(&self) -> Pose {
        let step = ((self.clock * 10.0) as u64).is_multiple_of(2);
        match self.phase {
            Phase::Out => Pose::Hit,
            Phase::Ready => Pose::Stand,
            _ if !self.on_ground() => Pose::Jump,
            _ if self.ducking > 0.0 => Pose::Duck(step),
            Phase::Intro(_) => Pose::Stand,
            Phase::Running => Pose::Run(step),
        }
    }

    pub fn resize(&mut self, width: f64) {
        self.width = width;
    }

    /// Space or Up: start, jump, or run again after a hit.
    pub fn jump(&mut self) {
        match self.phase {
            Phase::Ready => {
                self.phase = Phase::Intro(0.0);
                self.rising = JUMP;
            }
            Phase::Intro(_) | Phase::Running if self.on_ground() && self.ducking <= 0.0 => self.rising = JUMP,
            Phase::Intro(_) | Phase::Running => {}
            Phase::Out => {
                let (best, width, seed) = (self.best, self.width, self.rng.0);
                *self = Game::new(width, best, seed);
                self.phase = Phase::Running;
                self.rising = JUMP;
            }
        }
    }

    /// Down: duck on the ground, fall faster in the air.
    pub fn duck(&mut self) {
        if matches!(self.phase, Phase::Intro(_) | Phase::Running) {
            self.ducking = DUCK_FOR;
        }
    }

    /// Move everything on by `dt` seconds.
    pub fn step(&mut self, dt: f64) {
        self.clock += dt;
        self.flash = (self.flash - dt).max(0.0);
        if matches!(self.phase, Phase::Ready | Phase::Out) {
            return;
        }
        // Ember: up, then pulled back down; faster down while ducking.
        let gravity = if self.ducking > 0.0 { DUCK_GRAVITY } else { GRAVITY };
        self.rising -= gravity * dt;
        self.height = (self.height + self.rising * dt).max(0.0);
        if self.on_ground() {
            self.rising = self.rising.max(0.0);
        }
        self.ducking = (self.ducking - dt).max(0.0);
        if let Phase::Intro(done) = self.phase {
            let done = done + dt / INTRO;
            self.phase = if done >= 1.0 && self.on_ground() {
                Phase::Running
            } else {
                Phase::Intro(done.min(1.0))
            };
            return;
        }
        // The run: everything moves left, faster and faster.
        let before = self.score();
        let moved = self.speed * dt;
        self.distance += moved;
        self.speed = (self.speed + SPEED_UP * dt).min(TOP_SPEED);
        for o in &mut self.obstacles {
            o.x -= moved * if o.kind == Kind::Bird { 1.12 } else { 1.0 };
        }
        self.obstacles.retain(|o| o.x + o.width > 0.0);
        if self.score() / MILESTONE > before / MILESTONE {
            self.flash = FLASH;
        }
        self.gap -= moved;
        if self.gap <= 0.0 {
            let next = self.next_obstacle();
            // A faster run leaves more room after one, so a jump fits.
            self.gap = next.width + self.speed * (0.6 + self.rng.unit() * 0.8);
            self.obstacles.push(next);
        }
        if self.hit() {
            self.phase = Phase::Out;
            self.best = self.best.max(self.score());
        }
    }

    fn next_obstacle(&mut self) -> Obstacle {
        if self.score() >= BIRDS_FROM && self.rng.unit() < 0.3 {
            // Low: jump it; middle: duck under it; high: it passes over.
            let bottom = [1.0, 2.0, 5.0][(self.rng.unit() * 3.0) as usize];
            return Obstacle {
                kind: Kind::Bird,
                x: self.width,
                width: 3.0,
                height: 1.0,
                bottom,
            };
        }
        Obstacle {
            kind: Kind::Stone,
            x: self.width,
            width: 1.0 + (self.rng.unit() * 3.0).floor(),
            height: if self.rng.unit() < 0.35 { 2.0 } else { 1.0 },
            bottom: 0.0,
        }
    }

    /// Whether Ember overlaps an obstacle (her box a little narrower than
    /// she is, so a near miss counts as a miss).
    pub fn hit(&self) -> bool {
        let (left, right) = (CAT_X + 0.5, CAT_X + CAT_W - 0.5);
        let (low, high) = (self.height, self.height + self.cat_height());
        self.obstacles
            .iter()
            .any(|o| o.x < right && left < o.x + o.width && o.bottom < high && low < o.bottom + o.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running(width: f64) -> Game {
        let mut g = Game::new(width, 0, 7);
        g.phase = Phase::Running;
        g
    }

    fn stone(x: f64, height: f64) -> Obstacle {
        Obstacle {
            kind: Kind::Stone,
            x,
            width: 1.0,
            height,
            bottom: 0.0,
        }
    }

    fn bird(x: f64, bottom: f64) -> Obstacle {
        Obstacle {
            kind: Kind::Bird,
            x,
            width: 3.0,
            height: 1.0,
            bottom,
        }
    }

    #[test]
    fn starts_standing_then_the_first_jump_rolls_the_ground_out() {
        let mut g = Game::new(80.0, 0, 1);
        g.step(1.0);
        assert_eq!((g.phase, g.distance, g.pose()), (Phase::Ready, 0.0, Pose::Stand));
        g.jump();
        assert!(matches!(g.phase, Phase::Intro(_)));
        g.step(0.1);
        assert_eq!(g.pose(), Pose::Jump);
        // No obstacles and no running while the ground rolls out.
        for _ in 0..200 {
            g.step(0.01);
        }
        assert_eq!(g.phase, Phase::Running);
        assert!(g.on_ground());
    }

    #[test]
    fn a_jump_clears_a_tall_stone_and_lands() {
        let mut g = running(80.0);
        g.jump();
        let mut top: f64 = 0.0;
        for _ in 0..200 {
            g.step(1.0 / 200.0);
            top = top.max(g.height);
        }
        assert!(top > 4.0 && top < 6.0, "top {top}");
        assert!(g.on_ground());
    }

    #[test]
    fn ducking_lowers_her_and_falls_faster() {
        let mut g = running(80.0);
        g.duck();
        assert_eq!(g.cat_height(), DUCK_H);
        assert!(matches!(g.pose(), Pose::Duck(_)));
        // In the air, a duck brings her down sooner than gravity alone.
        let mut a = running(80.0);
        let mut b = running(80.0);
        a.jump();
        b.jump();
        let (mut ta, mut tb) = (0, 0);
        while !a.on_ground() || ta == 0 {
            a.step(0.01);
            ta += 1;
        }
        while !b.on_ground() || tb == 0 {
            b.duck();
            b.step(0.01);
            tb += 1;
        }
        assert!(tb < ta, "ducking {tb} steps, falling {ta}");
    }

    #[test]
    fn birds_are_jumped_ducked_or_passed_under() {
        let mut g = running(80.0);
        g.obstacles.push(bird(CAT_X, 2.0));
        assert!(g.hit(), "standing, the middle bird hits");
        g.ducking = 0.1;
        assert!(!g.hit(), "ducking under it misses");
        g.ducking = 0.0;
        g.obstacles = vec![bird(CAT_X, 5.0)];
        assert!(!g.hit(), "a high bird passes over");
        g.obstacles = vec![bird(CAT_X, 1.0)];
        g.height = 2.5;
        assert!(!g.hit(), "jumping over a low bird misses");
    }

    #[test]
    fn a_stone_ends_the_run_keeps_the_best_and_a_jump_runs_again() {
        let mut g = running(80.0);
        g.distance = 600.0;
        g.obstacles.push(stone(CAT_X + 1.0, 1.0));
        g.step(0.001);
        assert_eq!((g.phase, g.best, g.pose()), (Phase::Out, 120, Pose::Hit));
        g.jump();
        assert_eq!((g.phase, g.best, g.score()), (Phase::Running, 120, 0));
    }

    #[test]
    fn the_score_flashes_at_each_hundred() {
        let mut g = running(80.0);
        g.distance = 499.0;
        g.step(0.2);
        assert!(g.score() >= 100 && g.flash > 0.0);
    }

    #[test]
    fn obstacles_come_in_and_the_speed_grows() {
        let mut g = running(80.0);
        g.gap = 0.0;
        let start = g.speed;
        g.step(0.01);
        assert!(g.speed > start);
        assert_eq!(g.obstacles.len(), 1);
        assert_eq!(g.obstacles[0].kind, Kind::Stone, "no birds this early");
    }

    #[test]
    fn without_jumps_the_first_stone_ends_the_run() {
        let mut g = running(80.0);
        for _ in 0..60 * 20 {
            g.step(1.0 / 60.0);
        }
        assert_eq!(g.phase, Phase::Out);
    }

    #[test]
    fn random_numbers_stay_between_zero_and_one() {
        let mut r = Rng::new(42);
        assert!((0..1000).map(|_| r.unit()).all(|v| (0.0..1.0).contains(&v)));
    }
}
