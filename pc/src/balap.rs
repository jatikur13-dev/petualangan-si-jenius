//! Rules of the Balapan mode: the track, karts, question balls, weapons and rivals.
//! Nothing is drawn here and no question is read, `sirkuit` and `app` do that.
use crate::tokoh::HEROES;
use macroquad::{prelude::*, rand::RandGenerator};
use std::{f32::consts::PI, path::Path};

pub const KARTS: usize = 6;
pub const LAPS: usize = 3;
/// Metres per second without a boost.
pub const TOP: f32 = 22.;
/// Grass between the road and the barrier.
const SIDE: f32 = 3.;
/// Radians per second at full steering, and the pull of the earth.
const TURN: f32 = 1.5;
const FALL: f32 = 24.;
/// The same in a slide, and how much the stick adds to it or takes away.
const SWING: f32 = 1.1;
const SWAY: f32 = 0.75;
/// How slow the world gets while every player thinks, and how slow one kart gets when
/// only its own driver does.
const SLOW: f32 = 0.22;
const OWN: f32 = 0.55;
/// Seconds before an answer counts, so a leftover press of the race cannot be one.
const GUARD: f32 = 0.5;
/// Seconds of thinking on the three levels. Long questions get more.
pub const THINK: [f32; 3] = [9., 7., 5.];
/// Seconds that a slide charges, and when it holds enough for a boost.
pub const FULL: f32 = 1.;
pub const RED: f32 = 0.5;
/// Extra speed of the first, second and third boost of one slide, and of a plate.
const FIRE: [f32; 3] = [0.15, 0.19, 0.23];
const PLATE: f32 = 0.29;
/// Seconds in the air that earn a boost.
const HANG: f32 = 0.62;
/// Seconds that the wheel spins after an answer was right.
pub const DRAW: f32 = 1.;
/// Right answers in a row that make a weapon big, and that call the star.
pub const BIG: usize = 3;
pub const STAR: usize = 5;
/// Seconds without a weapon from rivals at the start.
const PEACE: f32 = 12.;
/// Rows of balls that a player may drive past before every rival hunts it, and the
/// seconds from one attack to the next.
pub const SHY: usize = 2;
const HUNT: [f32; 3] = [7., 6., 5.];
/// Seconds a durian flies when it is thrown ahead, and how far the blast of a rocket goes.
const LOB: f32 = 0.8;
const BLAST: f32 = 5.;

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(2. * PI) - PI
}
fn ease(from: &mut f32, to: f32, k: f32) {
    *from += (to - *from) * k.min(1.)
}

#[derive(Clone, Copy)]
pub struct Spot {
    pub p: Vec3,
    /// Direction of the race and the way to the right, both flat.
    pub dir: Vec2,
    pub right: Vec2,
    /// Half the width of the road.
    pub half: f32,
    /// Metres up for every metre ahead.
    pub slope: f32,
}
#[derive(Clone, Default)]
pub struct Track {
    pts: Vec<Vec4>,
    /// Distance from the start to every point, and once around at the end.
    far: Vec<f32>,
    pub len: f32,
    /// Distance from the start and offset to the right.
    pub balls: Vec<Vec2>,
    pub plates: Vec<Vec2>,
    /// Names along the road: where, which side of it, and 0 for the road itself.
    names: Vec<(f32, i8, String)>,
}
impl Track {
    pub fn read(text: &str) -> Result<Track, String> {
        let mut t = Track::default();
        for (n, line) in text.lines().enumerate() {
            let mut w = line.split_whitespace();
            let Some(kind) = w.next() else { continue };
            let bad = format!("baris {} rusak", n + 1);
            if kind == "n" || kind == "i" {
                let s = w.next().and_then(|s| s.parse().ok());
                let side = if kind == "n" {
                    Some(0)
                } else {
                    w.next().and_then(|d| d.parse().ok())
                };
                let name = w.collect::<Vec<_>>().join(" ");
                let (Some(s), Some(side), false) = (s, side, name.is_empty()) else {
                    return Err(bad);
                };
                t.names.push((s, side, name));
                continue;
            }
            let v: Vec<f32> = w
                .map(|s| s.parse().ok().filter(|f: &f32| f.is_finite()))
                .collect::<Option<_>>()
                .ok_or(bad)?;
            match (kind, &v[..]) {
                ("t", &[x, y, z, w]) => t.pts.push(vec4(x, y, z, w)),
                ("k", &[s, d]) => t.balls.push(vec2(s, d)),
                ("p", &[s, d]) => t.plates.push(vec2(s, d)),
                _ => return Err(format!("baris {} tidak dikenal", n + 1)),
            }
        }
        if t.pts.len() < 16 || t.balls.is_empty() {
            return Err("titik atau bola kurang".into());
        }
        t.far.push(0.);
        for i in 0..t.pts.len() {
            let d = (t.pt(i + 1) - t.pt(i)).xz().length();
            if d < 0.01 {
                return Err(format!("titik {i} kembar"));
            }
            t.far.push(t.far[i] + d)
        }
        t.len = t.far[t.pts.len()];
        Ok(t)
    }
    pub fn load(root: &Path, file: &str) -> Result<Track, String> {
        let path = root.join(format!("assets/laga/{file}.txt"));
        std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|s| Track::read(&s))
            .map_err(|e| format!("{} • {e}", path.display()))
    }
    /// What a driver at `s` passes on this side, and how far in view its name is, 0 to 1.
    /// A road (side 0) shows its name just after it begins, a building just before it comes.
    pub fn sign(&self, s: f32, side: i8) -> Option<(&str, f32)> {
        let (from, to) = if side == 0 { (-50., 0.) } else { (-3., 45.) };
        self.names
            .iter()
            .filter(|n| n.1 == side)
            .map(|n| ((n.0 - s + 60.).rem_euclid(self.len) - 60., &n.2))
            .filter(|(d, _)| (from..to).contains(d))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(d, name)| (&name[..], ((d - from).min(to - d) / 3.).min(1.)))
    }
    /// A point of the middle line with the width of the road as its last number.
    fn pt(&self, i: usize) -> Vec4 {
        self.pts[i % self.pts.len()]
    }
    fn index(&self, s: f32) -> usize {
        self.far
            .partition_point(|f| *f <= s)
            .clamp(1, self.pts.len())
            - 1
    }
    pub fn at(&self, s: f32) -> Spot {
        let s = s.rem_euclid(self.len);
        let i = self.index(s);
        let (a, b) = (self.pt(i), self.pt(i + 1));
        let long = self.far[i + 1] - self.far[i];
        let t = (s - self.far[i]) / long;
        // Turns smoothly from one piece to the next.
        let way = |i: usize| (self.pt(i + 1) - self.pt(i + self.pts.len() - 1)).xz();
        let dir = way(i).normalize().lerp(way(i + 1).normalize(), t);
        let dir = dir.normalize_or(vec2(1., 0.));
        // Heights bend too, or every joint of the road would throw the karts up.
        let tilt = |i: usize| {
            let (a, b) = (self.pt(i + self.pts.len() - 1), self.pt(i + 1));
            (b.y - a.y) / (b - a).xz().length()
        };
        let (m, n) = (tilt(i) * long, tilt(i + 1) * long);
        let up = b.y - a.y;
        let (c, d) = (3. * up - 2. * m - n, m + n - 2. * up);
        let p = a.lerp(b, t);
        Spot {
            p: vec3(p.x, a.y + t * (m + t * (c + t * d)), p.z),
            dir,
            right: dir.perp(),
            half: p.w,
            slope: (m + t * (2. * c + 3. * t * d)) / long,
        }
    }
    /// Distance along the track and offset to the right of a point near `s`.
    pub fn near(&self, p: Vec2, s: f32) -> (f32, f32) {
        let n = self.pts.len();
        let i = self.index(s.rem_euclid(self.len)) + n;
        let mut best = (f32::MAX, 0., 0.);
        for k in i - 8..=i + 8 {
            let (a, b) = (self.pt(k).xz(), self.pt(k + 1).xz());
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            let far = p.distance_squared(a.lerp(b, t));
            if far < best.0 {
                let j = k % n;
                best = (far, self.far[j] + t * (self.far[j + 1] - self.far[j]), t)
            }
        }
        let c = self.at(best.1);
        (best.1, (p - c.p.xz()).dot(c.right))
    }
    /// One divided by the radius of the bend, positive to the right.
    pub fn bend(&self, s: f32) -> f32 {
        self.at(s - 4.)
            .dir
            .angle_between(self.at(s + 4.).dir)
            .clamp(-1.5, 1.5)
            / 8.
    }
    /// From `a` to `b` along the shorter way around.
    pub fn gap(&self, a: f32, b: f32) -> f32 {
        (b - a + self.len / 2.).rem_euclid(self.len) - self.len / 2.
    }
    pub fn place(&self, s: f32, d: f32) -> Vec3 {
        let c = self.at(s);
        c.p + vec3(c.right.x, 0., c.right.y) * d
    }
}

/// What a driver holds right now.
#[derive(Clone, Copy, Default, Debug)]
pub struct Drive {
    /// -1 left to 1 right.
    pub steer: f32,
    pub gas: bool,
    pub brake: bool,
    /// The two shoulders. One jumps and slides, the other one fires the boost.
    pub slide: [bool; 2],
    pub fire: bool,
    /// The weapon goes behind, not ahead.
    pub back: bool,
}
/// What is thrown goes ahead or behind, as the driver likes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    /// Rolls along the road.
    Coconut,
    /// Waits for someone, dropped behind or thrown far ahead.
    Durian,
    /// Hunts the next one.
    Kite,
    Chili,
    /// Slows everyone ahead.
    Thunder,
    Shield,
    /// Nothing stops its owner.
    Star,
    /// Fast and straight, and its blast hits everyone near.
    Rocket,
}
impl Item {
    /// It matters whether it goes ahead or behind.
    pub fn aims(self) -> bool {
        matches!(
            self,
            Item::Coconut | Item::Durian | Item::Kite | Item::Rocket
        )
    }
    /// Its group in `benda.bin`.
    pub fn group(self) -> u32 {
        // Group 9 is a splinter of a kart.
        if self == Item::Rocket {
            10
        } else {
            2 + self as u32
        }
    }
}
pub const ITEMS: [Item; 8] = [
    Item::Coconut,
    Item::Durian,
    Item::Kite,
    Item::Chili,
    Item::Thunder,
    Item::Shield,
    Item::Star,
    Item::Rocket,
];
/// Chances in the order of `ITEMS` for the leaders, the middle and the last ones.
const LUCK: [[u32; 8]; 3] = [
    [16, 36, 6, 12, 0, 24, 0, 6],
    [20, 14, 20, 18, 2, 10, 0, 16],
    [10, 4, 20, 28, 12, 4, 8, 14],
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Down {
    /// Turns around on its wheels.
    Spin,
    /// Flies up and over.
    Tumble,
    /// The answer was wrong, so the kart falls apart for a moment.
    Boom,
}
impl Down {
    pub fn len(self) -> f32 {
        match self {
            Down::Spin => 1.1,
            Down::Tumble => 1.7,
            Down::Boom => 2.,
        }
    }
}
/// Things worth a sound or a splash, with the kart they happened to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum News {
    Ball,
    Right,
    Boom,
    Use(Item),
    Hit,
    Block,
    Boost,
    Jump,
    Land,
    Bump,
    Lap,
    Done,
    Ready,
    /// A row of balls went by untouched.
    Skip,
    /// A rocket went off here.
    Blast(Vec3),
}
#[derive(Clone, Copy)]
pub struct Ask {
    pub left: f32,
    pub full: f32,
    pub age: f32,
    /// A rival already knows when it will answer and whether it is right.
    plan: Option<(f32, bool)>,
}
/// How someone drives when nobody holds the stick.
#[derive(Clone, Copy)]
struct Bot {
    /// Neatness, knowledge and mischief, 0 to 1.
    neat: f32,
    wit: f32,
    rude: f32,
    lane: f32,
    /// Until the next idea, and the offset of the current one.
    idea: f32,
    whim: f32,
    /// Seconds a weapon is kept before it may be used.
    wait: f32,
    stuck: f32,
    /// Speed against a player.
    pep: f32,
}
#[derive(Clone)]
pub struct Kart {
    pub hero: usize,
    /// Which player drives.
    pub human: Option<usize>,
    pub at: Vec2,
    pub y: f32,
    /// Where it goes. 0 is +x, a quarter turn is +z.
    pub yaw: f32,
    pub v: f32,
    up: f32,
    push: Vec2,
    /// Distance since the start line, below zero on the grid, and the offset to the right.
    pub run: f32,
    pub d: f32,
    pub air: f32,
    /// Direction of a slide, how full it is and how many boosts it gave.
    pub slide: f32,
    pub charge: f32,
    pub chain: usize,
    /// Body against the way it goes, for the eye.
    pub lean: f32,
    pub turbo: f32,
    pub bonus: f32,
    pub item: Option<Item>,
    pub big: bool,
    /// The wheel of weapons still spins.
    pub draw: f32,
    pub ask: Option<Ask>,
    /// Right answers in a row, and the longest row.
    pub streak: usize,
    pub down: Option<(Down, f32)>,
    /// Seconds without harm after one.
    pub safe: f32,
    pub shield: f32,
    pub star: f32,
    pub slow: f32,
    /// Drives against the race.
    pub lost: f32,
    /// Hits on others.
    pub hits: usize,
    pub done: Option<f32>,
    /// Steering on the front wheels, for the eye.
    pub wheel: f32,
    pub spin: f32,
    /// The gas stays on for a moment after a question.
    roll: f32,
    /// Where the last ball was. Nobody takes two from one row.
    ate: f32,
    /// Rows of balls passed since then, and seconds to the next attack on who is shy.
    pub shy: usize,
    hunt: f32,
    was: Drive,
    bot: Bot,
}
pub struct Shot {
    pub kind: Item,
    pub owner: usize,
    pub s: f32,
    pub d: f32,
    pub age: f32,
    pub big: bool,
    pub target: Option<usize>,
    v: f32,
}
impl Shot {
    /// A durian on its way through the air.
    fn lobbed(&self) -> bool {
        self.kind == Item::Durian && self.v != 0. && self.age < LOB
    }
    /// It flies against the race.
    pub fn back(&self) -> bool {
        self.v < 0.
    }
    pub fn high(&self) -> f32 {
        let u = self.age / LOB;
        if self.lobbed() {
            14. * u * (1. - u)
        } else {
            0.
        }
    }
}
pub struct Race {
    pub track: Track,
    pub karts: Vec<Kart>,
    pub shots: Vec<Shot>,
    /// Seconds until a popped ball is back.
    pub balls: Vec<f32>,
    /// From the first to the last kart.
    pub order: Vec<usize>,
    pub news: Vec<(usize, News)>,
    /// Seconds to think that the waiting question of each player needs.
    pub think: [f32; 2],
    /// Speed of the world, 1 or slower.
    pub pace: f32,
    pub t: f32,
    /// Seconds on a real watch, from the countdown on.
    pub clock: f32,
    /// How long every player has been through the finish.
    pub rest: f32,
    pub level: usize,
    /// Gas pressed this long before the start.
    rev: [f32; 2],
    rng: RandGenerator,
}
/// Neatness, knowledge and mischief of the animals. Nobody has the best of all.
const MIND: [[f32; 3]; HEROES.len()] = [
    [0.6, 0.5, 0.9],
    [0.4, 0.5, 0.8],
    [0.7, 0.7, 0.3],
    [0.8, 0.4, 0.7],
    [0.5, 0.9, 0.5],
    [0.6, 0.6, 0.4],
    [0.9, 0.6, 0.5],
    [0.4, 0.9, 0.2],
    [0.7, 0.8, 0.6],
];
impl Race {
    pub fn new(track: Track, hero: &[usize], level: usize, seed: u64) -> Race {
        let rng = RandGenerator::new();
        rng.srand(seed);
        let mut free: Vec<usize> = (0..HEROES.len()).filter(|k| !hero.contains(k)).collect();
        // The players start in the middle row, rivals ahead and behind.
        let seat = [3, 2];
        let karts = (0..KARTS)
            .map(|k| {
                let human = (0..hero.len()).find(|&i| seat[i] == k);
                let hero = match human {
                    Some(i) => hero[i],
                    None => free.swap_remove(rng.gen_range(0, free.len())),
                };
                let (run, d) = (
                    -4. - 4.5 * (k / 2) as f32 - 2. * (k % 2) as f32,
                    2.2 * ((k % 2) as f32 * 2. - 1.),
                );
                let c = track.at(run);
                let p = track.place(run, d);
                let [neat, wit, rude] = MIND[hero];
                Kart {
                    hero,
                    human,
                    at: p.xz(),
                    y: p.y,
                    yaw: c.dir.y.atan2(c.dir.x),
                    v: 0.,
                    up: 0.,
                    push: Vec2::ZERO,
                    run,
                    d,
                    air: 0.,
                    slide: 0.,
                    charge: 0.,
                    chain: 0,
                    lean: 0.,
                    turbo: 0.,
                    bonus: 0.,
                    item: None,
                    big: false,
                    draw: 0.,
                    ask: None,
                    streak: 0,
                    down: None,
                    safe: 0.,
                    shield: 0.,
                    star: 0.,
                    slow: 0.,
                    lost: 0.,
                    hits: 0,
                    done: None,
                    wheel: 0.,
                    spin: 0.,
                    roll: 0.,
                    ate: -99.,
                    shy: 0,
                    hunt: 1.5,
                    was: Drive::default(),
                    bot: Bot {
                        neat,
                        // Even the clever ones miss one in eight, the others far more.
                        wit: (0.3 + 0.17 * level as f32 + 0.28 * wit).min(0.88),
                        rude,
                        lane: d,
                        idea: 1.,
                        whim: 0.,
                        wait: 0.,
                        stuck: 0.,
                        pep: 1.,
                    },
                }
            })
            .collect();
        Race {
            balls: vec![0.; track.balls.len()],
            track,
            karts,
            shots: vec![],
            order: (0..KARTS).collect(),
            news: vec![],
            think: [THINK[level]; 2],
            pace: 1.,
            t: 0.,
            clock: 0.,
            rest: 0.,
            level,
            rev: [0.; 2],
            rng,
        }
    }
    /// The kart of a player.
    pub fn of(&self, i: usize) -> Option<usize> {
        self.karts.iter().position(|c| c.human == Some(i))
    }
    /// Place in the race, 0 is the first.
    pub fn rank(&self, k: usize) -> usize {
        self.order.iter().position(|&o| o == k).unwrap_or(0)
    }
    /// Laps that are complete.
    pub fn lap(&self, k: usize) -> usize {
        ((self.karts[k].run / self.track.len).max(0.) as usize).min(LAPS)
    }
    pub fn asks(&self, i: usize) -> Option<Ask> {
        self.karts[self.of(i)?].ask
    }
    /// This one drives around the questions, so everybody is after it.
    pub fn hunted(&self, k: usize) -> bool {
        let c = &self.karts[k];
        c.human.is_some() && c.shy >= SHY && c.ask.is_none() && c.done.is_none()
    }
    /// An answer of this player counts now.
    pub fn open(&self, i: usize) -> bool {
        self.asks(i).is_some_and(|q| q.age >= GUARD)
    }
    pub fn late(&self, i: usize) -> bool {
        self.asks(i).is_some_and(|q| q.left <= 0.)
    }
    pub fn over(&self) -> bool {
        self.rest > 4.
    }
    /// Before the start: gas in the last moment gives a flying start.
    pub fn rev(&mut self, drive: [Drive; 2], dt: f32) {
        self.clock += dt;
        for i in 0..2 {
            self.rev[i] = if drive[i].gas { self.rev[i] + dt } else { 0. }
        }
    }
    fn say(&mut self, k: usize, what: News) {
        // Without a painter nobody reads the news.
        if self.news.len() < 99 {
            self.news.push((k, what))
        }
    }
    pub fn advance(&mut self, drive: [Drive; 2], dt: f32) {
        // A frame without time would start the race again and again.
        if dt <= 0. {
            return;
        }
        self.clock += dt;
        let n = (dt * 60.).ceil().max(1.);
        for _ in 0..n as usize {
            self.step(drive, dt / n)
        }
    }
    fn step(&mut self, drive: [Drive; 2], dt: f32) {
        if self.t == 0. {
            self.launch()
        }
        // The world only waits when that holds up nobody.
        let mut racing = self.karts.iter().filter(|c| c.human.is_some());
        let busy = |c: &Kart| c.ask.is_some() || c.done.is_some();
        let think = racing.all(busy)
            && self
                .karts
                .iter()
                .any(|c| c.human.is_some() && c.ask.is_some());
        ease(&mut self.pace, if think { SLOW } else { 1. }, dt * 9.);
        let world = dt * self.pace;
        self.t += world;
        for b in &mut self.balls {
            *b = (*b - world).max(0.)
        }
        for k in 0..KARTS {
            let c = &mut self.karts[k];
            let mut own = world;
            if let Some(q) = &mut c.ask {
                // A player thinks in real seconds, a rival in those of the world.
                let real = if c.human.is_some() { dt } else { world };
                q.age += real;
                q.left = (q.left - real).max(0.);
                own = dt * self.pace.min(if c.human.is_some() { OWN } else { 0.75 });
                let plan = q.plan.filter(|p| q.age >= p.0);
                if let Some((_, right)) = plan {
                    self.answer(k, right)
                }
            }
            let c = &self.karts[k];
            let d = match c.human {
                Some(i) if c.ask.is_none() && c.done.is_none() => Drive {
                    gas: drive[i].gas || c.roll > 0.,
                    // X was the answer just now, not the brake.
                    brake: drive[i].brake && c.roll <= 0.,
                    ..drive[i]
                },
                _ => self.pilot(k, own),
            };
            self.drive(k, d, own)
        }
        self.bumps();
        self.hunt(world);
        self.fly(world);
        self.grab();
        let mut order = std::mem::take(&mut self.order);
        order.sort_by(|&a, &b| {
            let key = |k: usize| (self.karts[k].done.unwrap_or(f32::MAX), -self.karts[k].run);
            let (a, b) = (key(a), key(b));
            a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
        });
        self.order = order;
        // Who is far behind may drive on for a while. Nobody has to wait for ever.
        let mut humans = self.karts.iter().filter(|c| c.human.is_some());
        let first = self.karts.iter().filter_map(|c| c.done).reduce(f32::min);
        if humans.all(|c| c.done.is_some()) || first.is_some_and(|f| self.t > f + 60.) {
            self.rest += dt
        }
    }
    fn launch(&mut self) {
        for k in 0..KARTS {
            let c = &self.karts[k];
            let flying = match c.human {
                Some(i) => (0.05..0.9).contains(&self.rev[i]),
                None => self.rng.gen_range(0., 1.) < c.bot.neat * 0.5,
            };
            if flying {
                self.boost(k, 1., 1)
            }
        }
    }
    fn boost(&mut self, k: usize, time: f32, level: usize) {
        let bonus = FIRE.get(level).copied().unwrap_or(PLATE);
        let c = &mut self.karts[k];
        c.bonus = if c.turbo > 0. {
            c.bonus.max(bonus)
        } else {
            bonus
        };
        c.turbo = (c.turbo + time).min(4.);
        c.v = c.v.max(TOP * (1. + bonus * 0.6));
        self.say(k, News::Boost)
    }
    /// Right or wrong, for a player or a rival.
    fn answer(&mut self, k: usize, right: bool) {
        let rank = self.rank(k);
        let first = self.lap(k) == 0;
        let c = &mut self.karts[k];
        if c.ask.take().is_none() {
            return;
        }
        c.roll = 0.9;
        if !right {
            c.streak = 0;
            (c.slide, c.turbo, c.v) = (0., 0., 0.);
            c.down = Some((Down::Boom, 0.));
            c.up = 5.;
            c.air = c.air.max(0.01);
            self.say(k, News::Boom);
            return;
        }
        c.streak += 1;
        let (row, held) = (c.streak, c.item.is_some());
        // A second weapon makes the one in the hand big.
        c.big = row >= BIG || held;
        if row % STAR == 0 {
            (c.item, c.big) = (Some(Item::Star), false)
        } else if !held {
            let group = match rank {
                0 | 1 => 0,
                2 | 3 => 1,
                _ if first => 1,
                _ => 2,
            };
            let luck = LUCK[group];
            let mut n = self.rng.gen_range(0, luck.iter().sum::<u32>());
            let pick = luck.iter().position(|&w| {
                let here = n < w;
                n = n.saturating_sub(w);
                here
            });
            c.item = Some(ITEMS[pick.unwrap_or(0)])
        }
        c.draw = if held { 0.3 } else { DRAW };
        c.bot.wait = self.rng.gen_range(1.5, 6.) * (1.4 - c.bot.rude * 0.7);
        self.say(k, News::Right);
        if row > 1 {
            self.boost(k, 0.5 + 0.2 * row.min(5) as f32, row - 2)
        }
    }
    /// The player in front of the question has chosen.
    pub fn reply(&mut self, i: usize, right: bool) {
        if let Some(k) = self.of(i) {
            self.answer(k, right)
        }
    }
    fn drive(&mut self, k: usize, d: Drive, dt: f32) {
        let track = &self.track;
        let assist = [1., 0.5, 0.2][self.level];
        let c = &mut self.karts[k];
        let mut news = vec![];
        for clock in [
            &mut c.safe,
            &mut c.shield,
            &mut c.star,
            &mut c.slow,
            &mut c.turbo,
            &mut c.roll,
        ] {
            *clock = (*clock - dt).max(0.)
        }
        if c.draw > 0. {
            c.draw -= dt;
            if c.draw <= 0. {
                news.push(News::Ready)
            }
        }
        if let Some((how, t)) = &mut c.down {
            *t += dt;
            if *t >= how.len() {
                c.down = None;
                c.safe = if c.human.is_some() { 3. } else { 2. }
            }
        }
        let here = track.at(c.run);
        let from = c.run;
        let along = here.dir.y.atan2(here.dir.x);
        let grass = c.d.abs() > here.half;
        let flying = c.air > 0.;
        let free = c.down.is_none();
        let steer = if free { d.steer.clamp(-1., 1.) } else { 0. };
        ease(&mut c.wheel, steer, dt * 12.);

        // Jump, slide and the boosts out of it.
        let held = d.slide != [false; 2];
        let fresh = held && c.was.slide == [false; 2];
        let both = d.slide == [true; 2] && c.was.slide != [true; 2] && !fresh;
        if free && fresh && !flying && c.v > 4. {
            c.up = 4.2 + here.slope.max(0.) * c.v;
            c.air = 0.001;
            news.push(News::Jump)
        }
        let mut fire = false;
        if c.slide != 0. {
            c.charge += dt;
            if !held || !free || c.v < 8. {
                fire = c.charge >= RED && free;
                c.slide = 0.
            } else if both && c.chain < 3 {
                // Too early or too late wastes the charge.
                fire = (RED..=FULL).contains(&c.charge);
                if !fire {
                    c.charge = 0.
                }
            }
        } else if held && free && !flying && steer.abs() > 0.25 && c.v > 9. && !fresh {
            c.slide = steer.signum();
            (c.charge, c.chain) = (0., 0)
        }
        let chain = c.chain;
        if fire {
            c.charge = 0.;
            c.chain += 1
        }
        ease(&mut c.lean, c.slide * 0.42 + steer * 0.1, dt * 9.);

        // Speed.
        let mut top = TOP * c.bot.pep;
        if c.turbo > 0. {
            top *= 1. + c.bonus
        } else if grass && !flying && c.star <= 0. {
            top *= 0.62
        }
        if c.star > 0. {
            top *= 1.2
        }
        if c.slow > 0. {
            top *= 0.6
        }
        if c.slide != 0. {
            top *= 0.97
        }
        if !free {
            let stop = if matches!(c.down, Some((Down::Spin, _))) {
                1.8
            } else {
                4.
            };
            ease(&mut c.v, 0., dt * stop)
        } else if d.brake {
            c.v = (c.v - 30. * dt).max(-6.)
        } else if d.gas || c.turbo > 0. {
            if c.v < top {
                c.v = (c.v + 17. * (1.15 - c.v / top).clamp(0.12, 1.) * dt).min(top)
            } else {
                c.v = (c.v - 9. * dt).max(top)
            }
        } else {
            c.v -= c.v.signum() * (7. * dt).min(c.v.abs())
        }
        if !flying {
            c.v -= here.slope * 5. * dt
        }

        // Direction.
        let grip = (c.v.abs() / 8.).min(1.) * c.v.signum();
        let rate = if c.slide != 0. {
            c.slide * (SWING + SWAY * steer * c.slide)
        } else {
            steer * TURN * grip * if flying { 0.5 } else { 1. }
        };
        c.yaw += rate * dt;
        let off = wrap(along - c.yaw);
        if c.human.is_some() && free && c.slide == 0. && off.abs() < 0.9 && c.v > 3. {
            c.yaw += off * assist * (1. - steer.abs()) * 1.6 * dt
        }
        // Only a nose that points ahead ends it, or every hairpin and wall would start it again.
        let far = if c.lost > 0. { 1. } else { 2. };
        let back = off.abs() > far && c.done.is_none();
        c.lost = if back { c.lost + dt } else { 0. };
        // Nobody wants to drive the wrong way for long.
        if c.lost > 3.5 {
            c.yaw += off.signum() * 3. * dt
        }
        c.at += (Vec2::from_angle(c.yaw) * c.v + c.push) * dt;
        c.push *= (1. - 6. * dt).max(0.);
        c.spin += c.v * dt / 0.34;

        // Where that is on the track, and the barrier.
        let (s, mut side) = track.near(c.at, c.run);
        let lap = c.run.div_euclid(track.len);
        c.run += track.gap(c.run, s);
        let now = track.at(c.run);
        let edge = now.half + SIDE - 0.9;
        if side.abs() > edge {
            let out = side.signum();
            // Only sideways: put back on the very spot, a kart never gets past a joint of the road.
            c.at -= now.right * (side - out * edge);
            side = out * edge;
            let into = Vec2::from_angle(c.yaw).dot(now.right) * out * c.v.signum();
            if into > 0. {
                let way = now.dir.y.atan2(now.dir.x);
                // Who is lost gets turned around here too, or the barrier would hold it for ever.
                let goal = if wrap(way - c.yaw).abs() < PI / 2. || c.lost > 3.5 {
                    way
                } else {
                    way + PI
                };
                c.yaw += wrap(goal - c.yaw) * (dt * 9.).min(1.);
                if into > 0.3 && c.v.abs() > 9. {
                    news.push(News::Bump);
                    c.v *= 1. - 0.45 * into;
                    (c.turbo, c.slide) = (0., 0.)
                }
            }
        }
        c.d = side;
        // A few metres behind a row it is clear that nobody took a ball.
        let past = |run: f32, x: f32| (run - x - 4.).div_euclid(track.len);
        let row = track.balls.iter().find(|b| {
            past(c.run, b.x) > past(from, b.x) && past(c.run, b.x) >= 0. && c.run > c.ate + 10.
        });
        // Who was hit there, or still draws a weapon, could not take one.
        if row.is_some() && c.done.is_none() && free && c.ask.is_none() && c.draw <= 0. {
            c.shy += 1;
            news.push(News::Skip)
        }

        // Up and down.
        let mut leap = None;
        let ground = now.p.y;
        if c.air > 0. {
            c.up -= FALL * dt;
            c.y += c.up * dt;
            c.air += dt;
            if c.y <= ground {
                if c.air > 0.25 {
                    news.push(News::Land)
                }
                // A long flight pays when it ends.
                leap = (c.air > HANG && free).then_some(usize::from(c.air > HANG * 1.5));
                (c.y, c.up, c.air) = (ground, now.slope * c.v, 0.)
            }
        } else {
            // The road drops away faster than a kart falls.
            if c.y + c.up * dt - 1.2 * FALL * dt * dt > ground && c.v > 10. {
                c.air = dt;
                c.y += c.up * dt
            } else {
                c.y = ground;
                c.up = now.slope * c.v
            }
        }
        let use_it = d.fire && !c.was.fire && free && c.draw <= 0. && c.item.is_some();
        c.was = d;
        let goal = LAPS as f32 * track.len;
        if c.run >= goal && c.done.is_none() {
            // The very moment, or two in one frame would swap their places behind the line.
            c.done = Some(self.t - dt * (c.run - goal) / (c.run - from).max(0.001));
            (c.ask, c.item) = (None, None);
            news.push(News::Done)
        } else if c.run.div_euclid(track.len) > lap && lap >= 0. && c.done.is_none() {
            news.push(News::Lap)
        }
        for n in news {
            self.say(k, n)
        }
        if fire {
            self.boost(k, 0.7 + 0.2 * chain as f32, chain)
        }
        if let Some(level) = leap {
            self.boost(k, 0.9, level)
        }
        if use_it {
            self.throw(k, d.back)
        }
    }
    fn throw(&mut self, k: usize, back: bool) {
        let rank = self.rank(k);
        let c = &mut self.karts[k];
        let Some(item) = c.item.take() else { return };
        let (big, s, d, v) = (std::mem::take(&mut c.big), c.run, c.d, c.v);
        let shot = |off: f32, side: f32, target, v| Shot {
            kind: item,
            owner: k,
            s: s + off,
            d: d + side,
            age: 0.,
            big,
            target,
            v,
        };
        match item {
            Item::Coconut if back => self.shots.push(shot(-2.5, 0., None, -16.)),
            Item::Coconut => self.shots.push(shot(2.5, 0., None, v.max(0.) + 15.)),
            Item::Rocket if back => self.shots.push(shot(-2.5, 0., None, -30.)),
            Item::Rocket => self.shots.push(shot(2.5, 0., None, v.max(0.) + 32.)),
            Item::Durian => {
                let (off, v) = if back {
                    (-2.4, 0.)
                } else {
                    (2., v.max(0.) + 24.)
                };
                for side in if big { &[-2.2, 0., 2.2][..] } else { &[0.] } {
                    self.shots.push(shot(off, *side, None, v))
                }
            }
            Item::Kite => {
                // A big one comes as a pair, for the next two.
                let next: Vec<usize> = if back {
                    self.order[rank + 1..].to_vec()
                } else {
                    self.order[..rank].iter().rev().copied().collect()
                };
                let (off, v) = if back {
                    (-2., -16.)
                } else {
                    (2., v.max(0.) + 17.)
                };
                for n in 0..1 + usize::from(big) {
                    let to = next.get(n).copied();
                    if n == 0 || to.is_some() {
                        self.shots.push(shot(off, n as f32, to, v))
                    }
                }
            }
            Item::Chili => self.boost(k, if big { 3.2 } else { 1.9 }, 3),
            Item::Thunder => {
                for n in 0..rank {
                    let o = self.order[n];
                    if self.harm(o, k, None) {
                        self.karts[o].slow = if big { 4.5 } else { 3. }
                    }
                }
            }
            Item::Shield => self.karts[k].shield = if big { 30. } else { 10. },
            Item::Star => self.karts[k].star = 6.,
        }
        self.say(k, News::Use(item))
    }
    /// Someone is hit. False if nothing happened to it.
    fn harm(&mut self, k: usize, by: usize, how: Option<Down>) -> bool {
        let c = &mut self.karts[k];
        if c.safe > 0. || c.star > 0. || c.ask.is_some() || c.down.is_some() || c.done.is_some() {
            return false;
        }
        if c.shield > 0. {
            (c.shield, c.safe) = (0., 1.);
            self.say(k, News::Block);
            return false;
        }
        if let Some(how) = how {
            c.down = Some((how, 0.));
            (c.turbo, c.slide) = (0., 0.);
            if how == Down::Tumble {
                c.up = 9.;
                c.air = c.air.max(0.01)
            }
        }
        if by != k {
            self.karts[by].hits += 1
        }
        self.say(k, News::Hit);
        true
    }
    /// Karts are round and push each other aside.
    fn bumps(&mut self) {
        for a in 0..KARTS {
            for b in a + 1..KARTS {
                let gap = self.karts[b].at - self.karts[a].at;
                let far = gap.length();
                if far > 1.9 || (self.karts[a].y - self.karts[b].y).abs() > 1.3 {
                    continue;
                }
                let way = if far > 0.01 { gap / far } else { Vec2::Y };
                for (me, foe, sign) in [(a, b, -1.), (b, a, 1.)] {
                    self.karts[me].at += way * sign * (1.9 - far) / 2.;
                    self.karts[me].push += way * sign * 1.6;
                    self.karts[me].push = self.karts[me].push.clamp_length_max(5.);
                    if self.karts[foe].star > 0. {
                        self.harm(me, foe, Some(Down::Tumble));
                    }
                }
            }
        }
    }
    /// Winning without a single question must not be the easy way, so the rivals share
    /// their weapons against whoever drives around the balls.
    fn hunt(&mut self, dt: f32) {
        for k in 0..KARTS {
            if !self.hunted(k) || self.karts[k].down.is_some() || self.t < PEACE {
                continue;
            }
            self.karts[k].hunt -= dt;
            if self.karts[k].hunt > 0. {
                continue;
            }
            let run = self.karts[k].run;
            let near = (0..KARTS)
                .filter(|&o| {
                    let c = &self.karts[o];
                    c.human.is_none() && c.done.is_none() && c.ask.is_none() && c.down.is_none()
                })
                .map(|o| (run - self.karts[o].run, o))
                .filter(|o| o.0 > -45.)
                .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()));
            let Some((far, o)) = near else { continue };
            self.karts[k].hunt = HUNT[self.level] * self.rng.gen_range(0.8, 1.2);
            let (s, v) = if far > 0. {
                (run - far.min(45.), self.karts[k].v.max(0.) + 17.)
            } else {
                (run - far, -16.)
            };
            self.shots.push(Shot {
                kind: Item::Kite,
                owner: o,
                s,
                d: self.karts[o].d,
                age: 0.,
                big: false,
                target: Some(k),
                v,
            });
            self.say(o, News::Use(Item::Kite))
        }
    }
    /// Moves what was thrown and looks whom it meets.
    fn fly(&mut self, dt: f32) {
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|x| {
            x.age += dt;
            let trap = x.kind == Item::Durian;
            let goal = x.target.filter(|&t| self.karts[t].done.is_none());
            if x.lobbed() {
                x.s += x.v * dt;
                return true;
            }
            if !trap {
                x.s += x.v * dt;
                let reach = if x.kind == Item::Kite { f32::MAX } else { 14. };
                let near = (0..KARTS)
                    .filter(|&k| k != x.owner && goal.is_none_or(|g| g == k))
                    .filter(|&k| goal.is_some() || (self.karts[k].d - x.d).abs() < 3.5)
                    .map(|k| (self.track.gap(x.s, self.karts[k].run) * x.v.signum(), k))
                    .filter(|g| (0. ..reach).contains(&g.0))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((far, k)) = near {
                    let pull = if far < 30. { 4. } else { 1.5 };
                    ease(&mut x.d, self.karts[k].d, dt * pull)
                }
            }
            let at = self.track.place(x.s, x.d);
            let rocket = x.kind == Item::Rocket;
            let mut gone = x.age
                > match x.kind {
                    Item::Durian => 60.,
                    Item::Rocket => 1.8,
                    _ => 7.,
                };
            for k in 0..KARTS {
                let c = &self.karts[k];
                // Its own durian is harmless for a while, so nobody runs into it at once.
                let own = k == x.owner && (!trap || x.age < if x.v > 0. { 3. } else { 1. });
                let size = if x.big && !trap { 2.6 } else { 1.7 };
                if own || at.xz().distance(c.at) > size || (c.y - at.y).abs() > 1.4 {
                    continue;
                }
                // What passes through an untouchable one goes on.
                if c.ask.is_some() || c.down.is_some() || c.done.is_some() {
                    continue;
                }
                gone = true;
                let how = if trap { Down::Spin } else { Down::Tumble };
                self.harm(k, x.owner, Some(how));
            }
            if gone && rocket {
                let wide = if x.big { 1.6 * BLAST } else { BLAST };
                for k in (0..KARTS).filter(|&k| k != x.owner) {
                    // Not through the deck of a bridge.
                    let c = &self.karts[k];
                    if at.distance(vec3(c.at.x, c.y, c.at.y)) < wide {
                        self.harm(k, x.owner, Some(Down::Tumble));
                    }
                }
                self.say(x.owner, News::Blast(at))
            }
            !gone
        });
        self.shots.append(&mut shots)
    }
    fn grab(&mut self) {
        for (n, ball) in self.track.balls.clone().into_iter().enumerate() {
            if self.balls[n] > 0. {
                continue;
            }
            let at = self.track.place(ball.x, ball.y);
            for k in 0..KARTS {
                let c = &self.karts[k];
                let free = c.ask.is_none()
                    && c.down.is_none()
                    && c.done.is_none()
                    && c.draw <= 0.
                    && c.run > c.ate + 20.;
                // The ball may also lie on a bridge above.
                if !free || at.xz().distance(c.at) > 1.7 || (c.y - at.y).abs() > 2.4 {
                    continue;
                }
                self.balls[n] = 0.5;
                let bot = c.bot;
                let (full, plan) = match c.human {
                    Some(i) => (self.think[i], None),
                    None => {
                        let when = self.rng.gen_range(0.9, 3.2) * (1.3 - bot.wit * 0.5);
                        let right = self.rng.gen_range(0., 1.) < bot.wit;
                        (THINK[self.level], Some((when, right)))
                    }
                };
                self.karts[k].ate = self.karts[k].run;
                (self.karts[k].shy, self.karts[k].hunt) = (0, 1.5);
                self.karts[k].ask = Some(Ask {
                    left: full,
                    full,
                    age: 0.,
                    plan,
                });
                self.say(k, News::Ball);
                break;
            }
        }
        for n in 0..self.track.plates.len() {
            let plate = self.track.plates[n];
            for k in 0..KARTS {
                let c = &self.karts[k];
                let on = self.track.gap(plate.x, c.run).abs() < 2.6
                    && (c.d - plate.y).abs() < 2.4
                    && c.air <= 0.
                    && c.down.is_none();
                if on && (c.turbo < 1. || c.bonus < PLATE) {
                    self.boost(k, 1., 3)
                }
            }
        }
    }
    /// Drives a rival, and a player who is thinking or already home.
    fn pilot(&mut self, k: usize, dt: f32) -> Drive {
        let track = &self.track;
        let (c, rank) = (&self.karts[k], self.rank(k));
        let rival = c.human.is_none();
        let mut b = c.bot;
        let half = track.at(c.run).half - 1.1;
        let look = 7. + c.v.max(0.) * 0.42;
        let bend = track.bend(c.run + look);
        b.idea -= dt;
        if !rival {
            // Just stay on the road where the player was.
            b.lane = c.d.clamp(-half, half)
        } else if b.idea <= 0. {
            // Now and then a silly line, straight over the grass.
            let silly = self.rng.gen_range(0., 1.) > 0.72 + 0.26 * b.neat;
            b.idea = self.rng.gen_range(1.2, 4.);
            b.whim = self.rng.gen_range(-1., 1.) * if silly { half + 2.5 } else { 2.4 }
        }
        if rival {
            // The inside of the bend, then what lies ahead.
            let mut lane = (bend * 90.).clamp(-1., 1.) * half * (0.35 + 0.5 * b.neat) + b.whim;
            if b.whim.abs() < 2.4 {
                lane = lane.clamp(-half, half)
            }
            let ahead = |s: f32, far: f32| (4. ..far).contains(&track.gap(c.run, s));
            let nearest = |list: &[Vec2], far: f32, ok: &dyn Fn(usize) -> bool| {
                (0..list.len())
                    .filter(|&n| ahead(list[n].x, far) && ok(n))
                    .map(|n| list[n].y)
                    .min_by(|a, b| (a - c.d).abs().total_cmp(&(b - c.d).abs()))
            };
            if let Some(d) = nearest(&track.plates, 30., &|_| b.neat > 0.45) {
                lane = d
            }
            if c.item.is_none() || b.rude < 0.6 {
                if let Some(d) = nearest(&track.balls, 34., &|n| self.balls[n] <= 0.4) {
                    lane = d
                }
            }
            let trap = self
                .shots
                .iter()
                .find(|x| x.kind == Item::Durian && ahead(x.s, 20.) && (x.d - lane).abs() < 2.2);
            // The same one always sees the same durian, or else it would tremble.
            if let Some(x) = trap {
                if (x.s * 7.3 + k as f32 * 2.1).sin().abs() < 0.35 + 0.5 * b.neat {
                    lane = x.d + if x.d > 0. { -3. } else { 3. }
                }
            }
            ease(&mut b.lane, lane, dt * 2.2)
        }
        let to = track.place(c.run + look, b.lane).xz() - c.at;
        let mut steer = wrap(to.y.atan2(to.x) - c.yaw) * 2.8;
        if c.slide != 0. {
            // The same turn, out of a kart that already swings around.
            steer = (steer * TURN - c.slide * SWING) / SWAY
        }
        let steer = steer.clamp(-1., 1.);
        let sharp = (0..4)
            .map(|n| track.bend(c.run + c.v.max(0.) * 0.22 * n as f32).abs())
            .fold(0., f32::max);
        let safe = TURN * 0.92 / sharp.max(1e-3);
        let sliding = if c.slide != 0. {
            // Until the bend is over, or the boost would throw it out.
            (bend * c.slide).max(track.bend(c.run) * c.slide) > 0.012 && c.charge < 2.4
        } else {
            // The button stays down through the hop, or nothing but the hop comes of it.
            let hold = c.air <= 0. || c.was.slide[0];
            rival && bend.abs() > 0.03 && steer * bend > 0. && c.v > 15. && hold
        };
        // Weapons wait for a good moment.
        let mut fire = false;
        let mut back = false;
        if rival && c.item.is_some() && c.draw <= 0. && self.t > PEACE {
            b.wait -= dt;
            let far = |o: usize| track.gap(c.run, self.karts[o].run);
            let close = |from: f32, to: f32| {
                (0..KARTS)
                    .any(|o| o != k && (from..to).contains(&far(o)) && self.karts[o].safe <= 0.)
            };
            let ahead = match c.item {
                Some(Item::Coconut) => close(5., 32.),
                Some(Item::Durian) => close(14., 24.),
                Some(Item::Kite) => rank > 0 && close(4., 90.),
                Some(Item::Rocket) => close(7., 50.),
                Some(Item::Chili) => sharp < 0.02,
                Some(Item::Thunder) => rank > 1,
                _ => true,
            };
            let behind = match c.item {
                Some(Item::Durian) => close(-24., -4.),
                Some(Item::Coconut) => close(-20., -5.),
                Some(Item::Kite | Item::Rocket) => close(-30., -6.),
                _ => false,
            };
            // A durian waits behind by nature, the others fly ahead.
            back = behind && (!ahead || c.item == Some(Item::Durian));
            // A weapon nobody can use well is thrown away in the end.
            fire = b.wait <= 0. && (ahead || back || b.wait < -9.)
        }
        // Who stands against something for long gets put back on the road.
        b.stuck = if c.v.abs() < 2.5 && c.down.is_none() && self.t > 2. {
            b.stuck + dt
        } else {
            0.
        };
        if rival {
            b.pep = self.pep(k)
        }
        if b.stuck > 1.5 {
            let s = track.at(c.run);
            let (at, yaw) = (track.place(c.run, 0.).xz(), s.dir.y.atan2(s.dir.x));
            let c = &mut self.karts[k];
            (c.at, c.yaw, c.v) = (at, yaw, 6.);
            b.stuck = 0.
        }
        let v = self.karts[k].v;
        self.karts[k].bot = b;
        Drive {
            steer,
            gas: v < safe,
            brake: v > safe * 1.3,
            slide: [sliding, false],
            fire,
            back,
        }
    }
    /// What a rival would do in the seat of a player, for tests and previews.
    pub fn auto(&mut self, k: usize, dt: f32) -> Drive {
        let who = self.karts[k].human.take();
        let d = self.pilot(k, dt);
        (self.karts[k].human, self.karts[k].bot.pep) = (who, 1.);
        d
    }
    /// Speed of a rival. Far ahead it takes its time, far behind it hurries.
    fn pep(&self, k: usize) -> f32 {
        let c = &self.karts[k];
        let runs = || {
            self.karts
                .iter()
                .filter(|c| c.human.is_some())
                .map(|c| c.run)
        };
        let (best, worst) = (
            runs().fold(f32::MIN, f32::max),
            runs().fold(f32::MAX, f32::min),
        );
        let far = if c.run > best {
            c.run - best
        } else {
            (c.run - worst).min(0.)
        };
        let pull = ((far.abs() - 10.) / 60.).clamp(0., 1.) * far.signum();
        // The last stretch is honest.
        let left = 1. - best / (LAPS as f32 * self.track.len);
        let base = [0.88, 0.94, 0.985][self.level] + 0.03 * c.bot.neat;
        // Everyone has better and worse moments.
        let mood = 0.02 * (self.t * 0.21 + k as f32 * 1.7).sin();
        let kind = [0.34, 0.22, 0.14][self.level];
        base + mood - kind * pull * (left * 8.).clamp(0., 1.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokoh::TRACKS;
    fn track() -> Track {
        lane(0)
    }
    /// A real track, or a bean with a hill and a jump while there is none.
    fn lane(k: usize) -> Track {
        Track::load(&crate::bank::root(), TRACKS[k].file).unwrap_or_else(|_| {
            let n = 360;
            let mut text = String::new();
            for i in 0..n {
                let a = i as f32 / n as f32 * 2. * PI;
                let r = 110. + 22. * (3. * a).sin();
                let y = match i {
                    100..=130 => 3. * smooth((i - 100) as f32 / 30.),
                    131..=134 => 3. - 0.75 * (i - 130) as f32,
                    _ => 0.,
                };
                text += &format!("t {} {y} {} 7\n", r * a.cos(), r * a.sin())
            }
            for s in [90., 330., 560.] {
                for d in [-4.5, -1.5, 1.5, 4.5] {
                    text += &format!("k {s} {d}\n")
                }
            }
            Track::read(&(text + "p 200 0\np 640 2\n")).unwrap()
        })
    }
    fn smooth(t: f32) -> f32 {
        t * t * (3. - 2. * t)
    }
    const GAS: Drive = Drive {
        steer: 0.,
        gas: true,
        brake: false,
        slide: [false; 2],
        fire: false,
        back: false,
    };
    #[test]
    fn a_track_is_checked_and_measured() {
        for bad in [
            "",
            "t 1 2 3\n",
            "x 1\n",
            "t a b c d\n",
            "t 0 0 0 7\nk 1 1\n",
            "n 20\n",
            "i 20 Tugu Muda\n",
        ] {
            assert!(Track::read(bad).is_err(), "{bad}")
        }
        for t in (0..TRACKS.len()).map(lane) {
            for n in 0..400 {
                let s = t.len * n as f32 / 400.;
                for d in [-6., 0., 6.] {
                    let p = t.place(s, d);
                    let (s2, d2) = t.near(p.xz(), s + 7.);
                    assert!(
                        t.gap(s, s2).abs() < 1.2 && (d - d2).abs() < 0.5,
                        "{s} {d} {s2} {d2}"
                    )
                }
            }
            for (s, side, name) in &t.names {
                assert!((0. ..t.len).contains(s) && side.abs() < 2, "{name}");
                assert!(name.chars().count() < 29, "{name}")
            }
        }
    }
    #[test]
    fn names_come_and_go() {
        let mut t = track();
        t.names = vec![
            (t.len - 10., 0, "Jl. Pemuda".into()),
            (20., -1, "Lawang Sewu".into()),
            (60., -1, "Katedral".into()),
        ];
        let sign = |s, side| t.sign(s, side).map(|(name, seen)| (name, seen == 1.));
        assert_eq!(sign(2., 0), Some(("Jl. Pemuda", true)));
        assert_eq!(sign(t.len - 15., 0), None);
        // A building is named before it comes, also over the start line and a lap later.
        assert_eq!(sign(t.len - 10., -1), Some(("Lawang Sewu", true)));
        assert_eq!(sign(2. * t.len + 21., -1), Some(("Lawang Sewu", false)));
        assert_eq!(sign(30., -1), Some(("Katedral", true)));
        assert_eq!(sign(2., 1), None)
    }
    /// A child at the stick: it mostly steers along the road, uses everything and errs.
    struct Kid {
        dice: RandGenerator,
        now: Drive,
        left: f32,
        skill: f32,
    }
    impl Kid {
        fn new(seed: u64, skill: f32) -> Kid {
            let dice = RandGenerator::new();
            dice.srand(seed);
            Kid {
                dice,
                now: GAS,
                left: 0.,
                skill,
            }
        }
        fn act(&mut self, r: &mut Race, i: usize, dt: f32) -> Drive {
            let Some(k) = r.of(i) else { return GAS };
            let any = |k: &Kid| k.dice.gen_range(0., 1.);
            if r.open(i) && (r.late(i) || any(self) < dt / 3.) {
                let right = !r.late(i) && any(self) < 0.3 + 0.6 * self.skill;
                r.reply(i, right)
            }
            self.left -= dt;
            let auto = r.auto(k, dt);
            if self.left <= 0. {
                self.left = 0.1 + 0.3 * any(self);
                let wild = any(self) > self.skill;
                self.now = Drive {
                    steer: if wild {
                        any(self) * 2. - 1.
                    } else {
                        auto.steer
                    },
                    gas: any(self) < 0.9 + 0.1 * self.skill,
                    brake: wild && any(self) < 0.15,
                    slide: [any(self) < 0.25, any(self) < 0.1],
                    fire: any(self) < 0.3,
                    back: any(self) < 0.4,
                }
            }
            self.now
        }
    }
    fn race(seed: u64, humans: usize, level: usize, skill: [f32; 2]) -> (Race, f32) {
        let hero = [seed as usize % 9, (seed / 9) as usize % 9];
        let lane = lane(seed as usize / 2 % TRACKS.len());
        let mut r = Race::new(lane, &hero[..humans], level, seed);
        let mut kids = [0, 1].map(|i| Kid::new(seed * 2 + i as u64, skill[i]));
        let mut real = 0.;
        while !r.over() {
            let dt = [1. / 60., 1. / 120., 1. / 30., 0.07][seed as usize % 4];
            let d = [0, 1].map(|i| kids[i].act(&mut r, i, dt));
            r.advance(d, dt);
            r.news.clear();
            real += dt;
            for c in &r.karts {
                let edge = r.track.at(c.run).half + SIDE;
                assert!(
                    c.at.is_finite()
                        && c.y.is_finite()
                        && c.yaw.is_finite()
                        && c.d.abs() <= edge
                        && c.v.abs() < 45.,
                    "{seed}: {} {} {}",
                    c.at,
                    c.d,
                    c.v
                )
            }
            assert!(real < 900., "{seed} hangs at {}", r.karts[0].run)
        }
        (r, real)
    }
    #[test]
    fn hundreds_of_races_end() {
        many(240, |seed| {
            let skill = [(seed % 7) as f32 / 6., (seed % 5) as f32 / 4.];
            let (r, _) = race(seed, 1 + seed as usize % 2, seed as usize % 3, skill);
            let mut order = r.order.clone();
            order.sort_unstable();
            assert_eq!(order, (0..KARTS).collect::<Vec<_>>());
            // Most rivals are home, and the first one is first.
            assert!(r.karts.iter().any(|c| c.done.is_some()));
            let times: Vec<_> = r.order.iter().filter_map(|&k| r.karts[k].done).collect();
            assert!(times.windows(2).all(|t| t[0] <= t[1]))
        });
    }
    /// Rivals take every corner of every track, and sliding is worth it there.
    #[test]
    fn rivals_stay_on_the_road() {
        for k in 0..TRACKS.len() {
            let runs = many(8, |seed| {
                let mut r = Race::new(lane(k), &[seed as usize], 2, seed);
                let (mut off, mut bump, mut all) = (0, 0, 0);
                while !r.over() && r.t < 240. {
                    let d = r.auto(3, 1. / 60.);
                    if r.asks(0).is_some_and(|q| q.age > 2.) {
                        r.reply(0, seed % 2 == 0)
                    }
                    r.news.clear();
                    r.advance([d; 2], 1. / 60.);
                    bump += r.news.iter().filter(|n| n.1 == News::Bump).count();
                    for c in r.karts.iter().filter(|c| c.down.is_none()) {
                        all += 1;
                        off += usize::from(c.d.abs() > r.track.at(c.run).half)
                    }
                }
                let first = r
                    .karts
                    .iter()
                    .filter_map(|c| c.done)
                    .fold(f32::MAX, f32::min);
                (
                    off as f32 / all as f32,
                    bump as f32 / 18.,
                    first / LAPS as f32,
                )
            });
            let n = runs.len() as f32;
            let mean = |f: fn(&(f32, f32, f32)) -> f32| runs.iter().map(f).sum::<f32>() / n;
            let (off, bump, lap) = (mean(|r| r.0), mean(|r| r.1), mean(|r| r.2));
            let name = TRACKS[k].name;
            println!(
                "{name}: off {:.1}%, {bump:.1} bumps, {lap:.1} s a lap",
                off * 100.
            );
            assert!(off < 0.08 && bump < 3. && lap < 60., "{name}")
        }
    }
    /// Runs seeds side by side.
    fn many<T: Send>(n: u64, run: impl Fn(u64) -> T + Sync) -> Vec<T> {
        std::thread::scope(|s| {
            let jobs: Vec<_> = (0..8)
                .map(|j| (s, j, &run))
                .map(|(s, j, run)| s.spawn(move || (j..n).step_by(8).map(run).collect::<Vec<_>>()))
                .collect();
            jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
        })
    }
    /// Shows how hard it is: cargo test --release balance -- --ignored --nocapture
    #[test]
    #[ignore]
    fn balance() {
        for level in 0..3 {
            for skill in [0.3, 0.6, 0.9, 1.] {
                let runs = many(64, |s| race(s, 1, level, [skill; 2]));
                let mean = |f: &dyn Fn(&(Race, f32)) -> f32| {
                    runs.iter().map(f).sum::<f32>() / runs.len() as f32
                };
                println!(
                    "level {level} skill {skill}: place {:.1}, {:.0} s, rivals {:.0} s, hits {:.1}",
                    mean(&|r| r.0.rank(3) as f32 + 1.),
                    mean(&|r| r.1),
                    mean(&|r| r.0.karts.iter().filter_map(|c| c.done).sum::<f32>()
                        / r.0.karts.iter().filter(|c| c.done.is_some()).count() as f32),
                    mean(&|r| r.0.karts.iter().map(|c| c.hits as f32).sum()),
                )
            }
        }
    }
    /// A good driver who answers this well, or who drives around every ball.
    fn quizzed(seed: u64, level: usize, wit: Option<f32>) -> Race {
        let track = lane(seed as usize % TRACKS.len());
        let mut r = Race::new(track, &[seed as usize % 9], level, seed);
        let dice = RandGenerator::new();
        dice.srand(seed + 77);
        let dt = 1. / 60.;
        while !r.over() && r.karts[3].done.is_none() {
            let d = r.auto(3, dt);
            if wit.is_none() {
                for n in 0..r.balls.len() {
                    if r.track.gap(r.karts[3].run, r.track.balls[n].x).abs() < 7. {
                        r.balls[n] = r.balls[n].max(0.1)
                    }
                }
            }
            if r.asks(0).is_some_and(|q| q.age > 3.) {
                r.reply(0, dice.gen_range(0., 1.) < wit.unwrap_or(0.))
            }
            r.advance([d; 2], dt);
            r.news.clear()
        }
        r
    }
    /// Shows what the questions are worth: cargo test --release worth -- --ignored --nocapture
    #[test]
    #[ignore]
    fn worth() {
        for level in 0..3 {
            for wit in [
                None,
                Some(0.),
                Some(0.3),
                Some(0.5),
                Some(0.7),
                Some(0.9),
                Some(1.),
            ] {
                let runs = many(200, |s| quizzed(s, level, wit));
                let n = runs.len() as f32;
                let place = runs.iter().map(|r| r.rank(3) as f32 + 1.).sum::<f32>() / n;
                let won = runs.iter().filter(|r| r.rank(3) == 0).count();
                let time = runs.iter().map(|r| r.t).sum::<f32>() / n;
                println!("level {level} {wit:?}: place {place:.2}, won {won}, {time:.0} s")
            }
        }
    }
    /// Puts the player in front of a ball and lets it drive there.
    fn meet(r: &mut Race, who: usize) {
        r.advance([GAS; 2], 0.5);
        let k = r.of(who).unwrap();
        let ball = r.track.balls[0];
        let (p, c) = (r.track.place(ball.x - 4., ball.y), r.track.at(ball.x - 4.));
        let c_yaw = c.dir.y.atan2(c.dir.x);
        let c = &mut r.karts[k];
        (c.at, c.y, c.run, c.d, c.yaw, c.v) = (p.xz(), p.y, ball.x - 4., ball.y, c_yaw, 20.);
        for _ in 0..60 {
            if r.asks(who).is_some() {
                return;
            }
            r.advance([GAS; 2], 1. / 60.)
        }
        panic!("no ball")
    }
    #[test]
    fn the_world_waits_only_when_everyone_thinks() {
        let mut r = Race::new(track(), &[0], 1, 5);
        meet(&mut r, 0);
        assert!(!r.open(0) && r.news.contains(&(3, News::Ball)));
        for _ in 0..60 {
            r.advance([GAS; 2], 1. / 60.)
        }
        assert!(r.open(0) && r.pace < 0.25);
        let left = r.asks(0).unwrap().left;
        assert!((left - 6.).abs() < 0.05, "{left}");
        let mut r = Race::new(track(), &[0, 1], 1, 5);
        meet(&mut r, 1);
        let one = r.asks(0).is_none();
        r.advance([GAS; 2], 0.4);
        assert!(one && (r.asks(0).is_some() || r.pace > 0.99))
    }
    #[test]
    fn wrong_answers_stop_and_right_ones_arm() {
        let mut r = Race::new(track(), &[0], 1, 9);
        meet(&mut r, 0);
        r.reply(0, false);
        assert!(r.karts[3].down == Some((Down::Boom, 0.)) && r.karts[3].item.is_none());
        r.advance([GAS; 2], 1.5);
        assert!(r.karts[3].v < 1. && r.karts[3].down.is_some());
        r.advance([GAS; 2], 2.);
        let c = &r.karts[3];
        assert!(
            c.down.is_none() && c.v > 10.,
            "{:?} {} {}",
            c.down,
            c.v,
            c.d
        );
        for row in 1..=STAR {
            r.karts[3].ask = Some(Ask {
                left: 1.,
                full: 1.,
                age: 1.,
                plan: None,
            });
            r.karts[3].item = None;
            r.reply(0, true);
            let c = &r.karts[3];
            assert_eq!(c.streak, row);
            assert_eq!(c.big, (BIG..STAR).contains(&row));
            assert_eq!(c.item == Some(Item::Star), row == STAR);
            assert!(c.turbo > 0. || row == 1)
        }
        // Nothing harms the star.
        r.karts[3].star = 6.;
        assert!(!r.harm(3, 0, Some(Down::Spin)))
    }
    #[test]
    fn slides_pay() {
        let mut r = Race::new(track(), &[0], 1, 2);
        let mut d = GAS;
        r.advance([GAS; 2], 1.5);
        (d.steer, d.slide) = (1., [true, false]);
        r.advance([d; 2], 0.5);
        assert!(r.karts[3].slide == 1. && r.karts[3].turbo <= 0.);
        r.karts[3].charge = 0.7;
        d.slide = [true; 2];
        r.advance([d; 2], 0.02);
        assert!(r.karts[3].chain == 1 && r.karts[3].turbo > 0.5 && r.karts[3].slide == 1.);
        r.karts[3].charge = 0.7;
        d.slide = [false; 2];
        r.advance([d; 2], 0.02);
        assert!(r.karts[3].slide == 0. && r.karts[3].turbo > 1.2)
    }
    #[test]
    fn every_weapon_does_its_work() {
        let all = ITEMS.into_iter().flat_map(|i| {
            [(false, false), (false, true), (true, false), (true, true)].map(|(b, k)| (i, b, k))
        });
        for (item, big, back) in all {
            let mut r = Race::new(track(), &[0], 1, 3);
            for _ in 0..240 {
                let d = r.auto(3, 1. / 60.);
                r.advance([d; 2], 1. / 60.)
            }
            let s = 200.;
            // Everyone in one line, the player in the middle.
            for k in 0..KARTS {
                let at = s + 12. * (3. - k as f32);
                let (p, c) = (r.track.place(at, 0.), r.track.at(at));
                let yaw = c.dir.y.atan2(c.dir.x);
                let c = &mut r.karts[k];
                (c.at, c.y, c.run, c.d, c.yaw, c.v) = (p.xz(), p.y, at, 0., yaw, 15.);
                (c.safe, c.shield, c.star, c.ask, c.down) = (0., 0., 0., None, None);
                (c.item, c.draw, c.slow, c.turbo) = (None, 0., 0., 0.)
            }
            r.order = (0..3).chain(3..6).collect();
            (r.karts[3].item, r.karts[3].big) = (Some(item), big);
            r.news.clear();
            r.throw(3, back);
            let seen = r.news.contains(&(3, News::Use(item)));
            for _ in 0..200 {
                // Nobody looks out.
                for c in &mut r.karts {
                    (c.bot.lane, c.bot.whim, c.bot.neat) = (0., 0., -0.7)
                }
                let d = r.auto(3, 1. / 60.);
                r.advance([d; 2], 1. / 60.)
            }
            let hit = r.news.iter().filter(|n| n.1 == News::Hit).count();
            let good = match item {
                Item::Thunder => hit > 0,
                Item::Chili => r.news.contains(&(3, News::Boost)),
                Item::Shield => r.karts[3].shield > 5.,
                Item::Star => r.karts[3].star > 1.,
                // Someone on the side where it went is hit.
                _ => r.news.iter().any(|n| n.1 == News::Hit && (n.0 > 3) == back),
            };
            assert!(seen && good, "{item:?} {big} {back} {hit}")
        }
    }
    #[test]
    fn who_drives_around_the_questions_is_hunted() {
        let attacks = |shy: bool| {
            let mut r = Race::new(track(), &[0], 1, 4);
            let (mut hunted, mut kites) = (false, 0);
            while r.t < 60. {
                for b in &mut r.balls {
                    *b = if shy { 1. } else { *b }
                }
                if r.open(0) {
                    r.reply(0, true)
                }
                // With a weapon in hand the pilot would drive around them too.
                r.karts[3].item = None;
                let d = r.auto(3, 1. / 60.);
                let before = r.shots.len();
                r.advance([d; 2], 1. / 60.);
                let new = r.shots.get(before..).unwrap_or_default();
                kites += new.iter().filter(|x| x.target == Some(3)).count();
                hunted |= r.hunted(3)
            }
            (hunted, kites)
        };
        let (shy, brave) = (attacks(true), attacks(false));
        assert!(shy.0 && shy.1 > 2 && shy.1 > brave.1, "{shy:?} {brave:?}");
        // One ball is enough to be left alone again, whatever the answer.
        let mut r = Race::new(track(), &[0], 1, 4);
        r.karts[3].shy = SHY;
        assert!(r.hunted(3));
        meet(&mut r, 0);
        r.reply(0, false);
        assert!(!r.hunted(3))
    }
    #[test]
    fn rivals_are_not_always_right() {
        let (mut right, mut wrong) = (0, 0);
        for seed in 0..20 {
            let mut r = Race::new(track(), &[0], seed as usize % 3, seed);
            for _ in 0..9000 {
                let d = r.auto(3, 1. / 60.);
                r.news.clear();
                r.advance([d; 2], 1. / 60.);
                let count = |w| r.news.iter().filter(|n| n.0 != 3 && n.1 == w).count();
                right += count(News::Right);
                wrong += count(News::Boom)
            }
        }
        let share = right as f32 / (right + wrong) as f32;
        assert!((0.5..0.8).contains(&share) && wrong > 50, "{right} {wrong}")
    }
    /// Puts a kart on the road, rolling along it.
    fn set(r: &mut Race, k: usize, s: f32, d: f32, v: f32) {
        let (p, h) = (r.track.place(s, d), r.track.at(s));
        let c = &mut r.karts[k];
        (c.at, c.y, c.run, c.d, c.v) = (p.xz(), p.y, s, d, v);
        c.yaw = h.dir.y.atan2(h.dir.x)
    }
    /// Steers to the middle of the road ahead, without the help `auto` gives to whoever is stuck.
    fn eyes(r: &Race) -> f32 {
        let c = &r.karts[3];
        let to = r.track.place(c.run + 7. + c.v.max(0.) * 0.42, 0.).xz() - c.at;
        wrap(to.y.atan2(to.x) - c.yaw) * 2.8
    }
    #[test]
    fn every_child_reaches_the_end_of_every_track() {
        // Only gas, anything at all, always left, backwards, nothing, and one that looks.
        many(TRACKS.len() as u64 * 6, |n| {
            let (n, style) = (n as usize / 6, n as usize % 6);
            let what = format!("{} {style}", TRACKS[n].name);
            let dice = RandGenerator::new();
            dice.srand(n as u64);
            let any = |share: f32| dice.gen_range(0., 1.) < share;
            let dt = [1. / 30., 1. / 60., 1. / 120., 0.25][(n + style) % 4];
            let mut r = Race::new(lane(n), &[0, 7][..1 + n % 2], n % 3, n as u64);
            let (mut d, mut real, mut still, mut from) = (GAS, 0., 0., 0.);
            while !r.over() {
                for i in 0..2 {
                    if r.late(i) || r.open(i) && style != 4 && any(dt) {
                        r.reply(i, any(0.5))
                    }
                }
                if any(dt * 4.) {
                    d.steer = [-1., 0., 1.][dice.gen_range(0, 3)];
                    if style == 1 {
                        (d.gas, d.brake, d.slide) = (any(0.7), any(0.2), [any(0.4), any(0.3)]);
                        (d.fire, d.back) = (any(0.3), any(0.5))
                    }
                }
                match style {
                    0 => d.steer = 0.,
                    2 => d.steer = -1.,
                    3 | 4 => (d.gas, d.brake) = (false, style == 3),
                    5 => d.steer = eyes(&r).clamp(-1., 1.),
                    _ => (),
                }
                r.advance([d; 2], dt);
                r.news.clear();
                real += dt;
                assert!(real < 400., "{what}: tidak pernah selesai");
                for c in &r.karts {
                    let h = r.track.at(c.run);
                    let fine = c.at.is_finite() && c.yaw.is_finite() && c.v.abs() < 45.;
                    assert!(
                        fine && c.d.abs() < h.half + SIDE && c.y > h.p.y - 0.6,
                        "{what}"
                    )
                }
                let c = &r.karts[3];
                let free = c.ask.is_none() && c.down.is_none() && c.done.is_none();
                still = if free && (c.run - from).abs() < 3. {
                    still + dt
                } else {
                    0.
                };
                if still == 0. {
                    from = c.run
                }
                let lost = [0, 5].contains(&style) && (still > 3. || c.lost > 6.);
                assert!(!lost && r.shots.len() < 40, "{what}: macet di {}", c.run)
            }
        });
    }
    #[test]
    fn the_wrong_way_ends_soon_even_along_the_wall() {
        many(TRACKS.len() as u64 * 40, |n| {
            let (k, n) = (n as usize / 40, n as usize % 40);
            let mut r = Race::new(lane(k), &[0], 0, 1);
            r.advance([GAS; 2], 0.1);
            r.balls.fill(999.);
            for o in [0, 1, 2, 4, 5] {
                r.karts[o].done = Some(0.)
            }
            let s = r.track.len * n as f32 / 40.;
            let d = r.track.at(s).half * if n % 2 == 0 { 1. } else { -1. };
            set(&mut r, 3, s, d, 10.);
            r.karts[3].yaw += PI;
            r.advance([GAS; 2], 8.);
            assert!(r.karts[3].lost == 0., "{} {s}", TRACKS[k].name)
        });
    }
    #[test]
    fn a_lap_takes_as_long_at_every_frame_rate() {
        let lap = |k: usize, dt: f32| {
            let mut r = Race::new(lane(k), &[0], 1, 5);
            let (mut d, mut clock) = (GAS, 0.);
            while r.karts[3].done.is_none() {
                // The hands decide twenty times a second, whatever the picture does.
                clock -= dt;
                if clock <= 0. {
                    clock += 0.05;
                    let steer = eyes(&r);
                    let c = &r.karts[3];
                    let ahead = |n| r.track.bend(c.run + c.v.max(0.) * 0.22 * n as f32).abs();
                    let safe = TURN * 0.92 / (0..4).map(ahead).fold(1e-3, f32::max);
                    d = Drive {
                        steer: steer.clamp(-1., 1.),
                        gas: c.v < safe,
                        brake: c.v > safe * 1.3,
                        ..GAS
                    }
                }
                // Nobody else on the road, and no questions.
                r.balls.fill(1e9);
                r.karts[3].shy = 0;
                for o in [0, 1, 2, 4, 5] {
                    set(&mut r, o, 0., 0., 0.);
                    r.karts[o].at += 1e4
                }
                r.advance([d; 2], dt);
                r.news.clear();
                assert!(r.t < 400.)
            }
            r.karts[3].done.unwrap() / LAPS as f32
        };
        many(TRACKS.len() as u64, |k| {
            let laps = [30., 60., 120.].map(|fps| lap(k as usize, 1. / fps));
            println!("{} {laps:.2?}", TRACKS[k as usize].name);
            let near = laps.iter().all(|l| (l / laps[1] - 1.).abs() < 0.02);
            assert!(near, "{} {laps:?}", TRACKS[k as usize].name)
        });
    }
    #[test]
    fn who_crosses_the_line_first_stays_first() {
        for dt in [1. / 60., 1. / 120.] {
            let mut r = Race::new(track(), &[0], 0, 5);
            r.advance([GAS; 2], 0.1);
            let goal = LAPS as f32 * r.track.len;
            // The second one is faster, and both arrive within one step.
            for k in 0..KARTS {
                set(&mut r, k, goal - 200. - 20. * k as f32, 0., 10.)
            }
            set(&mut r, 0, goal - 0.05, 0., 15.);
            set(&mut r, 1, goal - 0.2, 3., 28.);
            for _ in 0..60 {
                r.advance([GAS; 2], dt);
                assert_eq!(r.order[..2], [0, 1])
            }
            assert!(r.karts[1].done.is_some())
        }
    }
    #[test]
    fn a_bridge_keeps_things_apart() {
        for (k, low, high) in [(4, 709., 909.), (5, 374., 140.), (7, 629., 442.)] {
            let mut r = Race::new(lane(k), &[0], 0, 5);
            r.advance([GAS; 2], 0.1);
            let (mut a, mut b) = (low, high);
            if r.track.at(a).p.y > r.track.at(b).p.y {
                (a, b) = (b, a)
            }
            for o in 0..KARTS {
                set(&mut r, o, a + 80. + 9. * o as f32, 0., 0.)
            }
            set(&mut r, 1, a - 20., 0., 0.);
            set(&mut r, 3, a, 0., 0.);
            set(&mut r, 2, b, 0., 0.);
            r.karts[1].item = Some(Item::Rocket);
            r.throw(1, false);
            for _ in 0..60 {
                r.fly(1. / 60.)
            }
            let hit = [3, 2].map(|k| r.karts[k].down.is_some());
            assert_eq!(hit, [true, false], "{}", TRACKS[k].name)
        }
        // On Kelok Sembilan balls hang right above the lower road.
        let mut r = Race::new(lane(7), &[0], 0, 5);
        r.advance([GAS; 2], 0.1);
        for s in 600..660 {
            for d in -4..=4 {
                set(&mut r, 3, s as f32, 2. * d as f32, 0.);
                r.grab();
                assert!(r.karts[3].ask.is_none(), "bola dari jalan atas di {s}")
            }
        }
    }
    #[test]
    fn a_frame_without_time_changes_nothing() {
        let mut r = Race::new(track(), &[0], 0, 5);
        for _ in 0..3 {
            r.rev([GAS; 2], 0.2)
        }
        for _ in 0..50 {
            r.advance([GAS; 2], 0.)
        }
        assert!(r.t == 0. && r.karts[3].turbo == 0. && r.news.is_empty())
    }
    #[test]
    fn the_x_of_an_answer_is_no_brake() {
        let speed = |brake: bool| {
            let mut r = Race::new(track(), &[0], 1, 9);
            meet(&mut r, 0);
            r.advance([GAS; 2], 2.);
            r.reply(0, true);
            let d = Drive {
                gas: false,
                brake,
                ..GAS
            };
            r.advance([d; 2], 0.2);
            r.karts[3].v
        };
        assert_eq!(speed(true), speed(false))
    }
}
