//! Panen Buah, for children in classes 1 to 3. A boat asks for mangoes, each player picks
//! bunches of one, two or three. Nobody loses and no clock runs. The rules come first,
//! then the drawing.
use crate::{
    app::{Game, Look},
    gerak::{alive, friend, idle, skin, Idle, Mood, Pose, GAP, STAND, WIN},
    laga::{flash, lerp, pop, shout, smooth, spot},
    pads::Key,
    paint::*,
    tiga::{Actor, Cam, Fx, Model, Stage},
    tokoh::{FARM, HEROES},
};
use macroquad::{prelude::*, rand::gen_range};
use std::{f32::consts::PI, path::Path};

/// Most mangoes a boat asks for.
const MOST: usize = 10;
/// Seconds that a mango flies, and that a bunch needs to grow back.
const AIR: f32 = 0.6;
const GROW: f32 = 0.7;
/// Seconds of cheering before the boat leaves, and until the next one is there.
const CHEER: f32 = 3.;
const SAIL: f32 = 2.8;
/// Mangoes in the three bunches of each tree, from left to right.
pub const BUNCH: [[usize; 3]; 2] = [[2, 1, 3], [3, 1, 2]];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// A boat comes in. The old one leaves.
    Come,
    Fill,
    Cheer,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Boat {
    pub ask: usize,
    pub load: usize,
    hue: usize,
}
/// A mango in the air, into the boat or out of it into a basket.
struct Fly {
    who: usize,
    bunch: usize,
    /// Its place in the bunch and in the boat.
    nth: usize,
    slot: usize,
    out: bool,
    t: f32,
}
pub struct Panen {
    pub boat: Boat,
    next: Boat,
    old: Option<Boat>,
    pub phase: Phase,
    t: f32,
    fly: Vec<Fly>,
    /// The bunch each player stands under, and since when every bunch grows.
    pub at: [usize; 2],
    grown: [[f32; 3]; 2],
    /// Seconds since each player reached for something.
    act: [f32; 2],
    /// Seconds since the boat got too heavy.
    heavy: f32,
    /// How many boats came, the last number that was counted aloud and when.
    came: usize,
    count: (usize, f32),
    basket: [usize; 2],
    /// The small menu over the game and the button it points at.
    pub menu: Option<usize>,
    pub sfx: Vec<&'static str>,
}
/// Small numbers first, then any. Every third boat comes too full and wants some taken out.
fn order(n: usize, last: usize) -> Boat {
    let (ask, load) = match n {
        0 => (3, 0),
        1 => (5, 2),
        2 => (4, 6),
        3 => (8, 5),
        _ => {
            let k = gen_range(4, MOST);
            let ask = if k >= last { k + 1 } else { k };
            match n % 3 {
                2 if ask < MOST => (ask, gen_range(ask + 1, MOST + 1).min(ask + 3)),
                _ => (ask, gen_range(0, ask)),
            }
        }
    };
    Boat {
        ask,
        load,
        hue: n % 3,
    }
}
impl Panen {
    pub fn new() -> Self {
        let boat = order(0, 0);
        Self {
            boat,
            next: order(1, boat.ask),
            old: None,
            phase: Phase::Come,
            t: 0.,
            fly: vec![],
            at: [2, 0],
            grown: [[9.; 3]; 2],
            act: [9.; 2],
            heavy: 9.,
            came: 1,
            count: (0, 9.),
            basket: [0; 2],
            menu: None,
            sfx: vec!["air"],
        }
    }
    /// Mangoes that lie in the boat and do not fly any more.
    fn landed(&self) -> usize {
        self.boat.load - self.fly.iter().filter(|f| !f.out).count()
    }
    pub fn press(&mut self, i: usize, key: Key) {
        let to = match key {
            Key::Left | Key::Lb => self.at[i].saturating_sub(1),
            Key::Right | Key::Rb => (self.at[i] + 1).min(2),
            Key::A => return self.reach(i),
            _ => return,
        };
        if to != self.at[i] {
            self.at[i] = to;
            self.sfx.push("tick")
        }
    }
    /// Picks a bunch, or takes one mango out of a boat that is too full.
    fn reach(&mut self, i: usize) {
        let Boat { ask, load, .. } = self.boat;
        if self.phase == Phase::Cheer && self.t > 1. {
            self.t = CHEER
        }
        if self.phase != Phase::Fill || load == ask || self.act[i] < 0.3 {
            return;
        }
        // Only what lies in the boat can be taken out.
        if load > ask && self.fly.iter().any(|f| !f.out) {
            return;
        }
        let bunch = self.at[i];
        let mut throw = |nth: usize, slot, out| {
            self.fly.push(Fly {
                who: i,
                bunch,
                nth,
                slot,
                out,
                t: nth as f32 * -0.13,
            })
        };
        if load > ask {
            throw(0, load - 1, true);
            self.boat.load -= 1
        } else if self.grown[i][bunch] > GROW {
            let n = BUNCH[i][bunch];
            (0..n).for_each(|k| throw(k, load + k, false));
            self.boat.load += n;
            self.grown[i][bunch] = 0.
        } else {
            return;
        }
        self.act[i] = 0.;
        self.sfx.push("lompat")
    }
    pub fn advance(&mut self, dt: f32) {
        if self.menu.is_some() {
            return;
        }
        self.t += dt;
        self.heavy += dt;
        self.count.1 += dt;
        let waits = self.grown.iter_mut().flatten().chain(&mut self.act);
        waits.for_each(|t| *t += dt);
        let was = self.landed();
        for f in &mut self.fly {
            f.t += dt
        }
        for f in self.fly.extract_if(.., |f| f.t >= AIR) {
            if f.out {
                self.basket[f.who] += 1
            }
            self.sfx.push("tick")
        }
        if self.landed() > was {
            self.count = (self.landed(), 0.)
        }
        match self.phase {
            Phase::Come if self.t >= SAIL => {
                self.old = None;
                self.go(Phase::Fill);
                if self.boat.load > self.boat.ask {
                    self.heavy = 0.
                }
            }
            Phase::Fill if self.fly.is_empty() && self.boat.load == self.boat.ask => {
                self.go(Phase::Cheer);
                self.sfx.extend(["ok", "sorak"])
            }
            Phase::Fill if was <= self.boat.ask && self.landed() > self.boat.ask => {
                self.heavy = 0.;
                self.sfx.push("air")
            }
            Phase::Cheer if self.t >= CHEER => {
                self.old = Some(self.boat);
                self.boat = self.next;
                self.came += 1;
                self.next = order(self.came, self.boat.ask);
                self.go(Phase::Come);
                self.sfx.push("air")
            }
            _ => (),
        }
    }
    fn go(&mut self, phase: Phase) {
        self.phase = phase;
        self.t = 0.
    }
    /// What the owl says.
    fn say(&self) -> String {
        const WORDS: [&str; MOST + 1] = [
            "Nol", "Satu", "Dua", "Tiga", "Empat", "Lima", "Enam", "Tujuh", "Delapan", "Sembilan",
            "Sepuluh",
        ];
        let (ask, load) = (self.boat.ask, self.landed());
        match self.phase {
            Phase::Come if self.came == 1 => "Lihat, ada perahu datang!".into(),
            Phase::Come => "Dadah! Ada perahu lagi, nih!".into(),
            Phase::Cheer => format!("{}! Pas sekali. Berangkat!", WORDS[ask]),
            _ if load > ask + 1 => {
                format!("Ups, kelebihan! Mintanya cuma {ask}. Turunkan, ya.")
            }
            _ if load > ask => "Ups, kelebihan! Turunkan satu, ya.".into(),
            _ if load == 0 => format!("Perahunya minta {ask} mangga. Ayo petik!"),
            _ => format!("Perahunya minta {ask} mangga. Baru ada {load}."),
        }
    }
}

/// Metres in the picture: where a bunch hangs, in the order of `BUNCH`, for the left tree.
const HANG: [Vec3; 3] = [
    vec3(-5.6, 3.3, 0.95),
    vec3(-4.75, 3.45, 0.9),
    vec3(-3.85, 3.55, 0.7),
];
/// Middle of every fruit under the stem, for bunches of one, two and three.
const FRUIT: [&[Vec3]; 3] = [
    &[vec3(0., -0.62, 0.)],
    &[vec3(-0.27, -0.6, 0.), vec3(0.27, -0.72, 0.02)],
    &[
        vec3(-0.3, -0.56, 0.),
        vec3(0.3, -0.6, -0.02),
        vec3(0., -0.98, 0.1),
    ],
];
/// Ground under the animals, the sea, and the water line of a boat.
const LAND: f32 = 0.12;
const SEA: f32 = -0.3;
const MOOR: Vec3 = vec3(0., 0.04, 0.5);
const AFAR: Vec3 = vec3(6.1, 0.06, -22.);
/// The orangutan and the elephant, and their colours.
const WHO: [usize; 2] = [4, 7];
const TEAM: [u32; 2] = [0x3f86d6, 0xa05fc4];
const LEAF: u32 = 0x5fbd86;
/// Stretches up to a bunch.
const PICK: Pose = Pose {
    hand: [vec3(0.3, 2.14, -0.3), vec3(0.36, 0.98, 0.46)],
    open: true,
    ..WIN
};
/// Oh no, too many.
const GASP: Pose = Pose {
    hip: vec3(-0.04, 0.76, 0.),
    chest: vec3(-0.08, 1.16, 0.),
    head: vec3(-0.08, 1.62, 0.),
    tc: vec3(-0.5, 0., 0.),
    th: vec3(-0.5, 0., 0.),
    hand: [vec3(0.1, 1.5, -0.72), vec3(0.1, 1.5, 0.72)],
    jaw: 0.55,
    open: true,
    mood: Mood::Plain,
    ..STAND
};
/// Come and play!
const WAVE: Pose = Pose {
    hand: [vec3(0.2, 1.9, -0.66), vec3(0.2, 0.86, 0.52)],
    open: true,
    ..WIN
};
const MANGO: [&str; 2] = [
    "<linearGradient id='m' x1='1' y1='0' x2='0' y2='1'><stop stop-color='#ff8a4f'/><stop offset='.55' stop-color='#ffbe3c'/><stop offset='1' stop-color='#f3cf4a'/></linearGradient><g transform='rotate(14 50 54)'><ellipse cx='50' cy='54' rx='31' ry='37' fill='url(#m)' stroke='#d9703a' stroke-width='5'/><ellipse cx='55' cy='12' rx='16' ry='6.5' fill='#67bf6e' transform='rotate(-17 55 12)'/></g>",
    "<ellipse cx='50' cy='54' rx='31' ry='37' transform='rotate(14 50 54)' fill='#efe3c4' stroke='#b7a273' stroke-width='5' stroke-dasharray='13 9'/>",
];
const HOUSE: &str = "<path d='M12 48 50 14l38 34M22 42v42h56V42' fill='#fffdf7' stroke='#3d4f7c' stroke-width='11' stroke-linejoin='round' stroke-linecap='round'/><path d='M40 84V58h20v26z' fill='#ef7a72' stroke='#3d4f7c' stroke-width='6'/>";

fn hang(i: usize, k: usize) -> Vec3 {
    match i {
        0 => HANG[k],
        _ => HANG[2 - k] * vec3(-1., 1., 1.),
    }
}
/// Where the mangoes lie on the benches: five, five more in front, the rest on top.
fn slot(k: usize) -> Vec3 {
    let x = (k % 5) as f32 * 0.53;
    match k / 5 {
        0 => vec3(x - 1.06, 1.17, -0.28),
        1 => vec3(x - 1.06, 0.88, 0.3),
        _ => vec3(x - 0.53, 1.36, 0.06),
    }
}
pub struct Kebun {
    stage: Option<Stage>,
    thing: Option<Model>,
    fx: Fx,
    /// Where the animals stand, and how far the boat leans. Both follow slowly.
    x: [f32; 2],
    tilt: f32,
    clock: f32,
}
impl Kebun {
    pub fn new(root: &Path) -> Self {
        let mut stage = Stage::new(root);
        if let Ok(s) = &mut stage {
            if let Err(e) = s.load(&WHO, FARM) {
                stage = Err(e)
            }
        }
        let stage = stage.map_err(|e| eprintln!("Panggung 3D: {e}")).ok();
        let thing = stage.as_ref().and_then(|_| {
            Model::read(&root.join("assets/laga/panen-benda.bin"))
                .map_err(|e| eprintln!("Panen Buah: {e}"))
                .ok()
        });
        Self {
            stage,
            thing,
            fx: Fx::new(),
            x: [-4., 4.],
            tilt: 0.,
            clock: 0.,
        }
    }
    pub fn draw(&mut self, g: &mut Game, a: &Art) {
        let p = &g.farm;
        let t = a.t;
        let dt = (t - self.clock).clamp(0., 0.1);
        self.clock = t;
        let wide = (13.5f32.to_radians().tan() * a.bounds.h / 720.).atan();
        let cam = Cam {
            eye: vec3(0., 3.05, 15.4),
            at: vec3(0., 1.82, 0.),
            fov: 2. * wide.to_degrees(),
            roll: 0.,
        };
        let over = p.phase == Phase::Fill && p.landed() > p.boat.ask;
        self.tilt += (f32::from(over) - self.tilt) * (dt * 6.).min(1.);

        // The boats: one here, one that waits far away, one that leaves.
        let swim = |at: Vec3, yaw: f32, k: f32| {
            let roll = 0.018 * (t * 1.7 + k).sin() - 0.085 * self.tilt * (1. - k.min(1.));
            Mat4::from_translation(at + Vec3::Y * (0.035 * (t * 2.1 + k).sin()))
                * Mat4::from_rotation_y(yaw)
                * Mat4::from_rotation_z(roll)
        };
        let here = match p.phase {
            Phase::Come => {
                let v = smooth((p.t - if p.old.is_some() { 0.6 } else { 0. }) / 2.1);
                let far = (1. - v) * (1. - v);
                let at = vec3(AFAR.x * far, MOOR.y, lerp(AFAR.z, MOOR.z, v));
                swim(at, 1.1 * (v * PI).sin(), 0.)
            }
            Phase::Cheer => swim(
                MOOR + Vec3::Y * (0.16 * (p.t * 6.).sin().abs()),
                0.16 * (p.t * 3.).sin(),
                0.,
            ),
            Phase::Fill => swim(MOOR - Vec3::Y * (0.14 * self.tilt), 0., 0.),
        };
        let come = match p.phase {
            Phase::Fill if p.t < 2. => 1. - smooth(p.t / 2.),
            Phase::Come => 1.,
            _ => 0.,
        };
        let wait = swim(AFAR + Vec3::X * (14. * come), 0., 2.);
        let gone = p.old.map(|b| {
            let out = p.t / 1.9;
            let z = lerp(MOOR.z, 2.9, smooth(out / 0.4));
            (b, swim(vec3(13. * out * out, MOOR.y, z), 0., 1.))
        });

        // Mangoes that fly.
        let air: Vec<(Vec3, f32)> = p
            .fly
            .iter()
            .map(|f| {
                let boat = here.transform_point3(slot(f.slot));
                let d = f.who as f32 * 2. - 1.;
                let (from, to) = if f.out {
                    (boat, vec3(3.1 * d, 0.45, 0.6))
                } else {
                    let n = BUNCH[f.who][f.bunch];
                    (hang(f.who, f.bunch) + FRUIT[n - 1][f.nth], boat)
                };
                let u = (f.t / AIR).clamp(0., 1.);
                let up = 4. * u * (1. - u) * 0.9;
                (from.lerp(to, u) + Vec3::Y * up, u * 6.3)
            })
            .collect();

        // The animals walk to the bunch they want.
        let mut stance = vec![];
        for (i, &hero) in WHO.iter().enumerate() {
            let d = 1. - 2. * i as f32;
            let to = hang(i, p.at[i]).x - 0.12 * d;
            let step = to - self.x[i];
            self.x[i] += step * (dt * 9.).min(1.);
            let (mut pose, mut root) = friend(hero, None, t + 3. * i as f32);
            match p.phase {
                _ if g.seats[i].is_none() && i == 1 => {
                    pose = WAVE;
                    pose.hand[0].z += 0.16 * (t * 7.).sin();
                }
                Phase::Cheer => (pose, root) = idle(Idle::Winner, t + 0.3 * i as f32),
                _ if over && p.heavy < 1.6 => pose = GASP,
                _ => (),
            }
            let reach = p.act[i];
            if reach < 0.55 {
                pose = pose.mix(&PICK, smooth(reach / 0.1) * smooth((0.55 - reach) / 0.2));
            }
            alive(&mut pose, t, i);
            root.y += 0.25 * (step.abs() * 3.).min(1.) * (t * 14.).sin().abs();
            root.y += 0.22 * (PI * (reach / 0.4).min(1.)).sin();
            root.x = GAP / 2.;
            root.yaw -= 0.3;
            let place = Mat4::from_translation(vec3(self.x[i], LAND, 0.75))
                * Mat4::from_scale(Vec3::splat(1.12))
                * root.place(i);
            stance.push((pose, place))
        }

        self.fx.clear();
        for (i, (pose, place)) in stance.iter().enumerate() {
            for foot in pose.foot {
                let f = place.transform_point3(foot);
                let near = 1. - (f.y - LAND - 0.1).max(0.) / 0.7;
                if near > 0. {
                    self.fx.shade(vec3(f.x, LAND + 0.01, f.z), 0.4, 0.5 * near)
                }
            }
            if g.seats[i].is_some() {
                let at = vec3(self.x[i], LAND + 0.02, 0.75);
                self.fx.ring(at, 0.84, 0.2, col(PAPER));
                self.fx.ring(at + Vec3::Y * 0.01, 0.82, 0.1, col(TEAM[i]))
            }
        }
        // Rings on the water spread from every boat that is near.
        for (k, m) in [Some(here), gone.map(|b| b.1)]
            .into_iter()
            .flatten()
            .enumerate()
        {
            let at = m.transform_point3(Vec3::ZERO).with_y(SEA + 0.03);
            for n in 0..3 {
                let u = (t * 0.3 + n as f32 / 3. + 0.5 * k as f32).fract();
                let seen = (1. - u) * (u * 8.).min(1.);
                let r = 2.1 + (1.3 + self.tilt) * u;
                self.fx.ring(at, r, 0.07, clear(PAPER, 0.75 * seen))
            }
        }
        if p.phase == Phase::Cheer || over && p.heavy < 0.9 {
            let s = if over { p.heavy } else { p.t % 1. };
            for n in 0..14 {
                let dir = Vec2::from_angle(n as f32 * 0.449 + 0.2);
                let far = 1. + 1.1 * s + 0.1 * (n % 3) as f32;
                let y = SEA + 2.6 * s - 3.4 * s * s + 0.1;
                let at = vec3(MOOR.x + dir.x * 2.2 * far, y, MOOR.z + dir.y * 1.1 * far);
                self.fx.puff(at, 0.07, clear(0xe4fbff, 0.95))
            }
        }

        if let (Some(stage), Some(thing)) = (&self.stage, &self.thing) {
            let bones: Vec<_> = WHO
                .iter()
                .zip(&stance)
                .map(|(&k, (pose, _))| {
                    let m = stage.hero(k);
                    let drag = vec3(-0.15, 0.06 * (t * 2.3).sin(), 0.);
                    skin(pose, &HEROES[k], &m.rest, &m.len, drag)
                })
                .collect();
            let mut actors: Vec<Actor> = vec![];
            for (i, (pose, place)) in stance.iter().enumerate() {
                let hands = if pose.open { 3 << 3 } else { 3 << 1 };
                actors.push(Actor {
                    model: stage.hero(WHO[i]),
                    place: *place,
                    bones: &bones[i],
                    show: 1 | hands | 1 << (5 + pose.mood as u32) | 1 << 8,
                    flash: 0.,
                    glow: Vec4::ZERO,
                })
            }
            let mut put = |place: Mat4, show: u32| {
                actors.push(Actor {
                    model: thing,
                    place,
                    bones: &[],
                    show,
                    flash: 0.,
                    glow: Vec4::ZERO,
                })
            };
            let mango = |m: Mat4, k: usize| {
                m * Mat4::from_translation(slot(k))
                    * Mat4::from_rotation_z(0.14 * (k as f32 * 2.3).sin())
            };
            let face = match p.phase {
                Phase::Cheer => 7,
                _ if over => 6,
                _ => 5,
            };
            let mut boat = |b: Boat, m: Mat4, face: u32, load: usize| {
                put(m, 1 << 1 | 1 << (2 + b.hue) | 1 << face);
                (0..load).for_each(|k| put(mango(m, k), 1 << 8))
            };
            boat(p.boat, here, face, p.landed());
            boat(p.next, wait, 5, p.next.load);
            if let Some((b, m)) = gone {
                boat(b, m, 7, b.load)
            }
            for (at, turn) in &air {
                put(
                    Mat4::from_translation(*at) * Mat4::from_rotation_z(*turn),
                    1 << 8,
                )
            }
            for i in 0..2 {
                for k in 0..3 {
                    let s = pop((p.grown[i][k] - GROW + 0.3).max(0.)).min(1.1);
                    if p.grown[i][k] > GROW - 0.3 {
                        let swing = 0.05 * (t * 1.6 + (i * 3 + k) as f32).sin();
                        put(
                            Mat4::from_translation(hang(i, k))
                                * Mat4::from_scale(Vec3::splat(s))
                                * Mat4::from_rotation_z(swing),
                            1 << (8 + BUNCH[i][k]),
                        )
                    }
                }
                let at = vec3(3.1 * (i as f32 * 2. - 1.), -0.08, 0.6);
                put(Mat4::from_translation(at), 1 << 12);
                for n in 0..p.basket[i].min(3) {
                    let to = vec3(0.17 * (n as f32 - 1.), 0.5 + 0.12 * (n % 2) as f32, 0.05);
                    put(Mat4::from_translation(at + to), 1 << 8)
                }
            }
            let (w, h) = macroquad::miniquad::window::screen_size();
            let sun = vec4(0., 0., 0., 8.);
            stage.part(
                Rect::new(0., 0., w, h),
                sun,
                &cam,
                &actors,
                &self.fx,
                t,
                true,
            );
            a.flat()
        } else {
            a.scene(a.bounds, 0, 0)
        }
        let see = |v: Vec3| spot(&cam, v, a.bounds);
        sail(a, &see, wait, &p.next, p.next.load);
        if p.phase != Phase::Come || p.t > SAIL - 0.5 {
            let k = if p.phase == Phase::Come {
                pop(p.t - SAIL + 0.5)
            } else {
                1.
            };
            sail(a, &see, here * shrink(k), &p.boat, p.landed())
        }
        if let Some((b, m)) = gone {
            sail(a, &see, m, &b, b.load)
        }
        // Counting on, one number for every mango that lands.
        if p.phase != Phase::Come && p.count.0 > 0 {
            let at = see(here.transform_point3(slot(p.count.0 - 1) + Vec3::Y * 0.5));
            let up = vec2(0., -26. * smooth(p.count.1 / 0.5));
            flash(a, &p.count.0.to_string(), at + up, 50., SUN, p.count.1, 0.8)
        }
        if p.phase == Phase::Cheer {
            a.shower(p.t, [0xff8f7d, 0xffd36e, 0x8fe0b0, 0x8fc9ff])
        }
        let click = signs(g, a, &see, over, self.x);
        if let Some(k) = click {
            g.activate(k)
        }
    }
}
/// Shrinks what is written on a sail around its middle.
fn shrink(k: f32) -> Mat4 {
    let mid = vec3(0., 3.1, 0.);
    Mat4::from_translation(mid) * Mat4::from_scale(Vec3::splat(k)) * Mat4::from_translation(-mid)
}
/// The wish of a boat on its sail: the number, and rows of five with the mangoes it has.
fn sail(a: &Art, see: &impl Fn(Vec3) -> Vec2, m: Mat4, b: &Boat, load: usize) {
    let at = |x: f32, y: f32| see(m.transform_point3(vec3(x, y, -0.36)));
    let lean = at(0.5, 3.14) - at(-0.5, 3.14);
    let one = lean.length();
    let c = at(0., 3.55);
    a.figure(&b.ask.to_string(), c.x, c.y, 1.3 * one, INK);
    for k in 0..b.ask {
        let row = (b.ask - k / 5 * 5).min(5) as f32;
        let p = at(
            ((k % 5) as f32 - (row - 1.) / 2.) * 0.42,
            2.78 - 0.41 * (k / 5) as f32,
        );
        let kind = usize::from(k >= load);
        let s = 0.4 * one;
        svg(
            a,
            ["panen-isi", "panen-kosong"][kind],
            MANGO[kind],
            p,
            s,
            lean.to_angle(),
        )
    }
}
fn svg(a: &Art, key: &str, art: &str, p: Vec2, s: f32, turn: f32) {
    let src =
        || format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'>{art}</svg>");
    a.sprite(key, src, center(p.x, p.y, s, s), turn, 1.)
}
/// Everything flat: rings around the bunches, the owl, the buttons and the small menu.
fn signs(g: &Game, a: &Art, see: &impl Fn(Vec3) -> Vec2, over: bool, x: [f32; 2]) -> Option<usize> {
    let p = &g.farm;
    let mut click = None;
    let b = a.bounds;
    for i in 0..2 {
        for k in 0..3 {
            let n = BUNCH[i][k];
            let c = see(hang(i, k) - Vec3::Y * [0.6, 0.64, 0.7][n - 1]);
            let r = [44., 56., 64.][n - 1];
            if c.distance(a.mouse) < r && a.down {
                click = Some(i * 3 + k)
            }
            let ready = p.phase == Phase::Fill && !over && p.grown[i][k] > GROW;
            if p.at[i] != k || g.seats[i].is_none() || !ready {
                continue;
            }
            let r = r * (1. + 0.04 * (a.t * 5.).sin());
            draw_poly_lines(c.x, c.y, 64, r - 2., 0., 11., col(PAPER));
            draw_poly_lines(c.x, c.y, 64, r, 0., 6., col(TEAM[i]));
            let tag = c + vec2(r * 0.74 * (1. - 2. * i as f32), -r * 0.74);
            draw_circle(tag.x, tag.y, 22., col(PAPER));
            draw_circle(tag.x, tag.y, 18., col(TEAM[i]));
            a.figure(&n.to_string(), tag.x, tag.y, 28., SNOW)
        }
    }
    if g.seats[1].is_none() {
        // Any other stick will do, so this speaks the language of none that plays.
        let at = see(vec3(x[1], -0.3, 1.5));
        let hop = 3. * (a.t * 4.).sin();
        let r = center(at.x.min(b.right() - 110.), at.y + hop, 190., 44.);
        let look = g.looks(None);
        a.look
            .set(if look == Look::Keys { Look::Xbox } else { look });
        panel(r, mix(TEAM[1], SNOW, 0.72));
        a.label("Ⓐ  Ikut main!", r.center().x, r.center().y, 174., 23., INK)
    }
    // The owl and what it says.
    let foot = b.bottom() - 20.;
    a.buddy(center(b.x + 98., foot - 66., 150., 128.));
    let text = p.say();
    let w = text.chars().count() as f32 * 12.6 + 56.;
    let r = rect(b.x + 196., foot - 104., w, 62.);
    let tail = |d: f32, c: u32| {
        let y = r.center().y;
        draw_triangle(
            vec2(r.x + 2., y - d),
            vec2(r.x + 2., y + d),
            vec2(r.x - 2.2 * d, y),
            col(c),
        )
    };
    round(grow(r, 4.), 26., col(INK));
    tail(14., INK);
    round(r, 22., col(PAPER));
    tail(8., PAPER);
    a.text(&text, grow(r, -12.), 27., INK, false);
    // The buttons of everyone who plays, once for every kind of stick.
    let mut looks: Vec<Look> = (0..2)
        .filter(|&i| g.seats[i].is_some())
        .map(|i| g.looks(Some(i)))
        .collect();
    looks.dedup();
    for (row, look) in looks.into_iter().enumerate() {
        a.look.set(look);
        let y = foot - 32. - 62. * row as f32;
        let right = b.right() - 24.;
        let word = match p.phase {
            Phase::Come => continue,
            Phase::Cheer => "lanjut",
            _ if over => "turunkan",
            _ => "petik",
        };
        let w = if look == Look::Keys { 196. } else { 168. };
        let r = rect(right - w, y - 25., w, 50.);
        panel(r, mix(LEAF, SNOW, 0.55));
        a.label(&format!("Ⓐ {word}"), r.center().x, y, w - 16., 27., INK);
        if word == "petik" {
            let r = rect(r.x - 166., y - 25., 150., 50.);
            panel(r, ICE);
            arrow(r.x + 28., y, 11., 2, col(INK));
            arrow(r.x + 52., y, 11., 0, col(INK));
            a.label("pilih", r.x + 102., y, 80., 27., INK)
        }
    }
    a.look.set(g.looks(None));
    let home = rect(b.x + 20., b.y + 16., 118., 56.);
    if a.button(home, "", PAPER, false, 20.) {
        click = Some(6)
    }
    a.label("Ⓑ", home.x + 34., home.center().y, 54., 30., INK);
    svg(
        a,
        "panen-rumah",
        HOUSE,
        vec2(home.x + 82., home.center().y),
        42.,
        0.,
    );
    if let Some(at) = p.menu {
        click = click.filter(|_| false);
        veil(grow(b, 2.), 0., clear(INK, 0.45));
        panel(center(640., 350., 620., 300.), PAPER);
        shout(a, "Istirahat dulu?", 640., 268., 46., SUN);
        for (k, s, c) in [(0, "Main lagi", MINT), (1, "Pulang", PAPER)] {
            let r = center(500. + 280. * k as f32, 400., 244., 92.);
            if a.button(r, s, c, at == k, 36.) {
                click = Some(7 + k)
            }
        }
    }
    click
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wait(p: &mut Panen, secs: f32) {
        for _ in 0..(secs / 0.05) as usize {
            p.advance(0.05)
        }
    }
    fn ready(ask: usize, load: usize) -> Panen {
        let mut p = Panen::new();
        wait(&mut p, SAIL + 0.1);
        (p.boat.ask, p.boat.load) = (ask, load);
        p
    }
    #[test]
    fn panen_pas_lalu_perahu_berangkat() {
        let mut p = ready(8, 5);
        // Uli waits under three mangoes, so 5 and 3 is 8.
        p.press(0, Key::A);
        assert_eq!((p.boat.load, p.landed(), p.phase), (8, 5, Phase::Fill));
        // Nobody can spoil it while they fly.
        p.press(1, Key::A);
        assert_eq!(p.boat.load, 8);
        wait(&mut p, 1.);
        assert_eq!((p.landed(), p.phase), (8, Phase::Cheer));
        let next = p.next;
        wait(&mut p, CHEER);
        assert_eq!((p.phase, p.boat), (Phase::Come, next));
        p.press(0, Key::A);
        assert_eq!(p.boat, next, "Belum sampai, belum bisa diisi");
        wait(&mut p, SAIL);
        assert_eq!(p.phase, Phase::Fill)
    }
    #[test]
    fn panen_kelebihan_diturunkan_satu_satu() {
        let mut p = ready(8, 7);
        p.press(0, Key::A);
        wait(&mut p, 1.);
        assert_eq!((p.boat.load, p.phase), (10, Phase::Fill));
        // A bunch that was picked grows back, and holding on does not help.
        p.press(1, Key::A);
        p.press(1, Key::A);
        assert_eq!(p.boat.load, 9);
        p.press(0, Key::A);
        assert_eq!(p.boat.load, 8);
        wait(&mut p, 1.);
        assert_eq!((p.phase, p.basket), (Phase::Cheer, [1, 1]))
    }
    /// Each boat can be filled, never asks for the same number twice and never breaks.
    #[test]
    fn panen_selalu_bisa_selesai() {
        let (mut p, mut last) = (Panen::new(), 0);
        for _ in 0..300 {
            let b = p.boat;
            assert!(
                (3..=MOST).contains(&b.ask) && b.load != b.ask && b.load <= MOST,
                "{b:?}"
            );
            assert_ne!(b.ask, last);
            last = b.ask;
            wait(&mut p, SAIL + 0.1);
            for _ in 0..40 {
                let who = gen_range(0, 2);
                p.press(who, [Key::A, Key::Left, Key::Right][gen_range(0, 3)]);
                wait(&mut p, 0.2);
                assert!(p.boat.load <= p.boat.ask.max(b.load) + 2);
                if p.phase != Phase::Fill {
                    break;
                }
            }
            // Ones always get there.
            while p.phase == Phase::Fill {
                p.at[0] = 1;
                p.press(0, Key::A);
                wait(&mut p, 0.9)
            }
            wait(&mut p, CHEER);
            assert!(!p.say().is_empty());
            while p.phase == Phase::Cheer {
                p.advance(0.05)
            }
            p.sfx.clear()
        }
    }
}
