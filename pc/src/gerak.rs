//! Poses, moves and the bone matrices behind them. Everything is a function of
//! time, so any instant of a fight can be drawn again. No GPU and no rules here.
use crate::{
    tarung::Act,
    tokoh::{Big, Hero, HEROES},
};
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const BONES: usize = 26;
/// Distance between the two fighters while they wait.
pub const GAP: f32 = 2.3;
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
trait Mix: Copy {
    fn mix(self, to: Self, t: f32) -> Self;
}
impl Mix for f32 {
    fn mix(self, to: f32, t: f32) -> f32 {
        self + (to - self) * t
    }
}
impl Mix for Vec3 {
    fn mix(self, to: Vec3, t: f32) -> Vec3 {
        self + (to - self) * t
    }
}
impl<T: Mix, const N: usize> Mix for [T; N] {
    fn mix(self, to: Self, t: f32) -> Self {
        std::array::from_fn(|i| self[i].mix(to[i], t))
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Plain,
    Dizzy,
    Glad,
}
/// Where the joints are, facing +x. Pairs hold left (-z) before right.
#[derive(Clone, Copy)]
pub struct Pose {
    pub hip: Vec3,
    pub chest: Vec3,
    pub head: Vec3,
    /// Yaw, pitch and roll of chest, hips and head.
    pub tc: Vec3,
    pub tp: Vec3,
    pub th: Vec3,
    pub hand: [Vec3; 2],
    pub foot: [Vec3; 2],
    /// Which way elbows point, seen from the chest. Knees, seen from the hips.
    pub elbow: [Vec3; 2],
    pub knee: [Vec3; 2],
    pub up: [Vec3; 2],
    /// Yaw and pitch of the feet.
    pub fw: [f32; 2],
    pub fq: [f32; 2],
    pub tail: [Vec3; 5],
    pub jaw: f32,
    pub tongue: f32,
    /// Cartoon size of the hands.
    pub big: [f32; 2],
    pub open: bool,
    pub mood: Mood,
}
pub const STAND: Pose = Pose {
    hip: v(-0.04, 0.74, 0.),
    chest: v(0.04, 1.13, 0.),
    head: v(0.16, 1.6, 0.),
    tc: v(-0.35, 0., 0.),
    tp: v(-0.15, 0., 0.),
    th: v(-0.1, -0.03, 0.),
    hand: [v(0.66, 1.2, -0.2), v(0.42, 1.0, 0.38)],
    foot: [v(0.36, 0.1, -0.2), v(-0.36, 0.1, 0.26)],
    elbow: [v(-0.5, -0.8, -0.7), v(-0.5, -0.8, 0.7)],
    knee: [v(0.9, 0.1, -0.35), v(0.9, 0.1, 0.35)],
    up: [Vec3::Y; 2],
    fw: [0.28, -0.7],
    fq: [0.; 2],
    tail: [
        v(-0.3, 0.58, 0.02),
        v(-0.72, 0.32, 0.1),
        v(-1.15, 0.2, -0.02),
        v(-1.55, 0.3, -0.22),
        v(-1.8, 0.52, -0.4),
    ],
    jaw: 0.06,
    tongue: 0.3,
    big: [1.; 2],
    open: false,
    mood: Mood::Plain,
};
impl Pose {
    pub fn mix(&self, to: &Pose, t: f32) -> Pose {
        macro_rules! all {
            ($($f:ident),*) => {
                Pose { $($f: self.$f.mix(to.$f, t),)*
                    open: if t < 0.5 { self.open } else { to.open },
                    mood: if t < 0.5 { self.mood } else { to.mood } }
            };
        }
        all!(
            hip, chest, head, tc, tp, th, hand, foot, elbow, knee, up, fw, fq, tail, jaw, tongue,
            big
        )
    }
    /// The same pose led by the other hand.
    fn flip(self) -> Pose {
        let m = |p: Vec3| v(p.x, p.y, -p.z);
        let turn = |p: Vec3| v(-p.x, p.y, -p.z);
        let swap = |p: [Vec3; 2]| [m(p[1]), m(p[0])];
        Pose {
            tc: turn(self.tc),
            tp: turn(self.tp),
            th: turn(self.th),
            hand: swap(self.hand),
            foot: swap(self.foot),
            elbow: swap(self.elbow),
            knee: swap(self.knee),
            up: swap(self.up),
            fw: [-self.fw[1], -self.fw[0]],
            fq: [self.fq[1], self.fq[0]],
            tail: self.tail.map(m),
            big: [self.big[1], self.big[0]],
            ..self
        }
    }
    fn mood(self, mood: Mood) -> Pose {
        Pose { mood, ..self }
    }
}
fn smooth(t: f32) -> f32 {
    Ease::Both.of(t.clamp(0., 1.))
}
fn turn(e: Vec3) -> Mat3 {
    Mat3::from_rotation_y(e.x) * Mat3::from_rotation_z(e.y) * Mat3::from_rotation_x(e.z)
}
/// A trunk hangs down, shoots out where others show their tongue, and rises with a shout.
/// Its parts turn and keep their length: (length, angle when down, angle when high).
fn trunk(p: &Pose) -> [Vec3; 5] {
    let out = ((p.tongue - 0.3) / 0.5).clamp(0., 1.);
    let up = ((p.jaw - 0.25) / 0.5).clamp(0., 1.);
    let mut a = v(0.34, -0.1, 0.);
    [
        (0.213, -0.719, 0.418),
        (0.193, -1.2, 0.896),
        (0.19, -1.518, 1.363),
        (0.18, -1.231, 1.893),
        (0.161, -0.519, 2.433f32),
    ]
    .map(|(l, down, high)| {
        let (s, c) = ((down + (high - down) * up) * (1. - out)).sin_cos();
        a += v(c, s, 0.) * (l + (0.23 * p.tongue - l) * out);
        a
    })
}
fn bend(a: Vec3, b: Vec3, l: [f32; 2], hint: Vec3) -> Vec3 {
    let d = b - a;
    let far = d.length().max(1e-5);
    let u = d / far;
    let near = far.min((l[0] + l[1]) * 0.999);
    let x = (l[0] * l[0] - l[1] * l[1] + near * near) / (2. * near);
    let y = (l[0] * l[0] - x * x).max(0.).sqrt();
    a + u * (x * far / near) + (hint - u * u.dot(hint)).normalize_or_zero() * y
}
/// Skin matrices for a pose. `rest` holds the matrices the mesh was built with and
/// `len` how far each limb reached. The frames, which have no length, keep the size
/// of the body there. `drag` is wind in the ribbons.
pub fn skin(p: &Pose, hero: &Hero, rest: &[Mat4], len: &[f32], drag: Vec3) -> [Mat4; BONES] {
    let [sw, hw, sy, hy, la, lb, ta, tb] = [0, 1, 2, 3, 6, 9, 12, 15].map(|i| len[i]);
    let r: Vec<Mat3> = rest.iter().map(|m| Mat3::from_mat4(*m)).collect();
    let mut out = [Mat4::IDENTITY; BONES];
    let mut now = [Mat3::IDENTITY; BONES];
    let mut put = |now: &mut [Mat3; BONES], i: usize, m: Mat3, s: Vec3, o: Vec3| {
        now[i] = m;
        let m = Mat4::from_cols(
            (m.x_axis * s.x).extend(0.),
            (m.y_axis * s.y).extend(0.),
            (m.z_axis * s.z).extend(0.),
            o.extend(1.),
        );
        out[i] = m * rest[i].inverse()
    };
    let (c, h, w) = (turn(p.tc), turn(p.tp), turn(p.th));
    put(&mut now, 0, h, Vec3::ONE, p.hip);
    put(&mut now, 1, c, Vec3::ONE, p.chest);
    put(&mut now, 2, w, Vec3::ONE, p.head);
    let jaw = p.head + w * v(-0.02, -0.09, 0.);
    put(
        &mut now,
        3,
        w * Mat3::from_rotation_z(-p.jaw),
        Vec3::ONE,
        jaw,
    );
    // Limbs swing without twisting, which keeps round shoulders round.
    let limb = |now: &[Mat3; BONES], i: usize, up: usize, a: Vec3, b: Vec3| {
        let along = b - a;
        let by = now[up] * r[up].transpose();
        let arc = Quat::from_rotation_arc((by * r[i].x_axis).normalize(), along.normalize());
        (
            Mat3::from_quat(arc) * by * r[i],
            v(along.length() / len[i].max(1e-3), 1., 1.),
        )
    };
    for s in 0..2 {
        let z = s as f32 * 2. - 1.;
        let a = p.chest + c * v(0., sy, z * sw);
        let e = bend(a, p.hand[s], [la, lb], c * p.elbow[s]);
        let k = 4 + 3 * s;
        for (i, up, a, b) in [(k, 1, a, e), (k + 1, k, e, p.hand[s])] {
            let (m, z) = limb(&now, i, up, a, b);
            put(&mut now, i, m, z, a)
        }
        let x = (p.hand[s] - e).normalize();
        let side = x.cross(p.up[s]).normalize_or_zero();
        let m = Mat3::from_cols(x, side.cross(x), side);
        put(&mut now, k + 2, m, Vec3::splat(p.big[s]), p.hand[s]);
        let a = p.hip + h * v(0., hy, z * hw);
        let n = bend(a, p.foot[s], [ta, tb], h * p.knee[s]);
        let k = 10 + 3 * s;
        for (i, up, a, b) in [(k, 0, a, n), (k + 1, k, n, p.foot[s])] {
            let (m, z) = limb(&now, i, up, a, b);
            put(&mut now, i, m, z, a)
        }
        let m = turn(v(p.fw[s], p.fq[s], 0.));
        put(&mut now, k + 2, m, Vec3::ONE, p.foot[s])
    }
    if len[16] > 0. {
        let (root, mut a, line) = if hero.trunk {
            let a = v(0.34, -0.1, 0.);
            (2, p.head + w * a, trunk(p).map(|b| p.head + w * b))
        } else {
            (0, p.hip + h * v(-0.12, -0.06, 0.), p.tail)
        };
        for (i, b) in line.into_iter().enumerate() {
            let up = if i == 0 { root } else { 15 + i };
            let (m, z) = limb(&now, 16 + i, up, a, b);
            put(&mut now, 16 + i, m, z, a);
            a = b
        }
    }
    if len[21] > 0. {
        let low = 0.13 + (p.jaw / 0.15).min(1.) * (0.07 + p.jaw * 0.05);
        let o = p.head + w * v(0.36, -low, 0.02);
        put(&mut now, 21, w, v(p.tongue / len[21], 1., 1.), o)
    }
    let up = hero.belt;
    for k in [22, 24] {
        let mut a = (out[up] * rest[k].w_axis).truncate();
        for i in [k, k + 1] {
            let rested = now[up] * r[up].transpose() * r[i].x_axis;
            let soft = if i == k { 0.7 } else { 1.5 };
            let b = a + (rested + drag * soft).normalize() * len[i];
            let (m, z) = limb(&now, i, up, a, b);
            now[i] = m;
            out[i] = Mat4::from_cols(
                (m.x_axis * z.x).extend(0.),
                m.y_axis.extend(0.),
                m.z_axis.extend(0.),
                a.extend(1.),
            ) * rest[i].inverse();
            a = b
        }
    }
    out
}

/// How the whole body moves: `x` towards the opponent from its own spot, `z` to
/// the camera, `yaw` and `roll` around the middle of the body, `tall` for squash.
#[derive(Clone, Copy)]
pub struct Root {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub roll: f32,
    pub tall: f32,
}
const HOME: Root = Root {
    x: 0.,
    y: 0.,
    z: 0.,
    yaw: 0.,
    roll: 0.,
    tall: 1.,
};
fn at(x: f32) -> Root {
    Root { x, ..HOME }
}
impl Root {
    pub fn mix(&self, to: &Root, t: f32) -> Root {
        Root {
            x: self.x.mix(to.x, t),
            y: self.y.mix(to.y, t),
            z: self.z.mix(to.z, t),
            yaw: self.yaw.mix(to.yaw, t),
            roll: self.roll.mix(to.roll, t),
            tall: self.tall.mix(to.tall, t),
        }
    }
    /// Fighter space to the world. `side` 0 stands left and faces right.
    pub fn place(&self, side: usize) -> Mat4 {
        let d = 1. - side as f32 * 2.;
        // Both turn a little to the camera, less so when they are close.
        let show = 0.42 - 0.24 * (self.x / 0.9).clamp(0., 1.);
        let wide = 1. / self.tall.sqrt();
        Mat4::from_translation(v(d * (self.x - GAP / 2.) + 0.03, self.y, self.z))
            * Mat4::from_scale(v(d, 1., 1.))
            * Mat4::from_rotation_y(-show + self.yaw)
            * Mat4::from_scale(v(wide, self.tall, wide))
            * Mat4::from_translation(v(0., 0.9, 0.))
            * Mat4::from_rotation_z(self.roll)
            * Mat4::from_translation(v(0., -0.9, 0.))
    }
}
#[derive(Clone, Copy)]
enum Ease {
    In,
    Out,
    Both,
    /// Past the mark and back, for things that snap into place.
    Snap,
}
impl Ease {
    fn of(self, t: f32) -> f32 {
        match self {
            Ease::In => t * t,
            Ease::Out => 1. - (1. - t) * (1. - t),
            Ease::Both => t * t * (3. - 2. * t),
            Ease::Snap => {
                let u = t - 1.;
                1. + 2.4 * u * u * u + 1.4 * u * u
            }
        }
    }
}
struct Key {
    t: f32,
    ease: Ease,
    pose: Pose,
    root: Root,
}
pub struct Track(Vec<Key>);
impl Track {
    fn new() -> Self {
        Self(vec![Key {
            t: 0.,
            ease: Ease::Both,
            pose: STAND,
            root: HOME,
        }])
    }
    fn to(&mut self, t: f32, ease: Ease, pose: Pose, root: Root) -> &mut Self {
        let t = t.max(self.0.last().unwrap().t + 0.01);
        self.0.push(Key {
            t,
            ease,
            pose,
            root,
        });
        self
    }
    /// The last key again, `dt` later.
    fn hold(&mut self, dt: f32) -> &mut Self {
        let k = self.0.last().unwrap();
        let (t, p, r) = (k.t + dt, k.pose, k.root);
        self.to(t, Ease::Both, p, r)
    }
    pub fn at(&self, t: f32) -> (Pose, Root) {
        let i = self.0.partition_point(|k| k.t <= t);
        let a = &self.0[i.saturating_sub(1)];
        let Some(b) = self.0.get(i) else {
            return (a.pose, a.root);
        };
        let f = b.ease.of(((t - a.t) / (b.t - a.t)).clamp(0., 1.));
        (a.pose.mix(&b.pose, f), a.root.mix(&b.root, f))
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Limb {
    Left,
    Right,
    Both,
    Kick,
    Head,
    Tail,
    Tongue,
    Feet,
    Belly,
    /// Not a limb at all: something that flew over to the other one.
    Shot,
}
impl Pose {
    pub fn tip(&self, limb: Limb) -> Vec3 {
        let w = turn(self.th);
        match limb {
            Limb::Left => self.hand[0],
            Limb::Right => self.hand[1],
            Limb::Both => (self.hand[0] + self.hand[1]) / 2.,
            Limb::Kick => self.foot[1] + v(0.15, 0.05, 0.),
            Limb::Head => self.head + w * v(0.5, 0.1, 0.),
            Limb::Tail => self.tail[4],
            Limb::Tongue => self.head + w * v(0.36 + 1.15 * self.tongue, -0.2, 0.),
            Limb::Feet => v(0.1, 0.05, 0.),
            Limb::Belly => self.chest.mix(self.hip, 0.6) + v(0.35, 0., 0.),
            Limb::Shot => self.chest,
        }
    }
}
/// A touch the audience must notice.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub t: f32,
    pub who: usize,
    pub limb: Limb,
    /// 0.5 for a tap, 1 for a finishing move, 1.6 for the special one.
    pub size: f32,
    /// Part of the damage that this blow deals. Zero when it misses.
    pub share: f32,
}
/// What a fighter can send over.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shot {
    Egg,
    Durian,
    Sand,
    Water,
    Wind,
    Voice,
}
#[derive(Clone, Copy, Debug)]
pub enum Extra {
    /// Dust under a fighter, 1 for a normal step.
    Dust(f32),
    /// Shock wave on the floor in front of a fighter.
    Wave(f32),
    /// Coloured ribbon behind a limb for some seconds.
    Trail(Limb, f32),
    /// Glow that gathers around a fighter for some seconds.
    Charge(f32),
    /// Stars around the head for some seconds.
    Stars(f32),
    /// Fading copies of a dodging fighter for some seconds.
    Ghost(f32),
    /// Steam out of the ears for some seconds.
    Steam(f32),
    /// Held above the head for some seconds, then thrown to land at the next `Limb::Shot`.
    Toss(Shot, f32),
    /// A stream from a limb to the other one for some seconds.
    Stream(Shot, Limb, f32),
    /// The same stream straight up.
    Fountain(Shot, Limb, f32),
    /// A spirit of the same animal, as high as a house, that copies every move.
    Giant(f32),
    /// Whirlwind around a fighter.
    Twister(f32),
    /// Ball of light above the hands: seconds until it is thrown, hits and bursts.
    Ball(f32, f32, f32),
    /// Nothing but a twinkle is left of a fighter far up in the sky.
    Twinkle(f32),
    /// Little birds around the head.
    Birds(f32),
}
/// One exchange, ready to be played: two tracks and what happens along them.
pub struct Show {
    pub track: [Track; 2],
    pub blows: Vec<Blow>,
    pub extras: Vec<(f32, usize, Extra)>,
    pub sfx: Vec<(f32, &'static str)>,
    /// The moment to slow down and move in.
    pub peak: f32,
    /// Seconds of slow motion after that. Zero only stops for a blink.
    pub slow: f32,
    /// When a beaten fighter comes down.
    pub land: f32,
    pub len: f32,
}
impl Show {
    /// Seconds of the show after `t` real seconds. Everything nearly stops when
    /// the big blow lands, and the rest catches up, so the length stays.
    pub fn clock(&self, t: f32) -> f32 {
        let big = self.blows.iter().map(|b| b.size).fold(0., f32::max);
        let (stop, pace) = if self.slow > 0. {
            (self.slow, 0.3)
        } else {
            (0.16 * big, 0.12)
        };
        let u = t - self.peak - 0.01;
        if stop == 0. || u <= 0. {
            t
        } else if u < stop {
            t - u * (1. - pace)
        } else {
            let left = self.len - self.peak - 0.01;
            let from = self.len - left + stop * pace;
            from + (u - stop) * (left - stop * pace) / (left - stop)
        }
    }
}
struct Dice(u32);
impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as usize % n
    }
}
const CROUCH: Pose = Pose {
    hip: v(-0.12, 0.56, 0.),
    chest: v(0.06, 0.93, 0.),
    head: v(0.26, 1.36, 0.),
    tc: v(-0.3, -0.25, 0.),
    hand: [v(0.3, 0.9, -0.5), v(-0.05, 0.85, 0.55)],
    ..STAND
};
const DASH: Pose = Pose {
    hip: v(-0.02, 0.68, 0.),
    chest: v(0.26, 1.0, 0.),
    head: v(0.5, 1.4, 0.),
    tc: v(-0.2, -0.5, 0.),
    tp: v(0., -0.3, 0.),
    hand: [v(-0.1, 0.95, -0.62), v(-0.25, 0.9, 0.6)],
    foot: [v(0.5, 0.16, -0.2), v(-0.68, 0.24, 0.24)],
    fq: [0.2, -0.8],
    tail: [
        v(-0.38, 0.62, 0.02),
        v(-0.8, 0.62, 0.04),
        v(-1.2, 0.68, 0.),
        v(-1.55, 0.8, -0.06),
        v(-1.8, 0.95, -0.1),
    ],
    jaw: 0.25,
    ..STAND
};
/// Hit from the front: chest folds back, arms fly.
const HURT: Pose = Pose {
    hip: v(-0.1, 0.72, 0.),
    chest: v(-0.24, 1.08, 0.),
    head: v(-0.42, 1.48, 0.),
    tc: v(-0.2, 0.32, 0.),
    th: v(-0.35, 0.2, -0.15),
    hand: [v(0.2, 1.42, -0.66), v(0.32, 1.05, 0.66)],
    foot: [v(0.44, 0.16, -0.2), v(-0.42, 0.1, 0.24)],
    fq: [0.4, 0.],
    jaw: 0.5,
    open: true,
    mood: Mood::Dizzy,
    ..STAND
};
const FLY: Pose = Pose {
    hip: v(0.05, 0.78, 0.),
    chest: v(-0.12, 1.12, 0.),
    head: v(-0.16, 1.58, 0.),
    tc: v(0., 0.3, 0.),
    tp: v(0., 0.3, 0.),
    hand: [v(0.45, 1.5, -0.62), v(0.45, 1.4, 0.64)],
    foot: [v(0.62, 0.5, -0.28), v(0.55, 0.34, 0.3)],
    fq: [0.6, 0.5],
    jaw: 0.55,
    open: true,
    mood: Mood::Dizzy,
    ..STAND
};
/// On its back once the root has rolled by a quarter turn.
const LIE: Pose = Pose {
    hip: v(0., 0.76, 0.),
    chest: v(0., 1.14, 0.),
    head: v(0.12, 1.58, 0.),
    tc: v(0., 0., 0.),
    tp: v(0., 0., 0.),
    th: v(0., -0.25, 0.),
    hand: [v(0.02, 1.3, -0.86), v(0.02, 1.2, 0.88)],
    foot: [v(0.4, 0.34, -0.26), v(0.12, 0.1, 0.32)],
    fq: [0.3, 0.2],
    tail: [
        v(0.0, 0.42, 0.02),
        v(0.05, 0.02, 0.06),
        v(0.08, -0.38, 0.),
        v(0.1, -0.75, -0.1),
        v(0.16, -1.0, -0.2),
    ],
    jaw: 0.3,
    open: true,
    mood: Mood::Dizzy,
    ..STAND
};
pub const DAZED: Pose = Pose {
    hip: v(-0.16, 0.36, 0.),
    chest: v(-0.12, 0.76, 0.),
    head: v(0.0, 1.22, 0.),
    tc: v(-0.1, 0.08, 0.),
    tp: v(0., 0.15, 0.),
    th: v(-0.1, -0.05, 0.12),
    hand: [v(-0.1, 0.3, -0.62), v(-0.05, 0.3, 0.66)],
    foot: [v(0.48, 0.14, -0.3), v(0.44, 0.14, 0.34)],
    fq: [0.7, 0.7],
    tail: [
        v(-0.42, 0.26, 0.02),
        v(-0.82, 0.18, 0.1),
        v(-1.2, 0.16, 0.2),
        v(-1.5, 0.18, 0.4),
        v(-1.65, 0.24, 0.65),
    ],
    jaw: 0.25,
    open: true,
    mood: Mood::Dizzy,
    ..STAND
};
/// The deep bow after a fair fight.
const BOW: Pose = Pose {
    hip: v(-0.18, 0.74, 0.),
    chest: v(0.16, 1., 0.),
    head: v(0.5, 1.16, 0.),
    tc: v(0., -0.85, 0.),
    tp: v(0., -0.4, 0.),
    th: v(0., -0.75, 0.),
    hand: [v(0.2, 0.6, -0.36), v(0.2, 0.6, 0.36)],
    foot: [v(0.06, 0.1, -0.18), v(0.06, 0.1, 0.18)],
    fw: [0.15, -0.15],
    jaw: 0.05,
    open: true,
    mood: Mood::Glad,
    ..STAND
};
/// How far each belly reaches forward, measured on the models.
const FRONT: [f32; 9] = [0.39, 0.51, 0.4, 0.38, 0.47, 0.42, 0.4, 0.49, 0.31];
/// Feet side by side and the face to the public, among friends.
const PAL: Pose = Pose {
    hip: v(0., 0.74, 0.),
    chest: v(0.02, 1.13, 0.),
    head: v(0.08, 1.6, 0.),
    tc: v(0., 0., 0.),
    tp: v(0., 0., 0.),
    th: v(-0.5, 0.05, 0.),
    hand: [v(0.1, 0.78, -0.48), v(0.1, 0.78, 0.5)],
    foot: [v(0.12, 0.1, -0.22), v(-0.08, 0.1, 0.24)],
    jaw: 0.25,
    open: true,
    mood: Mood::Glad,
    ..STAND
};
/// Look at that one!
const POINT: Pose = Pose {
    chest: v(0.1, 1.12, 0.),
    head: v(0.18, 1.58, 0.),
    tc: v(0.3, -0.1, 0.),
    th: v(-0.35, 0.1, 0.),
    hand: [v(0.34, 0.94, -0.16), v(0.95, 1.32, 0.16)],
    foot: [v(0.26, 0.1, -0.24), v(-0.26, 0.1, 0.26)],
    jaw: 0.7,
    ..PAL
};
/// Holding its belly, head back.
const LAUGH: Pose = Pose {
    chest: v(-0.1, 1.1, 0.),
    head: v(-0.14, 1.56, 0.),
    tc: v(0., 0.2, 0.),
    th: v(-0.45, 0.4, 0.),
    hand: [v(0.3, 1.0, -0.28), v(0.3, 0.9, 0.28)],
    elbow: [v(-0.3, 0., -1.), v(-0.3, 0., 1.)],
    open: false,
    jaw: 0.9,
    ..PAL
};
const SHRUG: Pose = Pose {
    chest: v(0.02, 1.16, 0.),
    th: v(-0.5, 0.05, 0.2),
    hand: [v(0.2, 1.06, -0.72), v(0.2, 1.06, 0.72)],
    elbow: [v(-0.2, -1., -0.3), v(-0.2, -1., 0.3)],
    up: [v(0., 0.3, -1.), v(0., 0.3, 1.)],
    big: [1.25; 2],
    mood: Mood::Plain,
    ..PAL
};
/// How each animal sits in a kart: hip forward and up, chest and head forward, head up.
const SEAT: [[f32; 5]; 9] = [
    [-0.27, 0.68, 0.11, 0.27, 0.84],
    [-0.3, 0.72, 0.16, 0.3, 0.88],
    [-0.27, 0.66, 0.1, 0.2, 0.86],
    [-0.27, 0.68, 0.11, 0.25, 0.86],
    [-0.28, 0.69, 0.12, 0.26, 0.86],
    [-0.28, 0.68, 0.12, 0.26, 0.86],
    [-0.27, 0.66, 0.1, 0.22, 0.86],
    [-0.32, 0.74, 0.18, 0.31, 1.06],
    [-0.24, 0.62, 0.1, 0.2, 0.86],
];
/// At the wheel of a kart. `wheel` is where that stands and `turn` how far it is turned.
pub fn drive(hero: usize, wheel: Mat4, turn: f32) -> Pose {
    let [x, y, c, h, up] = SEAT[hero];
    let grip = |z: f32| {
        wheel.transform_point3(Quat::from_rotation_x(turn) * v(-0.085, 0.005, 0.165 * z))
    };
    let mut p = Pose {
        hip: v(x, y, 0.),
        chest: v(x + c, y + 0.37, 0.),
        head: v(x + h, y + up, 0.),
        tc: v(0., -0.15, 0.),
        tp: Vec3::ZERO,
        th: v(0., -0.04, 0.),
        hand: [grip(-1.), grip(1.)],
        foot: [v(0.3, 0.5, -0.4), v(0.3, 0.5, 0.4)],
        fw: [-0.15, 0.15],
        fq: [0.9; 2],
        ..STAND
    };
    match hero {
        // Long tails hang out over the back.
        0 | 3 | 8 => {
            p.tail = [
                v(-0.62, 0.74, 0.),
                v(-0.96, 0.88, 0.02),
                v(-1.3, 0.96, 0.07),
                v(-1.62, 1.03, 0.14),
                v(-1.9, 1.14, 0.22),
            ]
        }
        2 | 6 => p.tp.y = -0.55,
        _ => (),
    }
    p
}
pub const WIN: Pose = Pose {
    hip: v(0., 0.78, 0.),
    chest: v(0.02, 1.18, 0.),
    head: v(0.08, 1.66, 0.),
    tc: v(-0.7, 0., 0.),
    th: v(-0.6, 0.08, 0.),
    hand: [v(0.3, 1.95, -0.5), v(0.34, 1.0, 0.5)],
    foot: [v(0.22, 0.1, -0.22), v(-0.2, 0.1, 0.24)],
    jaw: 0.4,
    mood: Mood::Glad,
    ..STAND
};
/// Light blows, each as wind-up and contact. Any of them may be mirrored.
const LIGHT: [(Limb, Pose, Pose); 5] = [
    (
        Limb::Right,
        Pose {
            tc: v(-0.75, 0., 0.),
            hand: [v(0.5, 1.25, -0.25), v(-0.12, 1.12, 0.5)],
            ..STAND
        },
        Pose {
            hip: v(0.04, 0.7, 0.),
            chest: v(0.2, 1.1, 0.),
            head: v(0.3, 1.55, 0.),
            tc: v(0.7, -0.1, 0.),
            hand: [v(0.28, 1.15, -0.4), v(1.02, 1.34, -0.02)],
            big: [1., 1.25],
            jaw: 0.3,
            ..STAND
        },
    ),
    (
        // Hook from the side.
        Limb::Right,
        Pose {
            tc: v(-0.9, 0., 0.1),
            hand: [v(0.45, 1.2, -0.3), v(0.05, 1.25, 0.82)],
            ..STAND
        },
        Pose {
            hip: v(0., 0.7, 0.),
            chest: v(0.16, 1.1, 0.),
            head: v(0.26, 1.55, 0.),
            tc: v(1., -0.08, -0.1),
            hand: [v(0.15, 1.1, -0.5), v(0.92, 1.42, -0.3)],
            elbow: [v(-0.5, -0.8, -0.7), v(-0.3, 0.2, 1.)],
            big: [1., 1.3],
            jaw: 0.3,
            ..STAND
        },
    ),
    (
        // Uppercut.
        Limb::Right,
        Pose {
            hip: v(-0.04, 0.56, 0.),
            chest: v(0.08, 0.94, 0.),
            head: v(0.2, 1.4, 0.),
            tc: v(-0.7, -0.2, 0.),
            hand: [v(0.5, 1.15, -0.3), v(0.1, 0.55, 0.42)],
            ..STAND
        },
        Pose {
            hip: v(0.08, 0.82, 0.),
            chest: v(0.14, 1.22, 0.),
            head: v(0.14, 1.7, 0.),
            tc: v(0.6, 0.15, 0.),
            hand: [v(0.1, 1.0, -0.5), v(0.74, 1.86, 0.02)],
            foot: [v(0.36, 0.12, -0.2), v(-0.3, 0.16, 0.26)],
            fq: [0., -0.5],
            big: [1., 1.3],
            jaw: 0.35,
            ..STAND
        },
    ),
    (
        Limb::Kick,
        Pose {
            tc: v(-0.5, 0.1, 0.),
            hand: [v(0.35, 1.25, -0.5), v(0., 1.1, 0.55)],
            foot: [v(0.1, 0.1, -0.16), v(0.1, 0.62, 0.3)],
            fq: [0., -0.4],
            ..STAND
        },
        Pose {
            hip: v(0.04, 0.8, 0.),
            chest: v(-0.16, 1.14, 0.),
            head: v(-0.12, 1.6, 0.),
            tc: v(0.2, 0.35, 0.),
            tp: v(0.2, 0.4, 0.),
            hand: [v(0.1, 1.4, -0.62), v(-0.45, 1.1, 0.55)],
            foot: [v(0.02, 0.1, -0.16), v(0.9, 1.1, 0.06)],
            fq: [0., 1.],
            jaw: 0.3,
            ..STAND
        },
    ),
    (
        Limb::Head,
        Pose {
            hip: v(0.02, 0.72, 0.),
            chest: v(-0.12, 1.1, 0.),
            head: v(-0.22, 1.54, 0.),
            tc: v(-0.2, 0.3, 0.),
            hand: [v(0.2, 1.05, -0.55), v(0.2, 0.95, 0.55)],
            ..STAND
        },
        Pose {
            hip: v(0.02, 0.68, 0.),
            chest: v(0.36, 1.02, 0.),
            head: v(0.72, 1.3, 0.),
            tc: v(-0.1, -0.6, 0.),
            th: v(0., -0.35, 0.),
            hand: [v(-0.1, 0.9, -0.62), v(-0.1, 0.85, 0.62)],
            ..STAND
        },
    ),
];
/// How a finishing move leaves the other one.
#[derive(Clone, Copy)]
enum Fall {
    Back,
    Spin,
    Up,
    Flat,
    Roll,
}
const CLAW: Pose = Pose {
    hip: v(-0.06, 0.6, 0.),
    chest: v(-0.08, 1.0, 0.),
    head: v(0.04, 1.46, 0.),
    tc: v(-0.3, 0.2, 0.),
    hand: [v(-0.05, 1.72, -0.55), v(-0.12, 1.66, 0.6)],
    up: [v(0., 0.7, -0.7), v(0., 0.7, 0.7)],
    big: [1.25; 2],
    jaw: 0.5,
    open: true,
    ..STAND
};
const SLASH: Pose = Pose {
    hip: v(0.04, 0.68, 0.),
    chest: v(0.3, 1.02, 0.),
    head: v(0.5, 1.42, 0.),
    tc: v(0.1, -0.4, 0.),
    hand: [v(0.88, 0.92, -0.1), v(0.95, 0.98, 0.12)],
    up: [v(0., 0.7, -0.7), v(0., 0.7, 0.7)],
    foot: [v(0.55, 0.1, -0.2), v(-0.6, 0.12, 0.26)],
    fq: [0., -0.35],
    big: [1.35; 2],
    jaw: 0.6,
    open: true,
    ..STAND
};
/// Arms in, tail straight out behind, for turning on the spot.
const TWIRL: Pose = Pose {
    hip: v(0., 0.72, 0.),
    chest: v(0.06, 1.1, 0.),
    head: v(0.14, 1.56, 0.),
    tc: v(0., -0.1, 0.),
    tp: v(0., 0., 0.),
    hand: [v(0.36, 1.25, -0.36), v(0.36, 1.25, 0.36)],
    foot: [v(0.14, 0.1, -0.2), v(-0.14, 0.1, 0.2)],
    tail: [
        v(-0.4, 0.72, 0.),
        v(-0.82, 0.86, 0.),
        v(-1.22, 1.0, 0.),
        v(-1.6, 1.12, 0.),
        v(-1.92, 1.2, 0.),
    ],
    jaw: 0.3,
    ..STAND
};
const LICK: Pose = Pose {
    hip: v(-0.02, 0.7, 0.),
    chest: v(0.14, 1.06, 0.),
    head: v(0.36, 1.48, 0.),
    tc: v(-0.2, -0.2, 0.),
    th: v(0., 0., 0.),
    hand: [v(0., 0.98, -0.6), v(-0.2, 1., 0.56)],
    jaw: 0.55,
    tongue: 0.95,
    open: true,
    ..STAND
};
/// Curled up in the air.
const TUCK: Pose = Pose {
    hip: v(-0.1, 0.8, 0.),
    chest: v(0.06, 1.14, 0.),
    head: v(0.24, 1.5, 0.),
    tc: v(0., -0.4, 0.),
    tp: v(0., 0.3, 0.),
    th: v(0., -0.2, 0.),
    hand: [v(0.5, 0.95, -0.3), v(0.5, 0.95, 0.3)],
    foot: [v(0.3, 0.5, -0.22), v(0.24, 0.46, 0.24)],
    fq: [-0.4, -0.4],
    ..STAND
};
const SQUASH: Pose = Pose {
    hip: v(-0.06, 0.52, 0.),
    chest: v(0.06, 0.86, 0.),
    head: v(0.2, 1.3, 0.),
    tc: v(0., -0.2, 0.),
    hand: [v(0.4, 0.75, -0.72), v(0.4, 0.75, 0.74)],
    foot: [v(0.26, 0.1, -0.36), v(-0.06, 0.1, 0.38)],
    ..STAND
};
/// Head down, horn first.
const HORN: Pose = Pose {
    hip: v(-0.16, 0.7, 0.),
    chest: v(0.24, 0.96, 0.),
    head: v(0.66, 1.08, 0.),
    tc: v(0., -0.75, 0.),
    tp: v(0., -0.4, 0.),
    th: v(0., -0.5, 0.),
    hand: [v(-0.2, 0.8, -0.58), v(-0.35, 0.9, 0.56)],
    foot: [v(0.42, 0.1, -0.24), v(-0.74, 0.2, 0.26)],
    fq: [0., -0.7],
    ..STAND
};
const REACH: Pose = Pose {
    hip: v(0., 0.76, 0.),
    chest: v(0.02, 1.16, 0.),
    head: v(0.12, 1.62, 0.),
    tc: v(0., 0.1, 0.),
    hand: [v(0.36, 1.8, -0.58), v(0.3, 1.82, 0.6)],
    foot: [v(0.2, 0.36, -0.26), v(-0.1, 0.3, 0.3)],
    fq: [0.2, 0.],
    jaw: 0.4,
    ..STAND
};
const PULL: Pose = Pose {
    hip: v(-0.14, 0.64, 0.),
    chest: v(-0.12, 1.04, 0.),
    head: v(0.06, 1.5, 0.),
    tc: v(-1.1, 0.1, 0.),
    hand: [v(0.62, 1.2, -0.1), v(-0.62, 1.2, 0.5)],
    foot: [v(0.44, 0.1, -0.22), v(-0.48, 0.1, 0.28)],
    big: [1., 1.5],
    ..STAND
};
const PUNCH: Pose = Pose {
    hip: v(0.1, 0.68, 0.),
    chest: v(0.3, 1.06, 0.),
    head: v(0.36, 1.5, 0.),
    tc: v(0.95, -0.2, 0.),
    hand: [v(0., 0.95, -0.6), v(1.12, 1.24, -0.02)],
    foot: [v(0.6, 0.1, -0.22), v(-0.62, 0.14, 0.28)],
    fq: [0., -0.4],
    big: [1., 2.3],
    jaw: 0.5,
    ..STAND
};
const LEAN: Pose = Pose {
    hip: v(-0.2, 0.7, 0.),
    chest: v(-0.1, 1.06, 0.),
    head: v(0.12, 1.44, 0.),
    tc: v(0., -0.35, 0.),
    hand: [v(-0.1, 1.05, -0.74), v(-0.1, 1.05, 0.76)],
    ..STAND
};
const BUMP: Pose = Pose {
    hip: v(0.3, 0.78, 0.),
    chest: v(0.08, 1.14, 0.),
    head: v(-0.02, 1.62, 0.),
    tc: v(0., 0.45, 0.),
    tp: v(0., 0.35, 0.),
    hand: [v(-0.2, 1.2, -0.76), v(-0.2, 1.2, 0.78)],
    foot: [v(0.36, 0.14, -0.26), v(-0.3, 0.16, 0.3)],
    fq: [0.2, -0.6],
    jaw: 0.4,
    ..STAND
};
/// Fists together, shaking with power.
const GATHER: Pose = Pose {
    hip: v(-0.04, 0.6, 0.),
    chest: v(0.02, 0.98, 0.),
    head: v(0.14, 1.42, 0.),
    tc: v(-0.1, -0.12, 0.),
    th: v(-0.3, -0.1, 0.),
    hand: [v(0.42, 1.0, -0.14), v(0.4, 0.96, 0.16)],
    foot: [v(0.3, 0.1, -0.32), v(-0.24, 0.1, 0.36)],
    ..STAND
};
const ROAR: Pose = Pose {
    hip: v(0., 0.72, 0.),
    chest: v(-0.02, 1.14, 0.),
    head: v(0.06, 1.62, 0.),
    tc: v(-0.3, 0.2, 0.),
    th: v(-0.3, 0.25, 0.),
    hand: [v(0.24, 1.3, -0.8), v(0.2, 1.26, 0.84)],
    foot: [v(0.32, 0.1, -0.34), v(-0.26, 0.1, 0.38)],
    jaw: 0.75,
    ..STAND
};
/// Shouting with stiff arms, for one who let the time run out.
const YELL: Pose = Pose {
    hip: v(0., 0.72, 0.),
    chest: v(0.12, 1.1, 0.),
    head: v(0.3, 1.54, 0.),
    tc: v(0., -0.15, 0.),
    tp: v(0., 0., 0.),
    th: v(0., 0.15, 0.),
    hand: [v(-0.12, 0.72, -0.66), v(-0.12, 0.72, 0.68)],
    foot: [v(0.14, 0.1, -0.26), v(-0.14, 0.1, 0.28)],
    jaw: 0.9,
    ..STAND
};
/// Arms folded and the chin up.
const POUT: Pose = Pose {
    hip: v(0., 0.74, 0.),
    chest: v(-0.04, 1.14, 0.),
    head: v(0., 1.6, 0.),
    tc: v(0., 0.1, 0.),
    tp: v(0., 0., 0.),
    th: v(0.2, 0.35, 0.),
    hand: [v(0.4, 1.1, 0.14), v(0.44, 1.0, -0.14)],
    foot: [v(0.12, 0.1, -0.2), v(-0.08, 0.1, 0.24)],
    ..STAND
};
/// Low stance of pencak silat, one open hand in front and one above.
const SILAT: Pose = Pose {
    hip: v(-0.04, 0.5, 0.),
    chest: v(0.02, 0.9, 0.),
    head: v(0.12, 1.36, 0.),
    tc: v(-0.5, 0., 0.),
    hand: [v(0.66, 0.84, -0.42), v(-0.1, 1.55, 0.6)],
    foot: [v(0.5, 0.1, -0.34), v(-0.5, 0.1, 0.36)],
    open: true,
    ..STAND
};
/// Wide and low, hands on the knees.
const SUMO: Pose = Pose {
    hip: v(-0.04, 0.54, 0.),
    chest: v(0.06, 0.94, 0.),
    head: v(0.18, 1.4, 0.),
    tc: v(0., -0.2, 0.),
    tp: v(0., 0., 0.),
    th: v(0., 0.1, 0.),
    hand: [v(0.3, 0.66, -0.5), v(0.3, 0.66, 0.5)],
    foot: [v(0.1, 0.1, -0.52), v(0.1, 0.1, 0.52)],
    knee: [v(0.5, 0.2, -0.9), v(0.5, 0.2, 0.9)],
    fw: [0.6, -0.6],
    ..STAND
};
/// One leg high before it comes down.
const STOMP: Pose = Pose {
    hip: v(0., 0.68, -0.16),
    chest: v(0.04, 1.06, -0.3),
    head: v(0.12, 1.5, -0.4),
    tc: v(0., -0.05, 0.3),
    hand: [v(0.24, 0.72, -0.62), v(0.3, 0.98, 0.36)],
    foot: [v(0.06, 0.1, -0.3), v(0.16, 0.72, 0.66)],
    jaw: 0.3,
    ..SUMO
};
/// Something heavy held up high, a little behind the head.
const HOLD: Pose = Pose {
    hip: v(-0.04, 0.7, 0.),
    chest: v(-0.14, 1.12, 0.),
    head: v(-0.04, 1.58, 0.),
    tc: v(0., 0.25, 0.),
    hand: [v(-0.06, 1.98, -0.22), v(-0.06, 1.98, 0.22)],
    jaw: 0.35,
    open: true,
    ..STAND
};
const HURL: Pose = Pose {
    hip: v(0.06, 0.68, 0.),
    chest: v(0.24, 1.06, 0.),
    head: v(0.38, 1.5, 0.),
    tc: v(0., -0.35, 0.),
    hand: [v(0.86, 1.34, -0.2), v(0.86, 1.34, 0.2)],
    foot: [v(0.5, 0.1, -0.2), v(-0.5, 0.14, 0.26)],
    fq: [0., -0.4],
    jaw: 0.6,
    open: true,
    ..STAND
};
/// Bent over with the back to the other one, for digging and hind kicks.
const SCRATCH: Pose = Pose {
    hip: v(0.02, 0.68, 0.),
    chest: v(0.32, 0.92, 0.),
    head: v(0.58, 1.24, 0.),
    tc: v(0., -0.6, 0.),
    tp: v(0., -0.2, 0.),
    th: v(0., -0.2, 0.),
    hand: [v(0.1, 0.95, -0.78), v(0.1, 0.95, 0.78)],
    foot: [v(0.12, 0.1, -0.2), v(0.12, 0.1, 0.2)],
    open: true,
    ..STAND
};
const PLANT: Pose = Pose {
    hip: v(0., 0.62, 0.),
    chest: v(0.36, 0.72, 0.),
    head: v(0.66, 0.98, 0.),
    tc: v(0., -1., 0.),
    tp: v(0., -0.4, 0.),
    th: v(0., -0.2, 0.),
    hand: [v(0.56, 0.14, -0.24), v(0.56, 0.14, 0.24)],
    foot: [v(-0.16, 0.1, -0.2), v(-0.16, 0.1, 0.2)],
    ..STAND
};
const BUCK: Pose = Pose {
    hip: v(-0.06, 0.92, 0.),
    chest: v(0.32, 0.72, 0.),
    head: v(0.62, 0.84, 0.),
    tp: v(0., -0.9, 0.),
    foot: [v(-0.92, 1.16, -0.16), v(-0.92, 1.16, 0.16)],
    fq: [-1.5, -1.5],
    jaw: 0.5,
    ..PLANT
};
const BELLOW: Pose = Pose {
    hip: v(0., 0.7, 0.),
    chest: v(0.2, 1.06, 0.),
    head: v(0.44, 1.5, 0.),
    tc: v(0., -0.2, 0.),
    th: v(0., 0.12, 0.),
    hand: [v(-0.2, 1.12, -0.8), v(-0.2, 1.12, 0.8)],
    foot: [v(0.44, 0.1, -0.3), v(-0.36, 0.1, 0.34)],
    jaw: 0.95,
    open: true,
    ..STAND
};
/// Hands joined above the head, and where they come down.
const LIFT: Pose = Pose {
    hip: v(0., 0.8, 0.),
    chest: v(-0.06, 1.2, 0.),
    head: v(0.08, 1.66, 0.),
    tc: v(0., 0.25, 0.),
    hand: [v(-0.1, 2.06, -0.1), v(-0.1, 2.06, 0.1)],
    foot: [v(0.24, 0.3, -0.24), v(-0.16, 0.24, 0.28)],
    big: [1.4; 2],
    jaw: 0.4,
    ..STAND
};
const SMASH: Pose = Pose {
    hip: v(-0.02, 0.58, 0.),
    chest: v(0.28, 0.92, 0.),
    head: v(0.46, 1.32, 0.),
    tc: v(0., -0.55, 0.),
    hand: [v(0.96, 1.02, -0.1), v(0.96, 1.02, 0.1)],
    foot: [v(0.46, 0.1, -0.3), v(-0.42, 0.1, 0.34)],
    big: [1.8; 2],
    jaw: 0.6,
    ..STAND
};
/// The same, down to the floor.
const SLAM: Pose = Pose {
    hip: v(-0.06, 0.5, 0.),
    chest: v(0.28, 0.74, 0.),
    head: v(0.56, 1.08, 0.),
    tc: v(0., -0.85, 0.),
    hand: [v(0.92, 0.34, -0.1), v(0.92, 0.34, 0.1)],
    ..SMASH
};
/// Both arms to one side, one foot up.
const SWAY: Pose = Pose {
    chest: v(0.04, 1.13, -0.08),
    head: v(0.16, 1.6, -0.2),
    tc: v(0., 0.05, 0.22),
    th: v(0., 0.1, 0.16),
    hand: [v(0.1, 1.86, -0.72), v(0.1, 1.8, 0.2)],
    foot: [v(0.1, 0.1, -0.28), v(0.02, 0.2, 0.3)],
    jaw: 0.4,
    ..STAND
};
/// Arms straight out like a spinning top.
const TOP: Pose = Pose {
    hip: v(0., 0.74, 0.),
    chest: v(0., 1.13, 0.),
    head: v(0.08, 1.6, 0.),
    tc: v(0., 0., 0.),
    tp: v(0., 0., 0.),
    hand: [v(0., 1.2, -0.92), v(0., 1.2, 0.92)],
    foot: [v(0.12, 0.1, -0.16), v(-0.12, 0.1, 0.16)],
    big: [1.4; 2],
    tail: TWIRL.tail,
    ..STAND
};
/// Horns near the floor, and thrown up.
const DIP: Pose = Pose {
    hip: v(-0.12, 0.58, 0.),
    chest: v(0.24, 0.84, 0.),
    head: v(0.6, 0.86, 0.),
    ..HORN
};
const TOSS: Pose = Pose {
    hip: v(0.04, 0.8, 0.),
    chest: v(0.12, 1.18, 0.),
    head: v(0.24, 1.7, 0.),
    tc: v(0., 0.3, 0.),
    tp: v(0., 0.1, 0.),
    th: v(0., 0.7, 0.),
    fq: [-0.4, -0.5],
    jaw: 0.4,
    ..HORN
};
/// Arms as wings: gliding, lifted, pressed down.
const GLIDE: Pose = Pose {
    hip: v(0., 0.78, 0.),
    chest: v(0.08, 1.16, 0.),
    head: v(0.2, 1.62, 0.),
    tc: v(0., -0.15, 0.),
    tp: v(0., -0.3, 0.),
    hand: [v(-0.06, 1.42, -1.02), v(-0.06, 1.42, 1.02)],
    foot: [v(-0.1, 0.42, -0.18), v(-0.16, 0.4, 0.18)],
    fq: [-0.7, -0.7],
    open: true,
    ..STAND
};
const RAISE: Pose = Pose {
    hand: [v(-0.1, 1.9, -0.8), v(-0.1, 1.9, 0.8)],
    foot: STAND.foot,
    fq: [0.; 2],
    ..GLIDE
};
const PRESS: Pose = Pose {
    chest: v(0.16, 1.1, 0.),
    head: v(0.32, 1.55, 0.),
    hand: [v(0.7, 0.98, -0.42), v(0.7, 0.98, 0.42)],
    foot: STAND.foot,
    fq: [0.; 2],
    jaw: 0.4,
    ..GLIDE
};
const TALONS: Pose = Pose {
    hip: v(0.1, 0.8, 0.),
    chest: v(-0.16, 1.12, 0.),
    head: v(-0.06, 1.58, 0.),
    tc: v(0., 0.4, 0.),
    tp: v(0., 0.6, 0.),
    hand: [v(-0.3, 1.72, -0.8), v(-0.3, 1.72, 0.8)],
    foot: [v(0.82, 0.86, -0.16), v(0.9, 0.92, 0.16)],
    fq: [0.9, 0.9],
    jaw: 0.6,
    open: true,
    ..STAND
};
/// Flying kick.
const KICK: Pose = Pose {
    hip: v(0.02, 0.8, 0.),
    chest: v(-0.22, 1.1, 0.),
    head: v(-0.18, 1.56, 0.),
    tc: v(0.2, 0.4, 0.),
    tp: v(0.2, 0.5, 0.),
    hand: [v(0.05, 1.4, -0.62), v(-0.55, 1.1, 0.5)],
    foot: [v(-0.04, 0.55, -0.2), v(0.96, 1.02, 0.05)],
    fq: [-0.5, 1.1],
    jaw: 0.4,
    ..STAND
};
/// Seconds that something thrown is in the air.
const FLIGHT: f32 = 0.3;
/// Seconds each finishing move needs to get going.
fn need(how: Big) -> f32 {
    match how {
        Big::Slash => 0.46,
        Big::Whip => 0.54,
        Big::Lick => 0.5,
        Big::Pounce | Big::Ram => 0.78,
        Big::Quake | Big::Spin | Big::Hammer | Big::Mule => 0.66,
        Big::Palm | Big::Hook | Big::Kick => 0.6,
        Big::Belly => 0.52,
        Big::Roar => 0.74,
        Big::Egg | Big::Throw | Big::Spray | Big::Zigzag => 0.8,
        Big::Sand | Big::Gust => 0.84,
        Big::Dive => 0.9,
    }
}
struct Stage {
    show: Show,
    dice: Dice,
}
impl Stage {
    fn new(seed: u32, len: f32) -> Self {
        Self {
            show: Show {
                track: [Track::new(), Track::new()],
                blows: vec![],
                extras: vec![],
                sfx: vec![],
                peak: len / 2.,
                slow: 0.,
                land: len,
                len,
            },
            dice: Dice(seed.wrapping_mul(2654435761) | 1),
        }
    }
    fn blow(&mut self, t: f32, who: usize, limb: Limb, size: f32, share: f32) {
        self.show.blows.push(Blow {
            t,
            who,
            limb,
            size,
            share,
        });
        let hit = ["pukul1", "pukul2", "pukul3"][self.dice.roll(3)];
        self.show
            .sfx
            .push((t, if share > 0. { hit } else { "ayun" }))
    }
    fn add(&mut self, t: f32, who: usize, e: Extra) {
        self.show.extras.push((t, who, e))
    }
    fn sound(&mut self, t: f32, name: &'static str) {
        self.show.sfx.push((t, name))
    }
    /// One light blow by `who` at time `t`, standing at `x`.
    fn light(&mut self, who: usize, t: f32, x: f32, share: f32, last: &mut usize) {
        let mut k = self.dice.roll(LIGHT.len());
        if k == *last {
            k = (k + 1) % LIGHT.len()
        }
        *last = k;
        let (limb, wind, hit) = LIGHT[k];
        let flip = limb == Limb::Right && self.dice.roll(2) == 0;
        let turn = |p: Pose| if flip { p.flip() } else { p };
        let limb = if flip { Limb::Left } else { limb };
        self.show.track[who]
            .to(t - 0.1, Ease::Out, turn(wind), at(x - 0.05))
            .to(t, Ease::In, turn(hit), at(x + 0.05))
            .hold(0.05);
        self.add(t - 0.09, who, Extra::Trail(limb, 0.16));
        self.blow(t, who, limb, 0.5, share)
    }
    /// The other one takes a light blow and keeps standing.
    fn flinch(&mut self, who: usize, t: f32, x: f32) {
        let p = if self.dice.roll(2) == 0 {
            HURT
        } else {
            HURT.flip()
        };
        let low = Root {
            tall: 0.93,
            ..at(x)
        };
        self.show.track[who]
            .to(t, Ease::Both, STAND.mix(&p, 0.15), at(x + 0.06))
            .to(t + 0.05, Ease::Out, p, low)
            .to(t + 0.17, Ease::Both, STAND.mix(&p, 0.55), at(x));
    }
    /// The big blow has landed at `t`. Fly, land, and get up again unless beaten.
    fn fall(&mut self, who: usize, t: f32, x: f32, how: Fall, ko: bool, big: f32) {
        let end = self.show.len;
        let far = x - if ko { 0.75 } else { 0.55 } * big;
        // A knockout hangs in the air, so everybody sees it.
        let air = if ko { 0.95 } else { 0.5 } + 0.12 * (big - 1.);
        let up = 0.55 * big + if ko { 0.35 } else { 0. };
        let a = &mut self.show.track[who];
        let hit = Root {
            tall: 0.88,
            ..at(x)
        };
        a.to(t, Ease::Both, STAND, at(x))
            .to(t + 0.03, Ease::Out, HURT, hit)
            .hold(0.07);
        let down = Root {
            y: -0.5,
            roll: FRAC_PI_2,
            ..at(far)
        };
        let t = t + 0.1;
        let mid = |r: Root| Root {
            x: x.mix(far, 0.55),
            y: up,
            ..r
        };
        let land = t + air;
        match how {
            Fall::Flat if !ko => {
                // Pressed like a rubber ball, then back with a wobble.
                a.to(
                    t + 0.04,
                    Ease::Out,
                    SQUASH.mood(Mood::Dizzy),
                    Root {
                        tall: 0.42,
                        ..at(x)
                    },
                )
                .hold(0.3);
                for (k, s) in [1.25, 0.82, 1.1, 0.96].into_iter().enumerate() {
                    a.to(
                        t + 0.5 + 0.13 * k as f32,
                        Ease::Both,
                        HURT.mix(&STAND, 0.3 + 0.1 * k as f32),
                        Root { tall: s, ..at(x) },
                    );
                }
            }
            _ => {
                let spin = match how {
                    Fall::Back | Fall::Flat => (0., FRAC_PI_2, 0.62),
                    Fall::Spin => (TAU, FRAC_PI_2, 0.7),
                    Fall::Up => (0., FRAC_PI_2, 1.5),
                    Fall::Roll => (0., TAU + FRAC_PI_2, 1.),
                };
                a.to(
                    t + air * 0.5,
                    Ease::Out,
                    FLY,
                    Root {
                        yaw: spin.0 * 0.5,
                        roll: spin.1 * 0.5,
                        y: (up * spin.2).min(1.6),
                        ..mid(HOME)
                    },
                )
                .to(
                    land,
                    Ease::In,
                    LIE,
                    Root {
                        yaw: spin.0,
                        roll: spin.1,
                        ..down
                    },
                );
                let bounce = Root {
                    yaw: spin.0,
                    roll: spin.1 - 0.12,
                    y: -0.32,
                    x: far - 0.1,
                    ..down
                };
                let rest = Root {
                    yaw: spin.0,
                    roll: spin.1,
                    x: far - 0.18,
                    ..down
                };
                a.to(land + 0.1, Ease::Out, LIE, bounce)
                    .to(land + 0.2, Ease::In, LIE, rest);
                if !ko {
                    let sit = Root {
                        yaw: spin.0,
                        roll: spin.1 - FRAC_PI_2,
                        ..at(far - 0.1)
                    };
                    a.hold(0.1).to(land + 0.5, Ease::Snap, DAZED, sit);
                }
            }
        }
        // Full turns look the same, so the track may forget them.
        if !ko {
            let k = a.0.last().unwrap();
            let (now, pose, root) = (k.t, k.pose, k.root);
            a.to(
                now + 0.01,
                Ease::Both,
                pose,
                Root {
                    yaw: 0.,
                    roll: 0.,
                    ..root
                },
            );
            let back = (end - 0.32).max(now + 0.25);
            a.to(
                back,
                Ease::Both,
                CROUCH,
                Root {
                    y: 0.06,
                    x: root.x * 0.4,
                    ..HOME
                },
            )
            .to(end, Ease::Both, STAND, HOME);
        }
        if ko {
            (self.show.slow, self.show.land) = (1.1, land)
        }
        let flat = matches!(how, Fall::Flat) && !ko;
        if !flat {
            self.add(land, who, Extra::Dust(1.6));
            self.sound(land, "jatuh")
        }
        self.add(
            if flat { t + 0.5 } else { land },
            who,
            Extra::Stars(if ko { 9. } else { end - land - 0.2 }),
        );
        self.sound(land + 0.15, "pusing")
    }
    /// Four ways to not be there. The attacker swings at air.
    fn dodge(&mut self, who: usize, t: f32) {
        let how = self.dice.roll(4);
        let a = &mut self.show.track[who];
        a.to(t - 0.24, Ease::Both, CROUCH, HOME);
        let glad = STAND.mood(Mood::Glad);
        match how {
            0 => {
                // Backflip.
                for (k, y) in [(0.33, 0.62), (0.66, 0.62), (1., 0.)] {
                    a.to(
                        t - 0.24 + 0.52 * k,
                        if k < 1. { Ease::Out } else { Ease::In },
                        if k < 1. { TUCK } else { SQUASH },
                        Root {
                            y,
                            roll: TAU * k,
                            ..at(-0.75 * k)
                        },
                    );
                }
                a.to(t + 0.29, Ease::Both, SQUASH, at(-0.75));
            }
            1 => {
                // Step to the camera.
                a.to(
                    t - 0.02,
                    Ease::Out,
                    LEAN,
                    Root {
                        z: 0.95,
                        y: 0.05,
                        ..at(0.)
                    },
                )
                .hold(0.25);
            }
            2 => {
                // Duck under it.
                a.to(
                    t - 0.04,
                    Ease::Out,
                    SQUASH,
                    Root {
                        tall: 0.62,
                        ..at(-0.1)
                    },
                )
                .hold(0.28);
            }
            _ => {
                // Jump over it.
                a.to(
                    t + 0.02,
                    Ease::Out,
                    TUCK,
                    Root {
                        y: 1.25,
                        ..at(-0.15)
                    },
                )
                .to(t + 0.34, Ease::In, SQUASH, at(-0.25));
            }
        }
        a.to(t + 0.75, Ease::Snap, WIN, at(0.)).hold(0.5);
        let end = self.show.len;
        a.to(end - 0.05, Ease::Both, glad, HOME)
            .to(end, Ease::Both, STAND, HOME);
        self.add(t - 0.24, who, Extra::Ghost(0.6));
        self.sound(t - 0.2, "hindar")
    }
    /// The move that ends a combo. Returns how the other one takes it.
    fn finish(&mut self, who: usize, how: Big, t: f32, near: f32, hit: bool, big: f32) -> Fall {
        let x = |d: f32| GAP - near - d;
        let share = if hit { 1. } else { 0. };
        // Contact needs this distance between the two.
        let (limb, fall, sound) = match how {
            Big::Slash => (Limb::Both, Fall::Spin, "ayun"),
            Big::Whip => (Limb::Tail, Fall::Roll, "ekor"),
            Big::Lick => (Limb::Tongue, Fall::Spin, "lidah"),
            Big::Pounce => (Limb::Feet, Fall::Flat, "lompat"),
            Big::Ram => (Limb::Head, Fall::Roll, "seruduk"),
            Big::Quake => (Limb::Feet, Fall::Up, "lompat"),
            Big::Palm => (Limb::Right, Fall::Back, "ayun"),
            Big::Belly => (Limb::Belly, Fall::Back, "ayun"),
            Big::Kick => (Limb::Kick, Fall::Back, "lompat"),
            Big::Egg => (Limb::Shot, Fall::Spin, "ayun"),
            Big::Throw => (Limb::Shot, Fall::Back, "ayun"),
            Big::Sand => (Limb::Shot, Fall::Spin, "pasir"),
            Big::Roar => (Limb::Shot, Fall::Back, "auman"),
            Big::Gust => (Limb::Shot, Fall::Roll, "angin"),
            Big::Spray => (Limb::Shot, Fall::Back, "air"),
            Big::Hammer => (Limb::Both, Fall::Flat, "ayun"),
            Big::Spin => (Limb::Right, Fall::Spin, "ekor"),
            Big::Hook => (Limb::Head, Fall::Up, "seruduk"),
            Big::Mule => (Limb::Kick, Fall::Back, "ayun"),
            Big::Dive => (Limb::Kick, Fall::Roll, "angin"),
            Big::Zigzag => (Limb::Both, Fall::Spin, "hindar"),
        };
        // Those who send something step back first.
        let from = self.show.track[who].0.last().unwrap().root.x;
        let hop = Root {
            y: 0.3,
            ..at((from + x(2.2)) / 2.)
        };
        let a = &mut self.show.track[who];
        match how {
            Big::Slash => {
                a.to(t - 0.3, Ease::Out, CLAW, at(x(1.6)))
                    .hold(0.12)
                    .to(t, Ease::In, SLASH, at(x(1.25)))
                    .hold(0.12);
            }
            Big::Whip => {
                let r = |yaw| Root { yaw, ..at(x(1.75)) };
                a.to(t - 0.36, Ease::Out, TWIRL, r(-0.8))
                    .to(t, Ease::In, TWIRL, r(PI))
                    .to(t + 0.2, Ease::Out, TWIRL, r(TAU + 0.25))
                    .to(t + 0.34, Ease::Both, TWIRL, r(TAU))
                    .to(t + 0.35, Ease::Both, TWIRL, r(0.));
            }
            Big::Lick => {
                let shut = Pose {
                    tongue: 0.3,
                    jaw: 0.1,
                    head: v(-0.06, 1.5, 0.),
                    chest: v(-0.06, 1.08, 0.),
                    ..LICK
                };
                a.to(t - 0.3, Ease::Out, shut, at(x(2.15)))
                    .hold(0.18)
                    .to(t, Ease::In, LICK, at(x(2.05)))
                    .hold(0.1)
                    .to(
                        t + 0.26,
                        Ease::Snap,
                        Pose {
                            tongue: 0.3,
                            jaw: 0.4,
                            mood: Mood::Glad,
                            ..LICK
                        },
                        at(x(2.1)),
                    );
            }
            Big::Pounce => {
                a.to(t - 0.62, Ease::Out, CROUCH, at(x(1.5)));
                for (f, y) in [(0.3, 1.05), (0.7, 1.15)] {
                    a.to(
                        t - 0.62 + 0.62 * f,
                        Ease::Both,
                        TUCK,
                        Root {
                            y,
                            roll: -TAU * f,
                            ..at(x(1.5 - 0.6 * f))
                        },
                    );
                }
                let on = Root {
                    y: 0.55,
                    roll: -TAU,
                    ..at(x(0.85))
                };
                a.to(t, Ease::In, SQUASH, on).hold(0.22).to(
                    t + 0.45,
                    Ease::Out,
                    REACH,
                    Root {
                        y: 0.8,
                        roll: -TAU,
                        ..at(x(1.3))
                    },
                );
                a.to(
                    t + 0.62,
                    Ease::In,
                    SQUASH,
                    Root {
                        roll: -TAU,
                        ..at(x(1.6))
                    },
                )
                .to(t + 0.63, Ease::Both, SQUASH, at(x(1.6)));
            }
            Big::Ram => {
                let paw = Pose {
                    foot: [HORN.foot[0], v(-0.35, 0.3, 0.26)],
                    ..HORN
                };
                a.to(t - 0.6, Ease::Out, HORN, at(x(2.1)))
                    .to(t - 0.47, Ease::Both, paw, at(x(2.14)))
                    .to(t - 0.34, Ease::Both, HORN, at(x(2.18)))
                    .to(t, Ease::In, HORN, at(x(1.12)))
                    .hold(0.08)
                    .to(
                        t + 0.24,
                        Ease::Out,
                        Pose {
                            head: v(0.4, 1.66, 0.),
                            th: v(0., 0.5, 0.),
                            chest: v(0.14, 1.14, 0.),
                            tc: v(0., 0.1, 0.),
                            ..HORN
                        },
                        at(x(1.05)),
                    );
            }
            Big::Quake => {
                a.to(t - 0.5, Ease::Out, CROUCH, at(x(1.7))).to(
                    t - 0.2,
                    Ease::Out,
                    REACH,
                    Root {
                        y: 0.95,
                        tall: 1.08,
                        ..at(x(1.55))
                    },
                );
                a.to(
                    t,
                    Ease::In,
                    SQUASH,
                    Root {
                        tall: 0.8,
                        ..at(x(1.5))
                    },
                )
                .hold(0.16);
            }
            Big::Palm => {
                a.to(t - 0.42, Ease::Out, PULL, at(x(1.7)))
                    .hold(0.2)
                    .to(t, Ease::In, PUNCH, at(x(1.34)))
                    .hold(0.18);
            }
            Big::Belly => {
                a.to(t - 0.36, Ease::Out, LEAN, at(x(1.7)))
                    .hold(0.14)
                    .to(
                        t,
                        Ease::In,
                        BUMP,
                        Root {
                            y: 0.08,
                            ..at(x(0.95))
                        },
                    )
                    .hold(0.1);
            }
            Big::Kick => {
                a.to(t - 0.42, Ease::Out, CROUCH, at(x(2.)))
                    .to(
                        t - 0.17,
                        Ease::Out,
                        TUCK,
                        Root {
                            y: 0.5,
                            ..at(x(1.75))
                        },
                    )
                    .to(
                        t,
                        Ease::In,
                        KICK,
                        Root {
                            y: 0.4,
                            ..at(x(1.4))
                        },
                    )
                    .hold(0.1)
                    .to(t + 0.34, Ease::In, SQUASH, at(x(1.5)));
            }
            Big::Egg | Big::Throw => {
                a.to(t - 0.68, Ease::Both, TUCK.mix(&STAND, 0.5), hop)
                    .to(t - 0.54, Ease::In, HOLD, at(x(2.2)))
                    .to(
                        t - 0.4,
                        Ease::Both,
                        HOLD,
                        Root {
                            tall: 0.94,
                            ..at(x(2.25))
                        },
                    )
                    .to(t - FLIGHT, Ease::In, HURL, at(x(2.1)))
                    .hold(0.3);
            }
            Big::Sand => {
                let back = Root {
                    yaw: PI,
                    ..at(x(1.95))
                };
                a.to(
                    t - 0.72,
                    Ease::Both,
                    TUCK.mix(&STAND, 0.5),
                    Root {
                        yaw: PI / 2.,
                        ..hop
                    },
                )
                .to(t - 0.58, Ease::In, SCRATCH, back);
                for n in 0..6 {
                    let mut dig = SCRATCH;
                    dig.foot[n % 2] = v(-0.62, 0.5, SCRATCH.foot[n % 2].z);
                    dig.fq[n % 2] = -1.1;
                    let t = t - 0.52 + 0.12 * n as f32;
                    a.to(t + 0.06, Ease::Out, dig, back)
                        .to(t + 0.12, Ease::Both, SCRATCH, back);
                }
            }
            Big::Roar => {
                a.to(t - 0.62, Ease::Both, TUCK.mix(&STAND, 0.5), hop)
                    .to(t - 0.5, Ease::In, SQUASH, at(x(2.1)))
                    .to(t - 0.24, Ease::Out, GATHER.mix(&HOLD, 0.35), at(x(2.2)))
                    .to(t - 0.14, Ease::Snap, BELLOW, at(x(2.05)));
                for n in 0..6 {
                    let mut p = BELLOW;
                    p.th.z = 0.08 - 0.16 * (n % 2) as f32;
                    a.to(t - 0.06 + 0.08 * n as f32, Ease::Both, p, at(x(2.05)));
                }
            }
            Big::Gust => {
                a.to(t - 0.72, Ease::Both, TUCK.mix(&STAND, 0.5), hop).to(
                    t - 0.58,
                    Ease::Both,
                    RAISE,
                    at(x(2.1)),
                );
                for n in 0..4 {
                    let t = t - 0.58 + 0.2 * n as f32;
                    a.to(
                        t + 0.09,
                        Ease::In,
                        PRESS,
                        Root {
                            y: 0.16,
                            ..at(x(2.1))
                        },
                    )
                    .to(
                        t + 0.2,
                        Ease::Both,
                        RAISE,
                        Root {
                            y: 0.05,
                            ..at(x(2.1))
                        },
                    );
                }
                a.to(t + 0.32, Ease::Both, STAND, at(x(2.1)));
            }
            Big::Spray => {
                let full = Pose {
                    jaw: 0.6,
                    tongue: 0.3,
                    ..HOLD.mix(&GATHER, 0.6)
                };
                let squirt = Pose {
                    jaw: 0.1,
                    // A short trunk leaves room to see the water fly.
                    tongue: 0.8,
                    hand: [v(-0.1, 1.1, -0.72), v(-0.1, 1.1, 0.72)],
                    ..LICK
                };
                let far = Root {
                    y: 0.3,
                    ..at((from + x(3.)) / 2.)
                };
                a.to(t - 0.64, Ease::Both, TUCK.mix(&STAND, 0.5), far)
                    .to(t - 0.46, Ease::In, full, at(x(3.)))
                    .hold(0.06)
                    .to(t - 0.3, Ease::Snap, squirt, at(x(2.9)))
                    .hold(0.5);
            }
            Big::Hammer => {
                a.to(t - 0.52, Ease::Out, CROUCH, at(x(1.8)))
                    .to(
                        t - 0.2,
                        Ease::Out,
                        LIFT,
                        Root {
                            y: 0.42,
                            ..at(x(1.55))
                        },
                    )
                    .to(t, Ease::In, SMASH, at(x(1.3)))
                    .hold(0.2);
            }
            Big::Spin => {
                let r = |yaw, d: f32| Root { yaw, ..at(x(d)) };
                a.to(t - 0.54, Ease::Out, TOP, r(-0.7, 1.95))
                    .to(t, Ease::In, TOP, r(TAU + FRAC_PI_2, 1.2))
                    .to(t + 0.26, Ease::Out, TOP, r(TAU * 2., 1.4))
                    .to(t + 0.27, Ease::Both, TOP, r(0., 1.4));
            }
            Big::Hook => {
                a.to(t - 0.42, Ease::Out, DIP, at(x(1.65)))
                    .hold(0.14)
                    .to(t, Ease::In, TOSS, at(x(1.15)))
                    .hold(0.14);
            }
            Big::Mule => {
                let r = |d: f32| Root {
                    yaw: PI,
                    ..at(x(d))
                };
                a.to(t - 0.42, Ease::Both, PLANT, r(1.7))
                    .hold(0.14)
                    .to(t, Ease::In, BUCK, Root { y: 0.08, ..r(1.3) })
                    .hold(0.1)
                    .to(t + 0.32, Ease::Both, PLANT, r(1.5));
            }
            Big::Dive => {
                a.to(t - 0.78, Ease::Out, CROUCH, at(x(1.9)))
                    .to(
                        t - 0.62,
                        Ease::Both,
                        PRESS,
                        Root {
                            y: 0.5,
                            ..at(x(2.))
                        },
                    )
                    .to(
                        t - 0.5,
                        Ease::Both,
                        RAISE,
                        Root {
                            y: 0.8,
                            ..at(x(2.1))
                        },
                    )
                    .to(
                        t - 0.36,
                        Ease::Out,
                        GLIDE,
                        Root {
                            y: 1.3,
                            ..at(x(2.2))
                        },
                    )
                    .hold(0.08)
                    .to(
                        t,
                        Ease::In,
                        TALONS,
                        Root {
                            y: 0.42,
                            ..at(x(1.3))
                        },
                    )
                    .hold(0.08)
                    .to(
                        t + 0.26,
                        Ease::Out,
                        RAISE,
                        Root {
                            y: 0.7,
                            ..at(x(1.6))
                        },
                    )
                    .to(t + 0.46, Ease::In, SQUASH, at(x(1.7)));
            }
            Big::Zigzag => {
                a.to(t - 0.66, Ease::Out, CROUCH, at(x(2.1)));
                for (n, (d, z)) in [(1.95, 0.75), (1.75, -0.75), (1.55, 0.55)]
                    .into_iter()
                    .enumerate()
                {
                    let p = if n % 2 == 0 { DASH } else { DASH.flip() };
                    a.to(
                        t - 0.5 + 0.17 * n as f32,
                        Ease::Both,
                        p,
                        Root {
                            z,
                            y: 0.12,
                            ..at(x(d))
                        },
                    );
                }
                a.to(t, Ease::In, SLASH, at(x(1.25))).hold(0.14);
            }
        }
        let t0 = match how {
            Big::Whip => 0.2,
            Big::Spin => 0.42,
            _ => 0.12,
        };
        if limb == Limb::Feet || how == Big::Hammer {
            self.add(t, who, Extra::Wave(big));
            self.add(t, who, Extra::Dust(1.8));
            self.sound(t, "hentak")
        }
        if !matches!(limb, Limb::Feet | Limb::Shot) {
            self.add(t - t0, who, Extra::Trail(limb, t0 + 0.16))
        }
        let shot = match how {
            Big::Egg => Some((0.56, Extra::Toss(Shot::Egg, 0.56 - FLIGHT), "telur")),
            Big::Throw => Some((0.56, Extra::Toss(Shot::Durian, 0.56 - FLIGHT), "durian")),
            Big::Sand => Some((0.5, Extra::Stream(Shot::Sand, Limb::Feet, 0.62), "")),
            Big::Roar => Some((0.16, Extra::Stream(Shot::Voice, Limb::Head, 0.5), "")),
            Big::Gust => Some((0.46, Extra::Stream(Shot::Wind, Limb::Both, 0.62), "")),
            Big::Spray => Some((0.3, Extra::Stream(Shot::Water, Limb::Tongue, 0.5), "")),
            _ => None,
        };
        if let Some((ago, e, end)) = shot {
            self.add(t - ago, who, e);
            if hit && !end.is_empty() {
                self.sound(t, end)
            }
        }
        if how == Big::Zigzag {
            self.add(t - 0.62, who, Extra::Ghost(0.6))
        }
        let early = match how {
            Big::Sand | Big::Gust | Big::Dive | Big::Zigzag => 0.52,
            _ => 0.26,
        };
        self.sound(t - early, sound);
        self.blow(t, who, limb, big, share);
        fall
    }
    /// The time ran out: one of four ways to be cross about it.
    fn sulk(&mut self, who: usize) {
        let k = self.dice.roll(4);
        let len = self.show.len;
        let front = Root { yaw: -0.5, ..HOME };
        let t0 = 0.3 + 0.12 * who as f32;
        let a = &mut self.show.track[who];
        match k {
            // Stamps with both feet in turn.
            0 => {
                a.to(t0, Ease::Out, YELL, front);
                for n in 0..6 {
                    let t = t0 + 0.27 * n as f32;
                    let mut up = YELL;
                    up.foot[n % 2].y = 0.45;
                    up.foot[n % 2].x += 0.12;
                    up.tc.z = 0.2 - 0.4 * (n % 2) as f32;
                    up.th.x = 0.25 - 0.5 * (n % 2) as f32;
                    let low = Root {
                        tall: 0.95,
                        ..front
                    };
                    a.to(t + 0.15, Ease::Out, up, front)
                        .to(t + 0.24, Ease::In, YELL, low);
                }
            }
            // Gathers all its breath and screams at the sky.
            1 => {
                let sky = Pose {
                    chest: v(-0.08, 1.14, 0.),
                    head: v(-0.12, 1.62, 0.),
                    th: v(0., 0.75, 0.),
                    jaw: 1.,
                    ..YELL
                };
                a.to(
                    t0 + 0.2,
                    Ease::Out,
                    GATHER,
                    Root {
                        tall: 0.92,
                        ..front
                    },
                );
                for n in 0..12 {
                    let mut p = sky;
                    p.th.z = 0.1 - 0.2 * (n % 2) as f32;
                    p.head.z = 0.04 - 0.08 * (n % 2) as f32;
                    a.to(t0 + 0.34 + 0.11 * n as f32, Ease::Both, p, front);
                }
            }
            // Turns its back and taps a foot.
            2 => {
                let away = Root { yaw: -1.9, ..HOME };
                a.to(t0 + 0.25, Ease::Both, POUT, away);
                for n in 0..5 {
                    let t = t0 + 0.3 + 0.27 * n as f32;
                    let mut tap = POUT;
                    tap.fq[0] = 0.6;
                    a.to(t + 0.12, Ease::Both, tap, away)
                        .to(t + 0.2, Ease::In, POUT, away);
                }
            }
            // Hops with both fists.
            _ => {
                for n in 0..5 {
                    let t = t0 + 0.32 * n as f32;
                    let mut p = YELL;
                    p.hand = [v(0.36, 1.5, -0.5), v(0.36, 0.95, 0.5)];
                    let p = if n % 2 == 0 { p } else { p.flip() };
                    a.to(t + 0.16, Ease::Out, p, Root { y: 0.26, ..front }).to(
                        t + 0.3,
                        Ease::In,
                        p,
                        Root {
                            tall: 0.93,
                            ..front
                        },
                    );
                }
            }
        }
        a.to(len, Ease::Both, STAND, HOME);
        let stamps = [0.27, 0., 0., 0.32][k];
        if stamps > 0. {
            for n in 0..5 {
                self.add(t0 + 0.26 + stamps * n as f32, who, Extra::Dust(0.7))
            }
        }
        self.add(t0 + 0.2, who, Extra::Steam(1.5));
        // Two at once would only be louder, so they take turns.
        self.sound(t0 + 0.1 + 0.5 * who as f32, "kesal")
    }
    /// Nobody was right, so nobody has to be sad alone. `lead` speaks and moves first.
    fn gag(&mut self, gag: u8, lead: usize, kind: [usize; 2]) {
        let end = self.show.len;
        let mid = |y, z| v(0.03, y, z);
        // The palms of both meet at one point of the world, the wrists stop before it.
        let touch = |p: Pose, r: Root, who: usize, at: Vec3| {
            let mut p = p;
            let at = at - v(0.12 - 0.24 * who as f32, 0., 0.);
            p.hand[1] = r.place(who).inverse().transform_point3(at);
            p
        };
        let wide = FRONT[kind[0]] + FRONT[kind[1]];
        // Where both stand when `gap` is left between their bellies.
        let near = |gap: f32| at((GAP - wide - gap) / 2.);
        let low = |r: Root, k: f32| Root { tall: k, ..r };
        match gag {
            // Points, laughs and gets the same back.
            0 => {
                for who in 0..2 {
                    let r = Root { yaw: -0.2, ..at(0.1) };
                    let t = if who == lead { 0.2 } else { 1. };
                    let a = &mut self.show.track[who];
                    if who != lead {
                        a.to(0.3, Ease::Both, SHRUG, r).hold(0.5);
                    }
                    for n in 0..4 {
                        let t = t + 0.17 * n as f32;
                        a.to(t, Ease::Both, POINT, r)
                            .to(t + 0.08, Ease::Both, POINT, low(r, 0.95));
                    }
                    let mut t = t + 0.75;
                    while t < end - 0.4 {
                        a.to(t, Ease::Both, LAUGH, r)
                            .to(t + 0.08, Ease::Both, LAUGH, low(r, 0.94));
                        t += 0.17
                    }
                }
                self.sound(0.15, "peluit");
                self.sound(1., "kena")
            }
            // Shakes hands.
            1 => {
                let r = near(0.55);
                for who in 0..2 {
                    let shake = |y| touch(PAL, r, who, mid(y, 0.18));
                    let a = &mut self.show.track[who];
                    a.to(0.25, Ease::Both, STAND.flip(), at(r.x / 2.))
                        .to(0.5, Ease::Both, shake(1.05), r);
                    for n in 0..7 {
                        let y = [1.16, 0.96][n % 2];
                        a.to(0.66 + 0.16 * n as f32, Ease::Both, shake(y), r);
                    }
                    a.to(1.85, Ease::Both, shake(1.05), r)
                        .to(2.2, Ease::Both, STAND.flip(), at(r.x / 2.));
                }
                self.sound(0.5, "perisai")
            }
            // High five.
            2 => {
                let r = near(0.62);
                for who in 0..2 {
                    let up = Root { y: 0.32, ..r };
                    let clap = touch(REACH.mood(Mood::Glad), up, who, mid(2.2, 0.16));
                    self.show.track[who]
                        .to(0.5, Ease::Both, CROUCH.mood(Mood::Glad), at(r.x * 0.6))
                        .hold(0.15)
                        .to(0.95, Ease::Out, Pose { big: [1., 1.5], open: true, ..clap }, up)
                        .to(1.2, Ease::In, SQUASH.mood(Mood::Glad), low(r, 0.9))
                        .to(1.45, Ease::Snap, WIN, at(0.))
                        .hold(0.5);
                    self.add(1.2, who, Extra::Dust(0.9))
                }
                self.sound(0.65, "lompat");
                self.blow(0.95, lead, Limb::Right, 1.2, 0.);
                self.show.sfx.pop();
                self.show.peak = 0.95;
                self.sound(0.95, "pukul2")
            }
            // A hug, belly to belly, both faces to the public.
            3 => {
                let r = near(-0.04);
                // Straight at each other, whatever `place` turns.
                let r = Root { yaw: 0.42 - 0.24 * (r.x / 0.9).clamp(0., 1.), ..r };
                for who in 0..2 {
                    let (side, far) = (1. - 2. * who as f32, GAP - 2. * r.x);
                    let hug = |k: f32| Pose {
                        chest: v(0.03, 1.13, 0.05 * k),
                        head: v(0.02, 1.6, 0.1 * side + 0.07 * k),
                        tc: v(0., -0.06, 0.06 * k),
                        th: v(-1.05, 0.05, 0.12 + 0.08 * k),
                        hand: [
                            v(far + 0.06, 1.22 + 0.1 * side, -0.4),
                            v(far - 0.02, 1.12 - 0.12 * side, 0.46),
                        ],
                        elbow: [v(0., -0.3, -1.), v(0., -0.3, 1.)],
                        ..PAL
                    };
                    let arms = Pose { hand: TOP.hand, jaw: 0.5, ..PAL };
                    let a = &mut self.show.track[who];
                    a.to(0.3, Ease::Both, arms, at(0.1))
                        .to(0.6, Ease::In, arms, at(r.x - 0.12))
                        .to(0.75, Ease::Out, hug(0.), r);
                    for n in 0..4 {
                        a.to(1.03 + 0.28 * n as f32, Ease::Both, hug([1., -1.][n % 2]), r);
                    }
                    a.to(2.1, Ease::Both, arms, at(0.3));
                }
                self.sound(0.6, "perisai")
            }
            // Scratches its head, looks at the other one, no idea either.
            4 => {
                for who in 0..2 {
                    let r = Root { yaw: -0.3, ..at(0.05) };
                    let itch = |x: f32| Pose {
                        th: v(-0.6, 0.15, 0.2),
                        hand: [v(0.16, 0.8, -0.42), v(0.12 + x, 1.76, 0.32)],
                        elbow: [v(-0.4, 0., -1.), v(0., 0., 1.)],
                        jaw: 0.1,
                        mood: Mood::Plain,
                        ..PAL
                    };
                    let look = Pose { th: v(0.25, 0., 0.), ..itch(0.) };
                    let t0 = if who == lead { 0.2 } else { 0.35 };
                    let a = &mut self.show.track[who];
                    for n in 0..6 {
                        a.to(t0 + 0.12 * n as f32, Ease::Both, itch([0.1, -0.06][n % 2]), r);
                    }
                    a.to(1.1, Ease::Snap, look, r).hold(0.2);
                    for n in 0..2 {
                        let t = 1.5 + 0.36 * n as f32;
                        a.to(t, Ease::Snap, SHRUG, r)
                            .to(t + 0.18, Ease::Both, SHRUG, low(r, 0.95));
                    }
                }
                self.sound(0.2, "pusing");
                self.sound(1.35, "lompat")
            }
            // A silly dance, one the mirror of the other.
            5 => {
                let r = Root { yaw: -0.95, ..at(0.15) };
                let sway = SWAY.mood(Mood::Glad);
                let round = Root { yaw: r.yaw + TAU, ..r };
                for who in 0..2 {
                    let a = &mut self.show.track[who];
                    for n in 0..6 {
                        let p = if n % 2 == 0 { sway } else { sway.flip() };
                        let t = 0.28 + 0.21 * n as f32;
                        a.to(t - 0.08, Ease::Both, p, Root { y: 0.08, ..r })
                            .to(t, Ease::In, p, r);
                    }
                    let whirl = TWIRL.mood(Mood::Glad);
                    a.to(1.45, Ease::Both, whirl, r)
                        .to(1.85, Ease::Both, whirl, round)
                        .to(1.86, Ease::Both, whirl, r)
                        .to(2.02, Ease::Snap, WIN, low(r, 0.95))
                        .hold(0.15);
                    self.add(1.45, who, Extra::Trail(Limb::Tail, 0.4))
                }
                for n in 0..6 {
                    self.sound(0.24 + 0.21 * n as f32, ["lompat", "hindar"][n % 2])
                }
                self.sound(1.45, "ekor")
            }
            // Startled, down on the floor, and each pulls the other one up.
            6 => {
                let r = at(0.48);
                for who in 0..2 {
                    let help = Pose { chest: v(0.06, 0.78, 0.), head: v(0.2, 1.24, 0.), ..DAZED };
                    let sit = touch(help.mood(Mood::Glad), r, who, mid(0.9, 0.14));
                    let up = touch(PAL, r, who, mid(1.12, 0.14));
                    let shock = Pose { jaw: 0.9, ..REACH };
                    self.show.track[who]
                        .to(0.18, Ease::Out, shock, Root { y: 0.35, ..at(0.3) })
                        .to(0.4, Ease::Both, FLY, Root { y: 0.25, ..at(0.4) })
                        .to(0.55, Ease::In, DAZED, low(r, 0.85))
                        .to(0.68, Ease::Both, DAZED, r)
                        .hold(0.42)
                        .to(1.35, Ease::Both, sit, r)
                        .hold(0.1)
                        .to(1.75, Ease::Both, up, r)
                        .hold(0.3);
                    self.add(0.55, who, Extra::Dust(1.2));
                    self.add(0.55, who, Extra::Stars(0.8))
                }
                self.sound(0.05, "peluit");
                self.sound(0.55, "jatuh");
                self.sound(1.4, "tenaga")
            }
            // Cross with the question, not with each other.
            _ => {
                self.sulk(0);
                self.sulk(1);
                return;
            }
        }
        for a in &mut self.show.track {
            a.to(end, Ease::Both, STAND, HOME);
        }
    }
    fn home(&mut self, who: usize, from: f32) {
        let end = self.show.len;
        let x = self.show.track[who].0.last().unwrap().root.x;
        let hop = Root {
            y: 0.34,
            ..at(x * 0.45)
        };
        let t = (end - 0.55).min(from + 0.7).max(from);
        self.show.track[who]
            .to(t, Ease::Both, STAND, at(x))
            .to(t + 0.2, Ease::Out, TUCK.mix(&STAND, 0.5), hop)
            .to(t + 0.4, Ease::In, CROUCH, HOME)
            .to(t + 0.55, Ease::Snap, STAND, HOME);
        self.add(t + 0.4, who, Extra::Dust(0.7))
    }
    /// Gathers power and roars, 1.7 seconds before a super blow.
    fn charge(&mut self, who: usize) {
        self.add(0.1, who, Extra::Charge(1.15));
        self.sound(0.1, "tenaga");
        self.show.track[who]
            .to(0.3, Ease::Out, GATHER, HOME)
            .hold(0.75)
            .to(1.2, Ease::Snap, ROAR, HOME)
            .hold(0.22);
        self.add(1.2, who, Extra::Wave(1.2));
        self.sound(1.15, "pamungkas")
    }
    /// The super blow that wins a duel, in one of five ways. It is a big joke, never cruel:
    /// the other one flies off, sits among little birds, gets up again and both bow.
    fn finale(&mut self, who: usize) {
        let (foe, end) = (1 - who, self.show.len);
        let near = GAP - 1.32;
        let dizzy = STAND.mood(Mood::Dizzy);
        // Full turns look the same. Starting one back leaves the way down without a reverse.
        let spun = |r: Root| Root {
            roll: r.roll - TAU,
            ..r
        };
        self.charge(who);
        for n in 0..5 {
            let t = 0.4 * n as f32;
            let p = idle(Idle::Sorry, 1.3 * t).0;
            self.show.track[foe].to(0.3 + t, Ease::Both, p, HOME);
        }
        self.add(0.3, foe, Extra::Stars(1.6));
        let land = match self.dice.roll(5) {
            // An uppercut, up to where the stars are.
            0 => {
                let (_, wind, hit) = LIGHT[2];
                let high = Root { y: 0.9, ..at(near) };
                let gaze = Pose {
                    th: v(0., 0.6, 0.),
                    hand: [v(0.2, 0.8, -0.5), v(0.34, 1.72, 0.2)],
                    jaw: 0.35,
                    open: true,
                    ..STAND
                };
                self.show.track[who]
                    .to(2.05, Ease::In, DASH, at(near))
                    .to(2.25, Ease::Out, wind, at(near))
                    .hold(0.35)
                    .to(2.75, Ease::In, hit, Root { y: 0.3, ..high })
                    .to(3.1, Ease::Out, hit, high)
                    .to(3.4, Ease::In, SQUASH, at(near - 0.3));
                self.home(who, 3.45);
                self.show.track[who].to(4.95, Ease::Both, gaze, HOME);
                let far = Root {
                    y: 23.,
                    z: -30.,
                    roll: TAU * 3.,
                    ..at(-2.)
                };
                self.show.track[foe]
                    .to(2.74, Ease::Both, dizzy, HOME)
                    .to(2.79, Ease::Out, HURT, Root { tall: 0.85, ..HOME })
                    .to(3.2, Ease::Both, FLY, Root { y: 2.6, z: -1., roll: 1.6, ..HOME })
                    .to(4.2, Ease::Both, TUCK, far)
                    .hold(0.8);
                self.blow(2.75, who, Limb::Right, 1.6, 1.);
                self.add(2.5, who, Extra::Trail(Limb::Right, 0.5));
                self.add(1.8, who, Extra::Dust(1.4));
                self.add(2.8, foe, Extra::Ghost(1.4));
                self.add(4.15, foe, Extra::Twinkle(0.95));
                for (t, name) in [(1.8, "ayun"), (2.8, "peluit"), (4.2, "undi")] {
                    self.sound(t, name)
                }
                5.65
            }
            // The spirit of the animal presses the other one flat, and it pops up like a ball.
            1 => {
                let awe = Pose {
                    th: v(0., 0.55, 0.),
                    hand: [v(0.3, 1.4, -0.6), v(0.3, 1.4, 0.6)],
                    jaw: 0.6,
                    open: true,
                    ..STAND
                };
                self.show.track[who]
                    .to(1.9, Ease::Both, GATHER, at(-0.1))
                    .to(2.5, Ease::Out, LIFT, at(-0.1))
                    .hold(0.4)
                    .to(3.1, Ease::In, SLAM, HOME)
                    .hold(0.5)
                    .to(4., Ease::Both, STAND, HOME);
                let flat = Root { tall: 0.3, ..HOME };
                self.show.track[foe]
                    .to(2.4, Ease::Both, awe, at(-0.1))
                    .hold(0.68)
                    .to(3.13, Ease::In, SQUASH.mood(Mood::Dizzy), flat)
                    .hold(0.6)
                    .to(3.74, Ease::Both, SQUASH.mood(Mood::Dizzy), spun(flat))
                    .to(3.84, Ease::Out, dizzy, spun(Root { tall: 1.3, y: 0.2, ..HOME }))
                    .to(4.5, Ease::Out, FLY, Root { y: 3.4, roll: -2.4, ..at(-0.2) });
                self.blow(3.1, who, Limb::Shot, 1.6, 1.);
                self.add(1.65, who, Extra::Giant(2.5));
                for k in [1.4, 2.2] {
                    self.add(3.1, foe, Extra::Wave(k))
                }
                self.add(3.1, foe, Extra::Dust(2.4));
                for (t, name) in [(1.7, "angin"), (2.9, "ayun"), (3.1, "hentak"), (3.8, "lompat")] {
                    self.sound(t, name)
                }
                5.15
            }
            // Spins until a whirlwind lifts the other one off the floor.
            2 => {
                let r = |x, yaw| Root { yaw, ..at(x) };
                self.show.track[who]
                    .to(2.1, Ease::Out, TOP, r(-0.1, -0.7))
                    .to(4.3, Ease::Both, TOP, r(0.35, TAU * 7.))
                    .to(4.31, Ease::Both, TOP, at(0.35))
                    .to(4.5, Ease::Out, SQUASH, at(0.3));
                self.home(who, 4.5);
                let a = &mut self.show.track[foe];
                a.to(2.3, Ease::Both, dizzy, HOME);
                for n in 1..=10 {
                    let f = n as f32 / 10.;
                    let (z, x) = (f * TAU * 2.5).sin_cos();
                    let to = Root {
                        y: 2.5 * f,
                        z: 0.4 * z,
                        yaw: TAU * 5. * f,
                        ..at(0.35 * x - 0.35)
                    };
                    a.to(2.3 + 2. * f, Ease::Both, FLY, to);
                }
                let high = Root { y: 2.5, ..at(-0.7) };
                a.to(4.31, Ease::Both, FLY, spun(high)).to(
                    4.85,
                    Ease::Out,
                    FLY,
                    Root { y: 4.4, roll: -2.4, ..at(-0.5) },
                );
                for n in 0..4 {
                    self.blow(2.6 + 0.4 * n as f32, who, Limb::Shot, 0.5, 0.1)
                }
                self.blow(4.3, who, Limb::Shot, 1.6, 0.6);
                self.add(2.1, foe, Extra::Twister(2.3));
                for n in 0..4 {
                    self.add(2.3 + 0.5 * n as f32, foe, Extra::Dust(1.6));
                    self.sound(2.1 + 0.55 * n as f32, "angin")
                }
                self.sound(4.3, "peluit");
                5.5
            }
            // A ball of light takes the other one along and bursts like fireworks.
            3 => {
                let hold = at(-0.3);
                self.show.track[who]
                    .to(1.95, Ease::Both, TUCK.mix(&STAND, 0.5), Root { y: 0.3, ..at(-0.15) })
                    .to(2.1, Ease::In, HOLD, hold);
                for n in 0..8 {
                    let low = Root { tall: 0.95 + 0.05 * (n % 2) as f32, ..hold };
                    self.show.track[who].to(2.25 + 0.14 * n as f32, Ease::Both, HOLD, low);
                }
                self.show.track[who]
                    .to(3.45, Ease::In, HURL, HOME)
                    .hold(0.6)
                    .to(4.4, Ease::Both, STAND, HOME);
                self.show.track[foe]
                    .to(3.8, Ease::Both, dizzy, HOME)
                    .to(3.84, Ease::Out, HURT, HOME)
                    .to(4.05, Ease::In, FLY, Root { y: 0.8, z: -0.4, roll: 0.8, ..at(-0.3) })
                    .to(4.9, Ease::Out, FLY, Root { y: 6.5, z: -7., roll: TAU, ..at(-1.) });
                self.blow(3.8, who, Limb::Shot, 1.6, 1.);
                self.add(2.1, who, Extra::Ball(1.3, 1.7, 2.9));
                for (t, name) in [(2.1, "tenaga"), (3.35, "ayun"), (4.95, "dor"), (5.05, "undi")] {
                    self.sound(t, name)
                }
                5.95
            }
            // Here, there and everywhere. Then a moment when nothing seems to have happened.
            _ => {
                let mut t = 2.;
                self.show.track[who].to(t, Ease::Out, CROUCH, HOME);
                for n in 0..6 {
                    let there = n % 2 == 0;
                    let to = Root {
                        z: [0.35, -0.3][n % 2],
                        yaw: if there { 0. } else { PI },
                        ..at(if there { GAP + 1. } else { GAP - 1.1 })
                    };
                    let turned = Root {
                        yaw: if there { PI } else { 0. },
                        ..to
                    };
                    let from = self.show.track[who].0.last().unwrap().root;
                    self.show.track[who]
                        .to(t + 0.07, Ease::In, SLASH, from.mix(&to, 0.5))
                        .to(t + 0.16, Ease::Out, SLASH, to)
                        .to(t + 0.22, Ease::Both, CROUCH, turned);
                    self.add(t, who, Extra::Ghost(0.3));
                    self.add(t, who, Extra::Trail(Limb::Both, 0.2));
                    let p = if there { HURT } else { HURT.flip() };
                    let lean = Root { yaw: if there { 0.5 } else { -0.5 }, ..HOME };
                    self.show.track[foe]
                        .to(t + 0.08, Ease::Both, dizzy, HOME)
                        .to(t + 0.13, Ease::Out, p, lean);
                    self.blow(t + 0.08, who, Limb::Shot, 0.5, 0.07);
                    self.sound(t, "hindar");
                    t += 0.24
                }
                self.show.track[who]
                    .to(3.75, Ease::Both, POUT, Root { yaw: PI, ..at(0.1) })
                    .hold(1.);
                self.show.track[foe]
                    .to(3.7, Ease::Both, dizzy, HOME)
                    .hold(0.6)
                    .to(4.34, Ease::Both, dizzy, spun(HOME))
                    .to(4.38, Ease::Out, HURT, spun(HOME))
                    .to(4.95, Ease::Out, FLY, Root { y: 3.6, roll: -2.4, ..at(-0.3) });
                self.blow(4.35, who, Limb::Shot, 1.6, 0.58);
                self.sound(4.35, "petir");
                5.55
            }
        };
        self.show.peak = self.show.blows.last().unwrap().t;
        (self.show.slow, self.show.land) = (0.9, land);
        // Down on its back, up on its seat, and a while until the birds are gone.
        let down = Root {
            y: -0.5,
            roll: FRAC_PI_2,
            ..at(-0.3)
        };
        let a = &mut self.show.track[foe];
        a.to(land, Ease::In, LIE, down)
            .to(land + 0.12, Ease::Out, LIE, Root { y: -0.2, ..down })
            .to(land + 0.26, Ease::In, LIE, down)
            .hold(0.2)
            .to(land + 0.7, Ease::Snap, DAZED, at(-0.3));
        for n in 0..9 {
            let t = land + 0.95 + 0.25 * n as f32;
            if t > end - 2.6 {
                break;
            }
            let mut p = DAZED;
            p.th.z = [0.3, -0.25][n % 2];
            p.head.z = [0.07, -0.07][n % 2];
            a.to(t, Ease::Both, p, at(-0.3));
        }
        a.to(end - 2.3, Ease::Both, CROUCH, at(-0.15));
        for (k, name) in [(0., "jatuh"), (0.05, "ko"), (0.7, "pusing")] {
            self.sound(land + k, name)
        }
        self.add(land, foe, Extra::Dust(2.4));
        self.add(land, foe, Extra::Wave(1.4));
        self.add(land + 0.5, foe, Extra::Birds(end - 2.9 - land));
        let hop = Root { y: 0.35, ..HOME };
        self.show.track[who]
            .to(land + 0.5, Ease::Both, STAND, HOME)
            .to(land + 0.75, Ease::Out, WIN, hop)
            .to(land + 1., Ease::In, WIN, HOME)
            .to(end - 2.6, Ease::Both, WIN, HOME);
        for a in &mut self.show.track {
            a.to(end - 2., Ease::Both, STAND, HOME)
                .to(end - 1.5, Ease::Both, BOW, HOME)
                .hold(0.8)
                .to(end, Ease::Both, STAND, HOME);
        }
        self.sound(end - 1.4, "sorak")
    }
}
/// Both jump in before a round.
pub fn enter(len: f32) -> Show {
    let mut s = Stage::new(3, len);
    for who in 0..2 {
        let t = 0.62 + 0.2 * who as f32;
        let far = Root { y: 1.3, ..at(-2.6) };
        let k = &mut s.show.track[who];
        k.0[0].pose = TUCK;
        k.0[0].root = far;
        k.to(t - 0.5, Ease::Both, TUCK, far)
            .to(
                t - 0.2,
                Ease::Both,
                TUCK,
                Root {
                    y: 1.1,
                    roll: -PI,
                    ..at(-1.1)
                },
            )
            .to(
                t,
                Ease::In,
                SQUASH,
                Root {
                    roll: -TAU,
                    tall: 0.85,
                    ..HOME
                },
            )
            .to(t + 0.01, Ease::Both, SQUASH, Root { tall: 0.85, ..HOME })
            .to(t + 0.3, Ease::Snap, ROAR, HOME)
            .hold(0.35)
            .to(len, Ease::Both, STAND, HOME);
        s.add(t, who, Extra::Dust(1.5));
        s.add(t, who, Extra::Wave(0.7));
        s.sound(t - 0.4, "lompat");
        s.sound(t, "hentak")
    }
    s.sound(len - 0.5, "gong");
    s.show
}
/// The dance of the champion, which every animal does in its own way. `last`
/// is how both stand when it starts, so a beaten fighter gets up from the floor.
pub fn win(kind: [usize; 2], who: usize, last: [(Pose, Root); 2], len: f32) -> Show {
    let mut s = Stage::new(1, len);
    for (k, (pose, root)) in s.show.track.iter_mut().zip(last) {
        k.0[0].pose = pose;
        k.0[0].root = root
    }
    // Out of the way of the other one and closer to the public.
    let spot = Root {
        x: 0.35,
        z: 0.7,
        yaw: -1.05,
        ..HOME
    };
    let low = Root { tall: 0.9, ..spot };
    let a = &mut s.show.track[who];
    let turned = |yaw: f32| Root {
        yaw: spot.yaw + yaw,
        ..spot
    };
    let high = |y: f32| Root { y, ..spot };
    let (first, second);
    match HEROES[kind[who]].file {
        // Whirl of the tail, pencak silat, somersault, tongue out.
        "komodo" => {
            let turn = Root {
                yaw: spot.yaw + TAU * 2.,
                ..spot
            };
            a.to(0.35, Ease::Both, CROUCH, HOME)
                .to(0.5, Ease::Both, TWIRL, spot)
                .to(1.35, Ease::Both, TWIRL, turn)
                .to(1.36, Ease::Both, TWIRL, spot)
                .to(1.6, Ease::Snap, SILAT, low)
                .hold(0.4)
                .to(2.2, Ease::Snap, SILAT.flip(), low)
                .hold(0.4)
                .to(2.85, Ease::Out, SQUASH, Root { tall: 0.8, ..spot })
                .to(
                    3.2,
                    Ease::Out,
                    TUCK,
                    Root {
                        y: 1.05,
                        roll: PI,
                        ..spot
                    },
                )
                .to(
                    3.52,
                    Ease::In,
                    TUCK.mix(&SQUASH, 0.6),
                    Root { roll: TAU, ..low },
                )
                .to(3.53, Ease::Both, TUCK.mix(&SQUASH, 0.6), low);
            s.add(0.5, who, Extra::Trail(Limb::Tail, 0.8));
            s.add(0.5, who, Extra::Dust(1.4));
            s.add(1.0, who, Extra::Dust(1.2));
            for (t, name) in [
                (0.45, "ekor"),
                (0.9, "ekor"),
                (1.55, "ayun"),
                (2.15, "ayun"),
                (2.9, "lompat"),
            ] {
                s.sound(t, name)
            }
            s.add(1.58, who, Extra::Dust(0.8));
            s.add(2.18, who, Extra::Dust(0.8));
            first = Pose {
                hand: [v(0.3, 1.86, -0.62), v(0.42, 1.2, 0.72)],
                foot: [v(0.24, 0.1, -0.36), v(-0.2, 0.1, 0.38)],
                th: v(0., -0.2, -0.14),
                jaw: 0.7,
                tongue: 0.75,
                big: [1.2; 2],
                open: true,
                ..WIN
            };
            second = Pose {
                tongue: 0.45,
                th: v(0., -0.2, 0.),
                ..first.flip()
            }
        }
        // Two sumo stamps, drums on its chest, jump, then shows its arms.
        "badak" => {
            a.to(0.35, Ease::Both, SUMO, spot)
                .to(0.75, Ease::Out, STOMP, spot)
                .hold(0.12)
                .to(1.0, Ease::In, SUMO, low)
                .hold(0.1)
                .to(1.45, Ease::Out, STOMP.flip(), spot)
                .hold(0.12)
                .to(1.7, Ease::In, SUMO, low);
            let mut drum = YELL;
            drum.th = v(0., 0.4, 0.);
            drum.hand = [v(0.42, 1.12, -0.1), v(0.5, 1.4, 0.6)];
            for n in 0..8 {
                let p = if n % 2 == 0 { drum } else { drum.flip() };
                a.to(1.95 + 0.12 * n as f32, Ease::Both, p, spot);
            }
            a.to(3.0, Ease::Out, SQUASH, Root { tall: 0.78, ..spot })
                .to(3.28, Ease::Out, REACH, Root { y: 0.75, ..spot })
                .to(3.52, Ease::In, SUMO, Root { tall: 0.8, ..spot });
            for t in [1.0, 1.7] {
                s.add(t, who, Extra::Wave(1.1));
                s.add(t, who, Extra::Dust(1.6));
                s.sound(t - 0.04, "hentak")
            }
            for n in 0..4 {
                s.sound(1.95 + 0.24 * n as f32, "pukul1")
            }
            s.sound(3.02, "lompat");
            first = Pose {
                chest: v(0., 1.16, 0.),
                head: v(0.1, 1.62, 0.),
                tc: v(0., 0.1, 0.),
                hand: [v(0.12, 1.62, -0.74), v(0.12, 1.62, 0.74)],
                elbow: [v(0., -0.3, -1.), v(0., -0.3, 1.)],
                hip: v(0., 0.7, 0.),
                foot: [v(0.12, 0.1, -0.44), v(0.12, 0.1, 0.44)],
                th: v(-0.2, -0.1, 0.),
                big: [1.5; 2],
                jaw: 0.5,
                ..WIN
            };
            second = Pose {
                hand: [v(0.5, 1.2, -0.3), v(0.12, 1.78, 0.72)],
                ..first.flip()
            }
        }
        // Digs with its back to the public and finds an egg as big as itself.
        "maleo" => {
            let back = turned(PI);
            a.to(0.35, Ease::Both, CROUCH, HOME)
                .to(0.6, Ease::Both, SCRATCH, back);
            for n in 0..7 {
                let mut dig = SCRATCH;
                dig.foot[n % 2] = v(-0.62, 0.5, SCRATCH.foot[n % 2].z);
                dig.fq[n % 2] = -1.1;
                let t = 0.62 + 0.2 * n as f32;
                a.to(t + 0.1, Ease::Out, dig, back)
                    .to(t + 0.19, Ease::In, SCRATCH, back);
            }
            a.to(2.25, Ease::Both, SQUASH, back)
                .to(2.5, Ease::Snap, HOLD, spot)
                .hold(0.3)
                .to(3.0, Ease::Both, SQUASH.mix(&HOLD, 0.6), low)
                .to(3.28, Ease::Out, HOLD, high(0.5))
                .to(3.52, Ease::In, SQUASH.mix(&HOLD, 0.6), low);
            s.add(0.7, who, Extra::Fountain(Shot::Sand, Limb::Feet, 1.4));
            s.add(2.32, who, Extra::Toss(Shot::Egg, 99.));
            s.sound(0.7, "pasir");
            s.sound(1.3, "pasir");
            s.sound(2.35, "tenaga");
            first = Pose {
                hip: v(0., 0.76, 0.),
                chest: v(0., 1.16, 0.),
                head: v(0.1, 1.6, 0.),
                th: v(0., 0.1, 0.18),
                tc: v(0., 0.05, 0.1),
                hand: [v(0.04, 2.02, -0.24), v(0.04, 2.02, 0.24)],
                foot: [v(0.1, 0.1, -0.24), v(0.24, 0.42, 0.3)],
                ..WIN
            };
            second = first.flip()
        }
        // Claws left and right, a roar into the camera and a leap.
        "harimau" => {
            let mut shake = BELLOW;
            shake.th = v(0., 0.05, 0.12);
            a.to(0.35, Ease::Both, CROUCH, HOME)
                .to(0.65, Ease::Out, CLAW, spot)
                .hold(0.1)
                .to(0.9, Ease::In, SLASH, low)
                .hold(0.12)
                .to(1.25, Ease::Out, CLAW.flip(), spot)
                .hold(0.1)
                .to(1.5, Ease::In, SLASH.flip(), low)
                .hold(0.12)
                .to(1.95, Ease::Out, GATHER, low)
                .to(2.1, Ease::Snap, BELLOW, spot);
            for n in 0..8 {
                let p = if n % 2 == 0 { shake } else { BELLOW };
                a.to(2.2 + 0.1 * n as f32, Ease::Both, p, spot);
            }
            a.to(3.1, Ease::Out, CROUCH, low)
                .to(3.32, Ease::Out, TUCK, high(0.7))
                .to(3.52, Ease::In, SLASH, low);
            for t in [0.76, 1.36] {
                s.add(t, who, Extra::Trail(Limb::Both, 0.2));
                s.sound(t, "ayun")
            }
            s.add(2.1, who, Extra::Fountain(Shot::Voice, Limb::Head, 0.8));
            s.sound(2.06, "auman");
            first = Pose {
                hand: [v(0.5, 1.62, -0.52), v(0.5, 1.62, 0.56)],
                th: v(-0.1, 0.05, 0.1),
                foot: [v(0.3, 0.1, -0.34), v(-0.2, 0.1, 0.36)],
                jaw: 0.8,
                big: [1.4; 2],
                open: true,
                ..WIN
            };
            second = Pose {
                hand: [v(0.74, 1.2, -0.3), v(0.2, 1.84, 0.64)],
                ..first.flip()
            }
        }
        // Somersault, arms from side to side, then it scratches its head.
        "orangutan" => {
            a.to(0.35, Ease::Both, CROUCH, HOME)
                .to(0.55, Ease::Both, SQUASH, spot)
                .to(
                    0.85,
                    Ease::Out,
                    TUCK,
                    Root {
                        roll: -PI,
                        ..high(0.9)
                    },
                )
                .to(1.15, Ease::In, SQUASH, Root { roll: -TAU, ..low })
                .to(1.16, Ease::Both, SQUASH, low);
            for n in 0..7 {
                let p = if n % 2 == 0 { SWAY } else { SWAY.flip() };
                a.to(1.42 + 0.23 * n as f32, Ease::Both, p, spot);
            }
            a.to(3.02, Ease::Out, SQUASH, low)
                .to(3.28, Ease::Out, REACH, high(0.75))
                .to(3.52, Ease::In, SQUASH, low);
            s.add(1.15, who, Extra::Dust(1.2));
            s.sound(0.6, "lompat");
            for n in 0..7 {
                s.sound(
                    1.4 + 0.23 * n as f32,
                    if n % 2 == 0 { "ayun" } else { "hindar" },
                )
            }
            first = Pose {
                hand: [v(0.08, 2.0, -0.16), v(0.08, 2.0, 0.16)],
                elbow: [v(0., 0., -1.), v(0., 0., 1.)],
                foot: [v(0.12, 0.1, -0.34), v(0.12, 0.1, 0.34)],
                th: v(0., 0., 0.14),
                jaw: 0.55,
                big: [1.2; 2],
                open: true,
                ..WIN
            };
            second = Pose {
                hand: [v(0.1, 1.92, -0.22), v(0.34, 0.86, 0.24)],
                elbow: [v(0., 0.2, -1.), v(-0.3, -0.2, 1.)],
                th: v(0., 0., -0.2),
                ..first
            }
        }
        // Bucks like in a rodeo and throws its horns up.
        "anoa" => {
            a.to(0.35, Ease::Both, PLANT, spot);
            for n in 0..3 {
                let t = 0.4 + 0.76 * n as f32;
                a.to(t + 0.2, Ease::Out, BUCK, high(0.15))
                    .to(t + 0.4, Ease::In, PLANT, low)
                    .to(t + 0.6, Ease::Out, REACH, high(0.25))
                    .to(t + 0.76, Ease::In, PLANT, low);
            }
            a.to(2.95, Ease::Out, DIP, low)
                .to(3.26, Ease::Out, TOSS, high(0.6))
                .to(3.52, Ease::In, SUMO, low);
            for n in 0..3 {
                let t = 0.8 + 0.76 * n as f32;
                s.add(t, who, Extra::Dust(1.3));
                s.sound(t, "hentak")
            }
            s.sound(2.98, "seruduk");
            first = Pose {
                hand: [v(0.06, 0.86, -0.46), v(0.06, 0.86, 0.46)],
                elbow: [v(-0.4, 0., -1.), v(-0.4, 0., 1.)],
                foot: [v(0.1, 0.1, -0.36), v(0.1, 0.1, 0.36)],
                th: v(-0.3, 0.35, 0.),
                tc: v(-0.1, 0.12, 0.),
                ..WIN
            };
            second = Pose {
                hand: [v(0.06, 0.86, -0.46), v(0.3, 1.98, 0.5)],
                th: v(0.2, 0.3, 0.),
                ..first
            }
        }
        // Climbs with heavy wings, circles, dives and stands with them wide open.
        "elang" => {
            a.to(0.35, Ease::Both, SQUASH, spot);
            for n in 0..6 {
                let t = 0.36 + 0.32 * n as f32;
                let y = 0.7 * smooth(n as f32 / 4.);
                let turn = |y, k: f32| Root {
                    yaw: spot.yaw + TAU * k / 6.,
                    ..high(y)
                };
                a.to(t + 0.16, Ease::Both, PRESS, turn(y + 0.2, n as f32 + 0.5))
                    .to(t + 0.32, Ease::Both, RAISE, turn(y + 0.1, n as f32 + 1.));
                s.show.sfx.push((t + 0.05, "angin"))
            }
            let a = &mut s.show.track[who];
            a.to(2.29, Ease::Both, RAISE, high(0.8))
                .to(2.6, Ease::Both, GLIDE, high(0.9))
                .hold(0.55)
                .to(3.52, Ease::In, SQUASH, low);
            s.add(0.4, who, Extra::Dust(1.6));
            s.add(0.5, who, Extra::Fountain(Shot::Wind, Limb::Feet, 1.6));
            s.sound(3.2, "ayun");
            first = Pose {
                chest: v(0.02, 1.18, 0.),
                head: v(0.08, 1.66, 0.),
                tc: v(0., 0.1, 0.),
                th: v(0.75, 0.1, 0.),
                hand: [v(-0.04, 1.56, -1.04), v(-0.04, 1.56, 1.04)],
                foot: [v(0.06, 0.1, -0.3), v(0.06, 0.1, 0.3)],
                jaw: 0.1,
                open: true,
                ..WIN
            };
            second = Pose {
                hand: [v(-0.04, 1.94, -0.78), v(-0.04, 1.94, 0.78)],
                th: v(-0.75, 0.1, 0.),
                jaw: 0.5,
                ..first
            }
        }
        // Two stamps, then it blows a fountain with its trunk.
        "gajah" => {
            let blow = Pose {
                th: v(0., 0.3, 0.),
                hand: [v(0.1, 1.3, -0.86), v(0.1, 1.3, 0.86)],
                jaw: 0.8,
                mood: Mood::Glad,
                ..BELLOW
            };
            a.to(0.35, Ease::Both, SUMO, spot)
                .to(0.65, Ease::Out, STOMP, spot)
                .to(0.85, Ease::In, SUMO, low)
                .to(1.2, Ease::Out, STOMP.flip(), spot)
                .to(1.4, Ease::In, SUMO, low)
                .to(1.7, Ease::Out, GATHER, low)
                .to(1.9, Ease::Snap, blow, spot);
            for n in 0..5 {
                let mut p = blow;
                p.th.x = 0.18 - 0.36 * (n % 2) as f32;
                a.to(2.1 + 0.2 * n as f32, Ease::Both, p, spot);
            }
            a.to(3.08, Ease::Out, SQUASH, low)
                .to(3.3, Ease::Out, REACH, high(0.45))
                .to(3.52, Ease::In, SUMO, low);
            for t in [0.85, 1.4] {
                s.add(t, who, Extra::Wave(1.1));
                s.add(t, who, Extra::Dust(1.6));
                s.sound(t - 0.04, "hentak")
            }
            s.add(1.9, who, Extra::Fountain(Shot::Water, Limb::Head, 1.));
            s.sound(1.86, "trompet");
            s.sound(2.2, "air");
            first = Pose {
                hand: [v(0.16, 1.72, -0.72), v(0.16, 1.72, 0.72)],
                foot: [v(0.12, 0.1, -0.4), v(0.12, 0.1, 0.4)],
                th: v(-0.1, 0.25, 0.),
                jaw: 0.8,
                big: [1.3; 2],
                ..WIN
            };
            second = Pose {
                hand: [v(0.2, 1.1, -0.8), v(0.2, 1.1, 0.8)],
                th: v(0.1, 0., 0.),
                jaw: 0.25,
                ..first
            }
        }
        // Too quick to follow, a whirl, and a game of peekaboo.
        _ => {
            a.to(0.35, Ease::Both, CROUCH, HOME);
            for n in 0..5 {
                let d = 1. - 2. * (n % 2) as f32;
                let t = 0.5 + 0.2 * n as f32;
                let to = |k: f32| Root {
                    x: spot.x + 0.4 * d * k,
                    ..spot
                };
                a.to(t + 0.08, Ease::Both, TUCK, Root { y: 0.32, ..to(0.2) })
                    .to(t + 0.17, Ease::Both, CROUCH, to(1.));
            }
            let hide = Pose {
                hand: [v(0.5, 1.6, -0.16), v(0.5, 1.6, 0.16)],
                hip: v(0., 0.6, 0.),
                chest: v(0.04, 0.98, 0.),
                head: v(0.14, 1.44, 0.),
                th: v(0., -0.1, 0.),
                big: [1.5; 2],
                open: true,
                ..STAND
            };
            a.to(1.6, Ease::Both, TWIRL, spot)
                .to(2.4, Ease::Both, TWIRL, turned(TAU * 3.))
                .to(2.41, Ease::Both, TWIRL, spot)
                .to(2.62, Ease::Both, hide, low)
                .hold(0.48)
                .to(3.28, Ease::Out, TOP, high(0.55))
                .to(3.52, Ease::In, SQUASH, low);
            s.add(0.45, who, Extra::Ghost(1.1));
            s.add(1.6, who, Extra::Trail(Limb::Tail, 0.8));
            for n in 0..5 {
                s.sound(0.5 + 0.2 * n as f32, "hindar")
            }
            s.sound(1.7, "ekor");
            s.sound(3.1, "lompat");
            first = Pose {
                hand: [v(0.34, 1.6, -0.46), v(0.34, 1.6, 0.46)],
                foot: [v(0.14, 0.1, -0.26), v(0.1, 0.3, 0.32)],
                th: v(0., 0., 0.22),
                big: [1.35; 2],
                open: true,
                mood: Mood::Plain,
                ..WIN
            };
            second = Pose {
                mood: Mood::Glad,
                ..first.flip()
            }
        }
    }
    // Both land hard and keep the pose until the end.
    let end = 3.52;
    let mut t = end + 0.22;
    s.show.track[who].to(t, Ease::Snap, first, spot).hold(0.7);
    t += 0.7;
    for n in 0.. {
        t += 0.4;
        if t > len {
            break;
        }
        let p = if n % 2 == 0 { second } else { first };
        let hop = Root { y: 0.12, ..spot };
        let a = &mut s.show.track[who];
        a.to(t - 0.2, Ease::Out, first.mix(&second, 0.5), hop)
            .to(t, Ease::In, p, spot);
    }
    s.show.peak = end;
    s.blow(end, who, Limb::Feet, 1.2, 0.);
    s.show.sfx.pop();
    s.add(end, who, Extra::Wave(1.5));
    s.add(end, who, Extra::Dust(2.));
    s.sound(end - 0.04, "hentak");
    // The other one sits up and claps, a good sport.
    let foe = 1 - who;
    let root = last[foe].1;
    let down = root.roll.abs() > 0.5;
    let k = &mut s.show.track[foe];
    let clap = |wide: f32| Pose {
        hand: [v(0.34, 0.86, -0.07 - wide), v(0.34, 0.86, 0.07 + wide)],
        jaw: 0.2,
        mood: Mood::Glad,
        ..DAZED
    };
    // Near enough to stay in the picture.
    let rest = Root {
        x: root.x.max(-0.35),
        yaw: root.yaw,
        roll: if down { root.roll - FRAC_PI_2 } else { 0. },
        ..HOME
    };
    if down {
        k.hold(1.9);
        s.show.extras.push((0., foe, Extra::Stars(2.)));
    }
    k.to(2.4, Ease::Both, DAZED, rest).hold(1.4);
    let mut t = 4.;
    while t < len {
        k.to(t, Ease::Both, clap(0.25), rest)
            .to(t + 0.12, Ease::In, clap(0.), rest);
        t += 0.3
    }
    s.sound(0.05, "menang");
    s.sound(end + 0.1, "sorak");
    s.show
}
/// Turns the outcome that the rules decided into something to watch. The seed
/// picks the moves, never the damage.
pub fn stage(act: &Act, kind: [usize; 2]) -> Show {
    let len = act.len();
    match *act {
        Act::Hit {
            who,
            seed,
            ult,
            dodged,
            ko,
            finale,
            ..
        } => {
            let mut s = Stage::new(seed, len);
            if finale {
                s.finale(who);
                return s.show;
            }
            let foe = 1 - who;
            let mut last = 9;
            // How many light blows lead up to the big one is a surprise.
            let n = if ult { 6 } else { s.dice.roll(4) };
            let k = HEROES[kind[who]].moves[s.dice.roll(4)];
            let need = need(k);
            let mut t = 0.5;
            let gap = if ult { 0.17 } else { 0.2 };
            if ult {
                s.charge(who);
                t = 1.75
            } else {
                s.show.track[who].to(0.26, Ease::Out, CROUCH, at(-0.1));
            }
            // Finishing moves that start far away need the room to do so.
            let close = GAP - 1.32;
            if n > 0 {
                s.show.track[who].to(t, Ease::In, DASH, at(close));
                s.add(t - 0.3, who, Extra::Dust(1.2));
                s.sound(t - 0.3, "ayun")
            }
            let mut away = 0.;
            for i in 0..n {
                let hit = t + 0.13 + gap * i as f32;
                let part = if dodged { 0. } else { 0.1 };
                s.light(who, hit, close + away, part, &mut last);
                if !dodged {
                    away += 0.05;
                    s.flinch(foe, hit, -away)
                }
            }
            let last_light = t + 0.13 + gap * n.saturating_sub(1) as f32 + 0.06;
            let done = if n == 0 { 1.35 } else { last_light + need };
            let big = if ult { 1.6 } else { 1. };
            s.show.peak = done;
            if n == 0 {
                s.add(done - 0.7, who, Extra::Dust(1.));
            }
            if dodged {
                // Light blows miss as well, the target sways out of their way.
                for i in 0..n {
                    let at0 = t + 0.13 + gap * i as f32;
                    let p = if i % 2 == 0 { LEAN } else { SQUASH };
                    s.show.track[foe].to(at0, Ease::Out, p, at(-0.12)).to(
                        at0 + 0.1,
                        Ease::Both,
                        STAND,
                        HOME,
                    );
                }
                s.dodge(foe, done);
                s.finish(who, k, done, 0., false, big);
                // Too much swing for nothing.
                let x = s.show.track[who].0.last().unwrap().root.x;
                s.show.track[who]
                    .to(done + 0.5, Ease::Out, DAZED, at(x))
                    .hold(0.25);
                s.sound(done + 0.35, "peluit")
            } else {
                let how = s.finish(who, k, done, -away, true, big);
                s.fall(foe, done, -away, how, ko, big);
                if ko {
                    s.sound(done, "ko")
                }
            }
            let last = s.show.track[who].0.last().unwrap().t;
            s.home(who, last + 0.1);
            // The big blow deals whatever the light ones left.
            let light: f32 = s.show.blows.iter().map(|b| b.share).sum::<f32>() - 1.;
            if let Some(b) = s.show.blows.iter_mut().find(|b| b.share == 1.) {
                b.share = 1. - light.max(0.)
            }
            s.show
        }
        Act::Clash { seed } => {
            let mut s = Stage::new(seed, len);
            let mid = GAP / 2. - 0.66;
            for who in 0..2 {
                s.show.track[who].to(0.22, Ease::Out, CROUCH, at(-0.08)).to(
                    0.55,
                    Ease::In,
                    DASH,
                    at(mid),
                );
                s.add(0.3, who, Extra::Dust(1.2))
            }
            s.sound(0.3, "ayun");
            let mut last = 9;
            // One swings, the other is not there, and the other way around.
            for k in 0..4 {
                let t = 0.72 + 0.27 * k as f32;
                let who = (k + s.dice.roll(2)) % 2;
                s.light(who, t, mid, 0., &mut last);
                let p = [LEAN, SQUASH][s.dice.roll(2)];
                s.show.track[1 - who].to(t, Ease::Out, p, at(mid - 0.1)).to(
                    t + 0.12,
                    Ease::Both,
                    STAND,
                    at(mid),
                );
                s.add(t - 0.05, 1 - who, Extra::Ghost(0.15))
            }
            let t = 2.05;
            for who in 0..2 {
                s.show.track[who]
                    .to(t - 0.2, Ease::Out, PULL, at(mid - 0.2))
                    .to(t, Ease::In, PUNCH, at(mid - 0.45))
                    .hold(0.14)
                    .to(
                        t + 0.4,
                        Ease::Out,
                        SQUASH,
                        Root {
                            tall: 0.95,
                            ..at(-0.2)
                        },
                    )
                    .to(len - 0.1, Ease::Both, STAND, HOME);
                s.add(t + 0.2, who, Extra::Dust(1.4))
            }
            s.show.peak = t;
            s.blow(t, 0, Limb::Right, 1.2, 0.);
            s.show.sfx.pop();
            s.sound(t, "bentrok");
            s.show
        }
        Act::Slip { gag, seed, .. } => {
            let mut s = Stage::new(seed, len);
            s.gag(gag, seed as usize % 2, kind);
            s.show
        }
    }
}
/// Loops for the time between the exchanges.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Idle {
    Ready,
    /// Answered right and cannot wait.
    Eager,
    /// Answered wrong.
    Sorry,
    Winner,
}
/// Company for one child at a question: waits, scratches its head now and then, dances or sighs.
pub fn friend(hero: usize, right: Option<bool>, t: f32) -> (Pose, Root) {
    let wait = t % 6.5;
    let (gag, s) = match right {
        Some(true) => (5, 0.25 + t % 1.6),
        Some(false) => return idle(Idle::Sorry, t),
        None if wait < 2.4 => (4, wait),
        None => {
            let sway = 0.1 * (t * 1.8).sin();
            let p = Pose {
                th: PAL.th + v(0.2, 0., sway),
                chest: PAL.chest + v(0., 0.01 * (t * 2.6).sin(), 0.3 * sway),
                ..PAL
            };
            return (p, HOME);
        }
    };
    let act = Act::Slip {
        gag,
        seed: 0,
        mute: [false; 2],
        dmg: 0,
    };
    stage(&act, [hero; 2]).track[0].at(s)
}
pub fn idle(kind: Idle, t: f32) -> (Pose, Root) {
    let beat = (t * 3.4).sin();
    match kind {
        Idle::Ready => (STAND, HOME),
        Idle::Eager => {
            let hop = (t * 7.).sin().abs();
            let p = STAND.mix(&GATHER, 0.35 + 0.25 * beat);
            (
                p,
                Root {
                    y: 0.09 * hop,
                    tall: 0.96 + 0.05 * hop,
                    ..HOME
                },
            )
        }
        Idle::Sorry => (
            Pose {
                th: v(-0.2 + 0.14 * beat, -0.3, 0.14 * beat),
                chest: v(0.06, 1.05, 0.),
                head: v(0.2, 1.47, 0.),
                hand: [v(0.2, 0.62, -0.42), v(0.16, 0.6, 0.46)],
                mood: Mood::Dizzy,
                ..STAND
            },
            HOME,
        ),
        Idle::Winner => {
            let hop = (t * 5.2).sin().max(0.);
            let p = if (t * 5.2 / TAU) as i32 % 2 == 0 {
                WIN
            } else {
                Pose {
                    foot: WIN.foot,
                    ..WIN.flip()
                }
            };
            (
                p,
                Root {
                    y: 0.32 * hop,
                    tall: 1. - 0.08 * (1. - hop) * (1. - hop),
                    ..HOME
                },
            )
        }
    }
}
/// Breathing, and blinking every few seconds, on top of any pose.
pub fn alive(p: &mut Pose, t: f32, side: usize) {
    let b = (t * 2.6 + side as f32 * 1.7).sin();
    p.chest.y += 0.012 * b;
    p.head.y += 0.018 * b;
    p.hand[0].y += 0.014 * b;
    p.hand[1].y += 0.012 * b;
    for (i, q) in p.tail.iter_mut().enumerate() {
        q.z += 0.035 * i as f32 * (t * 1.9 - i as f32 * 0.6).sin()
    }
    // A lizard tastes the air now and then.
    if p.tongue <= STAND.tongue {
        let u = (t + 0.8) % 2.6;
        p.tongue = 0.05
            + 0.25
                * if u < 0.7 {
                    (u * TAU * 1.43).sin().abs()
                } else {
                    0.
                }
    }
    let blink = (t + side as f32 * 1.3) % 3.7 < 0.11;
    if blink && p.mood == Mood::Plain {
        p.mood = Mood::Glad
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::tarung::GAGS;
    fn all(seed: u32) -> Vec<Act> {
        let blow = |who, ult, dodged, ko, finale| Act::Hit {
            who,
            seed,
            ult,
            dodged,
            dmg: 12,
            ko,
            finale,
        };
        let hit = |who, ult, dodged, ko| blow(who, ult, dodged, ko, false);
        vec![
            hit(0, false, false, false),
            hit(1, false, false, true),
            hit(1, true, false, false),
            hit(0, true, false, true),
            hit(0, false, true, false),
            hit(1, true, true, false),
            Act::Clash { seed },
            Act::Slip {
                gag: seed as u8 % GAGS,
                seed: seed / 3,
                mute: [false; 2],
                dmg: 10,
            },
            blow(0, true, false, true, true),
            blow(1, true, false, true, true),
        ]
    }
    /// Nobody was right: hands meet and bellies touch without passing through, big or small.
    #[test]
    fn salaman_dan_pelukan_pas() {
        for (a, b) in (0..81).map(|n| (n / 9, n % 9)) {
            let at = |gag, t| {
                let s = stage(
                    &Act::Slip {
                        gag,
                        seed: 0,
                        mute: [false; 2],
                        dmg: 10,
                    },
                    [a, b],
                );
                [0, 1].map(|i| s.track[i].at(t))
            };
            for (gag, t) in [(1, 1.3), (2, 0.95), (6, 1.75)] {
                let k = at(gag, t);
                let hand = [0, 1].map(|i| k[i].1.place(i).transform_point3(k[i].0.hand[1]));
                assert!((hand[0].distance(hand[1]) - 0.24).abs() < 0.01, "{a} {b} {gag}");
            }
            let k = at(3, 1.3);
            let gap = GAP - k[0].1.x - k[1].1.x - FRONT[a] - FRONT[b];
            assert!((-0.05..0.).contains(&gap), "{a} {b} {gap}");
        }
    }
    /// Every random fight starts and ends at home, never jumps, and deals its damage.
    #[test]
    fn tiap_adegan_utuh() {
        let mut ends = vec![];
        for seed in 1..400 {
            for act in all(seed) {
                let kind = [seed as usize % 9, seed as usize / 9 % 9];
                let s = stage(&act, kind);
                let finale = matches!(act, Act::Hit { finale: true, .. });
                for (who, k) in s.track.iter().enumerate() {
                    let note = format!("{act:?} P{} {kind:?}", who + 1);
                    assert!(k.0.windows(2).all(|w| w[0].t < w[1].t), "{note}");
                    let over = k.0.last().unwrap();
                    assert!(over.t <= s.len + 0.02, "{note} {} {}", over.t, s.len);
                    let beaten = matches!(act, Act::Hit { ko: true, who: w, .. } if w != who);
                    let (_, r) = k.at(s.len + 0.1);
                    // The last scene ends on four feet, with a bow.
                    let beaten = beaten && !finale;
                    assert!(beaten || r.x.abs() < 0.01 && r.y == 0., "{note} {}", r.x);
                    for f in 0..(s.len * 120.) as usize {
                        let (a, b) = (k.at(f as f32 / 120.).1, k.at((f + 1) as f32 / 120.).1);
                        // Quicker than any other scene and up to the sky, but never elsewhere at once.
                        let (x, y, high) = if finale { (0.5, 1.1, 23.1) } else { (0.12, 0.14, 1.7) };
                        assert!((a.x - b.x).abs() < x, "{note} {f} {} {}", a.x, b.x);
                        assert!((a.y - b.y).abs() < y, "{note} {f} {} {}", a.y, b.y);
                        let wide = if finale { -2.1..3.4 } else { -2. ..2.2 };
                        assert!(wide.contains(&a.x) && a.y > -0.6 && a.y < high, "{note} {} {}", a.x, a.y)
                    }
                }
                if finale {
                    assert!(s.peak + s.slow < s.land && s.land < s.len - 3.5, "{act:?}");
                    if !ends.contains(&s.land) {
                        ends.push(s.land)
                    }
                }
                let part: f32 = s.blows.iter().map(|b| b.share).sum();
                let hurt = matches!(act, Act::Hit { dodged: false, .. });
                assert!((part - f32::from(u8::from(hurt))).abs() < 0.01, "{part}");
                assert!(s.blows.iter().all(|b| b.t < s.len));
                assert!(
                    s.sfx.iter().all(|e| e.0 > 0.),
                    "a sound at zero is never heard"
                )
            }
        }
        // Every last scene has its turn, and each one lands at another time.
        assert_eq!(ends.len(), 5)
    }
    /// The dance starts from wherever both ended up and never jumps.
    #[test]
    fn selebrasi_menyambung() {
        for hero in 0..HEROES.len() {
            for act in all(5) {
                let who = hero % 2;
                let kind = [hero, 8 - hero];
                let end = stage(&act, kind);
                let last = [0, 1].map(|i| end.track[i].at(end.len));
                let s = win(kind, who, last, 8.);
                assert!(s.sfx.iter().all(|e| e.0 > 0.));
                for (k, from) in s.track.iter().zip(last) {
                    assert!(k.0.windows(2).all(|w| w[0].t < w[1].t), "{act:?}");
                    assert_eq!((k.at(0.).1.x, k.at(0.).1.y), (from.1.x, from.1.y));
                    assert!(k.0.last().unwrap().t <= 8.3 && s.peak < 8.);
                    for f in 0..960 {
                        let (a, b) = (k.at(f as f32 / 120.).1, k.at((f + 1) as f32 / 120.).1);
                        assert!((a.x - b.x).abs() < 0.12 && (a.y - b.y).abs() < 0.14, "{f}");
                        assert!(a.y > -0.6 && a.y < 1.7)
                    }
                }
            }
        }
    }
}
