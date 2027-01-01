//! Shows a Balapan race: a view for every player, the karts, effects and the signs around.
//! The rules live in `balap`, the 3D drawing in `tiga`.
use crate::{
    app::*,
    balap::{Track, RED, *},
    gerak::*,
    laga::*,
    menu::SIDES,
    paint::*,
    play,
    tiga::{Actor, Cam, Fx, Model, Stage},
    tokoh::*,
};
use macroquad::prelude::*;
use std::{
    f32::consts::{PI, TAU},
    path::Path,
};

const GOLD: u32 = 0xffd257;
const HOT: u32 = 0xff9d5c;
/// Karts and things further away than this are specks.
const FAR: f32 = 170.;
/// Ends of the two exhausts, for the left one mirrored.
const PIPE: Vec3 = vec3(-1.25, 0.71, 0.345);
/// Seconds in which the kart lies in pieces, out of the two after a wrong answer.
const APART: f32 = 1.55;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Smoke,
    Star,
    Rock,
}
/// A bit of dust, a spark or a splinter.
struct Bit {
    kind: Kind,
    at: Vec3,
    v: Vec3,
    r: f32,
    /// Seconds so far and in all, and how hard it falls.
    t: f32,
    life: f32,
    fall: f32,
    low: f32,
    c: u32,
}
/// What one player sees and reads.
#[derive(Default)]
struct View {
    /// How much higher it looks over a cliff.
    lift: f32,
    /// How much closer it comes, to stay out of the houses.
    close: f32,
    yaw: f32,
    at: Vec3,
    eye: Vec3,
    /// How far the question card is open.
    here: f32,
    fov: f32,
    shake: f32,
    /// The shout in the middle, and when it came.
    word: Option<(String, u32, f32)>,
    hits: usize,
}
/// A kart on one frame.
struct Pic {
    at: Vec3,
    place: Mat4,
    bones: [Mat4; 6],
    sits: Mat4,
    skin: [Mat4; BONES],
    mood: u32,
    whole: bool,
    glow: Vec4,
    flash: f32,
}
pub struct Sirkuit {
    stage: Option<Stage>,
    kart: Option<Model>,
    thing: Option<Model>,
    icon: Vec<Texture2D>,
    view: Vec<Texture2D>,
    fx: Fx,
    bits: Vec<Bit>,
    eyes: [View; 2],
    tilt: [f32; KARTS],
    /// Rivals that just answered, and when.
    mark: [Option<(bool, f32)>; KARTS],
    /// The road from above, in a box of one by one.
    map: Vec<Vec2>,
    box0: (Vec2, f32),
    clock: f32,
    /// Who drives, and where. Another race starts all over.
    cast: (Vec<usize>, usize),
    dice: f32,
    /// The track of the page before a race.
    tour: Option<(usize, Track)>,
    /// A race that stands still, for the page where the players choose a kart.
    show: Option<(usize, Race)>,
}
fn heading(yaw: f32) -> Vec3 {
    vec3(yaw.cos(), 0., yaw.sin())
}
fn ease(from: &mut f32, to: f32, k: f32) {
    *from += (to - *from) * k.clamp(0., 1.)
}
impl Sirkuit {
    pub fn new(root: &Path) -> Self {
        let dir = root.join("assets/laga");
        let model = |name: &str| {
            Model::read(&dir.join(name))
                .map_err(|e| eprintln!("Balapan: {e}"))
                .ok()
        };
        let stage = Stage::new(root)
            .map_err(|e| eprintln!("Panggung 3D: {e}"))
            .ok();
        Self {
            kart: stage.as_ref().and_then(|_| model("kart.bin")),
            thing: stage.as_ref().and_then(|_| model("benda.bin")),
            stage,
            icon: ITEMS
                .iter()
                .map(|x| picture(&dir.join(format!("benda-{}.png", x.group()))))
                .collect(),
            view: TRACKS
                .iter()
                .map(|t| picture(&dir.join(format!("{}.jpg", t.file))))
                .collect(),
            fx: Fx::new(),
            bits: vec![],
            eyes: Default::default(),
            tilt: [0.; KARTS],
            mark: [None; KARTS],
            map: vec![],
            box0: (Vec2::ZERO, 1.),
            clock: 0.,
            cast: (vec![], 0),
            dice: 0.,
            tour: None,
            show: None,
        }
    }
    /// Small picture of a track, 16 by 9.
    pub fn view(&self, k: usize) -> &Texture2D {
        &self.view[k]
    }
    fn load(&mut self, heroes: &[usize], place: usize) {
        if let Some(Err(e)) = self.stage.as_mut().map(|s| s.load(heroes, place)) {
            eprintln!("Panggung 3D: {e}");
            self.stage = None
        }
    }
    /// Flies over a track, for the page where the players choose one.
    pub fn fly(&mut self, a: &Art, root: &Path, land: usize) {
        if self.tour.as_ref().is_none_or(|t| t.0 != land) {
            self.tour = Track::load(root, place(land).file).ok().map(|t| (land, t))
        }
        self.load(&[], land);
        let (Some((_, track)), Some(stage)) = (&self.tour, &self.stage) else {
            a.scene(a.bounds, 0, 0);
            return;
        };
        let s = a.t * 17.;
        let (from, to) = (track.at(s), track.at(s + 34.));
        let cam = Cam {
            eye: from.p + Vec3::Y * 7.5,
            at: to.p + Vec3::Y * 3.,
            fov: 52.,
            roll: 0.,
        };
        self.fx.clear();
        stage.draw(&cam, &[], &self.fx, a.t)
    }
    /// Both players in their karts behind the start, each on its own side of the page.
    pub fn garage(
        &mut self,
        a: &Art,
        root: &Path,
        land: usize,
        hero: [Option<usize>; 2],
        ready: [bool; 2],
    ) {
        let who = hero.map(|k| k.unwrap_or(0));
        self.load(&who, land);
        let (_, mut race) = match self.show.take().filter(|s| s.0 == land) {
            Some(s) => s,
            None => match Track::load(root, place(land).file) {
                Ok(t) => (land, Race::new(t, &[0], 0, 0)),
                Err(_) => {
                    a.scene(a.bounds, 0, 0);
                    return;
                }
            },
        };
        let road = race.track.at(13.);
        let (ahead, left) = (
            vec3(road.dir.x, 0., road.dir.y),
            vec3(road.dir.y, 0., -road.dir.x),
        );
        let view = lens(0., 470., 250., a.bounds);
        let world = |p: Vec3| road.p + left * p.x + Vec3::Y * p.y + ahead * p.z;
        race.karts.truncate(2);
        for (i, c) in race.karts.iter_mut().enumerate() {
            let side = i as f32 * 2. - 1.;
            // Whoever is not chosen yet stands out of sight.
            let far = if hero[i].is_some() { 0. } else { FAR * 2. };
            let p = world(vec3(side * (435. * 1.9 / 250. + far), 0., 0.));
            c.hero = who[i];
            (c.at, c.y) = (p.xz(), p.y);
            c.yaw = road.dir.y.atan2(road.dir.x) + side * 0.62;
            c.wheel = 0.5 * (a.t * 0.8 + i as f32).sin();
            c.done = ready[i].then_some(0.)
        }
        let pics: Vec<Pic> = (0..2).map(|k| self.pic(&race, k, 0., a.t)).collect();
        let cam = Cam {
            eye: world(view.eye),
            at: world(view.at),
            ..view
        };
        self.fx.clear();
        let k = usize::from(hero[0].is_none());
        self.scene(a, &race, &pics, 0, k, 1, &cam, a.t);
        self.show = Some((land, race))
    }
    fn n(&mut self) -> f32 {
        self.dice += 1.;
        hash(self.dice)
    }
    /// Some bits that fly apart from a point.
    #[allow(clippy::too_many_arguments)]
    fn throw(
        &mut self,
        kind: Kind,
        many: usize,
        at: Vec3,
        speed: f32,
        r: f32,
        life: f32,
        c: &[u32],
    ) {
        if self.bits.len() > 260 {
            return;
        }
        for k in 0..many {
            let d = TAU * (k as f32 + self.n()) / many as f32;
            let (out, up) = (
                speed * (0.5 + 0.7 * self.n()),
                speed * (0.35 + 0.8 * self.n()),
            );
            let fall = [-0.6, 9., 14.][kind as usize];
            let (r, life) = (r * (0.7 + 0.6 * self.n()), life * (0.7 + 0.5 * self.n()));
            self.bits.push(Bit {
                kind,
                at: at + vec3(d.cos(), 0.3, d.sin()) * 0.2,
                v: vec3(d.cos() * out, up, d.sin() * out),
                r,
                t: 0.,
                life,
                fall,
                low: at.y - 0.3,
                c: c[k % c.len()],
            })
        }
    }
    /// Turns what happened into sounds, words and splinters.
    fn hear(&mut self, race: &Race, news: Vec<(usize, News)>, sfx: &mut Vec<&'static str>) {
        for (k, what) in news {
            let c = &race.karts[k];
            let at = vec3(c.at.x, c.y + 0.5, c.at.y);
            let near = race
                .karts
                .iter()
                .any(|o| o.human.is_some() && o.at.distance(c.at) < 60.);
            if !near {
                continue;
            }
            let mine = c.human;
            let close = race
                .karts
                .iter()
                .any(|o| o.human.is_some() && o.at.distance(c.at) < 28.);
            let (song, word): (&str, Option<(String, u32)>) = match what {
                News::Ball => {
                    self.throw(Kind::Star, 9, at, 5., 0.3, 0.6, &[GOLD, SNOW, 0x9fe0ff]);
                    ("slow", None)
                }
                News::Right => {
                    self.mark[k] = Some((true, self.clock));
                    let row = c.streak;
                    let big = c.big.then_some(" Senjata besar!").unwrap_or("");
                    let star = row > 0 && row % STAR == 0;
                    (
                        "undi",
                        (row > 1).then(|| {
                            if star {
                                (format!("Kombo x{row}! Bintang jenius!"), GOLD)
                            } else {
                                (format!("Kombo x{row}!{big}"), SUN)
                            }
                        }),
                    )
                }
                News::Boom => {
                    self.mark[k] = Some((false, self.clock));
                    let paint = HEROES[c.hero].tint;
                    self.throw(
                        Kind::Rock,
                        16,
                        at,
                        6.5,
                        0.2,
                        1.3,
                        &[paint, 0xfff3df, 0x6b5a7a],
                    );
                    self.throw(Kind::Smoke, 12, at, 2.6, 0.55, 0.9, &[0xfff4e0, 0xffd9b0]);
                    self.throw(Kind::Star, 8, at, 6., 0.3, 0.7, &[GOLD, HOT]);
                    ("dor", Some(("DUAR!".into(), HOT)))
                }
                News::Use(item) => (
                    match item {
                        Item::Coconut | Item::Durian => "gelinding",
                        Item::Kite => "lompat",
                        Item::Rocket => "gas",
                        Item::Chili => "gas",
                        Item::Thunder => "petir",
                        Item::Shield | Item::Star => "perisai",
                    },
                    None,
                ),
                News::Hit => {
                    self.throw(Kind::Star, 10, at, 5.5, 0.32, 0.7, &[GOLD, SNOW, 0xffa36b]);
                    self.throw(Kind::Smoke, 6, at, 2., 0.4, 0.6, &[0xfff4e0]);
                    ("kena", Some(("Aduh!".into(), 0xff8f8f)))
                }
                News::Block => ("perisai", Some(("Tertangkis!".into(), 0x9fe0ff))),
                News::Boost if race.t < 0.1 => ("gas", Some(("Start kilat!".into(), SUN))),
                News::Boost => ("gas", None),
                News::Jump => ("lompat", None),
                News::Land => {
                    self.throw(
                        Kind::Smoke,
                        6,
                        at - Vec3::Y * 0.4,
                        1.8,
                        0.3,
                        0.5,
                        &[0xfff4e0],
                    );
                    ("", None)
                }
                News::Bump => ("selip", None),
                News::Lap => (
                    "putaran",
                    Some(if race.lap(k) + 1 == LAPS {
                        ("Putaran terakhir!".into(), SUN)
                    } else {
                        (format!("Putaran {}", race.lap(k) + 1), SNOW)
                    }),
                ),
                News::Done => (
                    "sorak",
                    Some((format!("FINIS! Juara {}", race.rank(k) + 1), GOLD)),
                ),
                News::Ready => ("tick", None),
                News::Skip => {
                    let word = match c.shy {
                        1 => Some(("Ambil bola tanya!".into(), SUN)),
                        _ => None,
                    };
                    ("", word)
                }
                News::Blast(at) => {
                    let paint = [GOLD, 0xff9db0, 0x9fe0ff, 0xb9f2b0];
                    self.throw(Kind::Star, 22, at, 9., 0.34, 0.9, &paint);
                    self.throw(Kind::Smoke, 9, at, 3.4, 0.6, 0.8, &[0xfff4e0, 0xffd9b0]);
                    ("dor", None)
                }
            };
            // Of the rivals only what flies about can be heard.
            let loud =
                matches!(what, News::Boom | News::Hit | News::Use(_) | News::Blast(_)) && close;
            if !song.is_empty() && (mine.is_some() || loud) {
                sfx.push(song)
            }
            if let (Some(i), Some((text, c))) = (mine, word) {
                if what == News::Boom || what == News::Hit {
                    self.eyes[i].shake = 0.35
                }
                self.eyes[i].word = Some((text, c, self.clock))
            }
        }
    }
    /// Smoke of the tyres, dust of the grass and the age of every bit.
    fn smoke(&mut self, race: &Race, dt: f32) {
        for b in &mut self.bits {
            b.t += dt;
            b.v.y -= b.fall * dt;
            b.at += b.v * dt;
            if b.at.y < b.low && b.kind != Kind::Smoke {
                b.at.y = b.low;
                b.v = vec3(b.v.x * 0.5, b.v.y.abs() * 0.35, b.v.z * 0.5)
            }
        }
        self.bits.retain(|b| b.t < b.life);
        for c in &race.karts {
            let half = race.track.at(c.run).half;
            let wild = c.d.abs() > half && c.v > 6. && c.air <= 0.;
            if c.air > 0. || c.slide == 0. && !wild || c.down.is_some() {
                continue;
            }
            if self.n() > dt * 45. {
                continue;
            }
            let colour = match c.charge {
                _ if c.slide == 0. => [0xb8dc8f, 0xe9d3a2],
                x if x < RED => [0xffffff, 0xf0ecff],
                x if x <= FULL => [0xffb45e, 0xffe08a],
                _ => [0xff8f8f, 0xffc2b0],
            };
            let side = if self.n() > 0.5 { 0.6 } else { -0.6 };
            let (go, out) = (heading(c.yaw + c.lean), heading(c.yaw + c.lean + PI / 2.));
            let at = vec3(c.at.x, c.y + 0.15, c.at.y) - go * 0.8 + out * side;
            let (r, pick) = (0.22 + 0.14 * self.n(), usize::from(self.n() > 0.5));
            let up = 0.6 + self.n();
            self.bits.push(Bit {
                kind: Kind::Smoke,
                at,
                v: heading(c.yaw) * c.v * 0.25 + Vec3::Y * up,
                r,
                t: 0.,
                life: 0.55,
                fall: -0.5,
                low: -99.,
                c: colour[pick],
            })
        }
    }
    /// Where a kart and its driver are, and how they look.
    fn pic(&mut self, race: &Race, k: usize, dt: f32, t: f32) -> Pic {
        let c = &race.karts[k];
        let road = race.track.at(c.run);
        let climb = road.slope * heading(c.yaw).xz().dot(road.dir);
        let goal = if c.air > 0.05 { 0.1 } else { climb.atan() };
        ease(&mut self.tilt[k], goal, dt * 9.);
        let (mut turn, mut flip, mut whole, mut size, mut mood) = (0., 0., true, 1., Mood::Plain);
        let mut dizzy = None;
        match c.down {
            Some((Down::Spin, u)) => {
                turn = TAU * 2. * smooth(u / Down::Spin.len());
                mood = Mood::Dizzy
            }
            Some((Down::Tumble, u)) => {
                flip = TAU * smooth(u / 1.1);
                mood = Mood::Dizzy
            }
            Some((Down::Boom, u)) => {
                whole = u > APART;
                if whole {
                    size = pop(u - APART)
                } else {
                    dizzy = Some(u)
                }
                mood = Mood::Dizzy
            }
            None if c.done.is_some() || c.turbo > 0.4 || c.star > 0. => mood = Mood::Glad,
            None => (),
        }
        let at = vec3(c.at.x, c.y, c.at.y);
        let hum = if c.v.abs() < 1. {
            0.008 * (t * 47. + k as f32).sin()
        } else {
            0.
        };
        let place = Mat4::from_translation(at + Vec3::Y * hum)
            * Mat4::from_rotation_y(-(c.yaw + c.lean + turn))
            * Mat4::from_translation(Vec3::Y * 0.5)
            * Mat4::from_rotation_z(self.tilt[k] + flip)
            * Mat4::from_rotation_x(c.lean * 0.14)
            * Mat4::from_translation(Vec3::Y * -0.5)
            * Mat4::from_scale(Vec3::splat(size));
        let mut bones = [Mat4::IDENTITY; 6];
        let hands = c.wheel * 0.9 - c.slide * 0.5;
        let mut wheel = Mat4::IDENTITY;
        if let Some(m) = &self.kart {
            wheel = m.rest[5];
            for (b, bone) in bones.iter_mut().enumerate().skip(1) {
                let move_ = match b {
                    1 | 2 => {
                        Mat4::from_rotation_y(-(c.wheel - c.slide * 0.8).clamp(-1., 1.) * 0.45)
                            * Mat4::from_rotation_z(-c.spin)
                    }
                    5 => Mat4::from_rotation_x(hands),
                    _ => Mat4::from_rotation_z(-c.spin),
                };
                *bone = m.rest[b] * move_ * m.rest[b].inverse()
            }
        }
        let hero = &HEROES[c.hero];
        let mut pose = match dizzy {
            Some(_) => DAZED,
            None if c.done.is_some() => {
                let mut p = drive(c.hero, wheel, 0.);
                // One fist goes up behind the finish.
                p.hand[1] = p.chest + vec3(0.12, 0.75 + 0.08 * (t * 9.).sin(), 0.42);
                p
            }
            None => drive(c.hero, wheel, hands),
        };
        pose.mood = mood;
        if dizzy.is_none() {
            // Looks and leans into the bend.
            let w = c.wheel * 0.5 + c.slide * 0.5;
            pose.head.z += 0.07 * w;
            pose.chest.z += 0.04 * w;
            pose.th.x -= 0.38 * w;
            pose.head.y += 0.012 * (t * 13. + k as f32 * 2.).sin()
        }
        alive(&mut pose, t, k);
        let skin = self.stage.as_ref().map_or([Mat4::IDENTITY; BONES], |s| {
            let m = s.hero(c.hero);
            let wind = vec3(-0.25 - c.v * 0.05, 0.12 * (t * 5. + k as f32).sin(), 0.);
            skin(&pose, hero, &m.rest, &m.len, wind)
        });
        let sits = match dizzy {
            // Thrown out of the seat, it lands on the road.
            Some(u) => {
                let high = (5. * u - 7.5 * u * u).max(0.);
                Mat4::from_translation(at + Vec3::Y * high) * Mat4::from_rotation_y(-c.yaw)
            }
            None => place,
        };
        let pulse = 0.5 + 0.5 * (t * 10.).sin();
        let glow = if c.star > 0. {
            clear([GOLD, 0xff9db0, 0x9fe0ff][(t * 9.) as usize % 3], 0.95).to_vec()
        } else if c.slow > 0. {
            clear(0x9aa8ff, 0.8).to_vec()
        } else if c.safe > 0. && c.ask.is_none() {
            clear(SNOW, 0.7 * pulse).to_vec()
        } else {
            Vec4::ZERO
        };
        Pic {
            at,
            place,
            bones,
            sits,
            skin,
            mood: pose.mood as u32,
            whole,
            glow,
            flash: match c.down {
                Some((_, u)) => (0.5 - u * 4.).max(0.),
                None => 0.,
            },
        }
    }
    /// Everything that is not solid.
    fn air(&mut self, race: &Race, pics: &[Pic], t: f32) {
        self.fx.clear();
        let near = |p: Vec3| {
            race.karts
                .iter()
                .any(|c| c.human.is_some() && c.at.distance(p.xz()) < 70.)
        };
        // Right before the lens it would only hide the road.
        let eyes = self.eyes.each_ref().map(|v| v.eye);
        let lens = |p: Vec3, r: f32| eyes.iter().any(|e| e.distance(p) < 3.4 + r);
        for b in &self.bits {
            let f = b.t / b.life;
            let size = b.r * (0.6 + 1.3 * f);
            if lens(b.at, size) {
                continue;
            }
            match b.kind {
                Kind::Smoke => self.fx.puff(b.at, size, clear(b.c, 0.85 * (1. - f * f))),
                Kind::Star => self.fx.star(b.at, b.r * (1. - f * f), b.t * 8., col(b.c)),
                Kind::Rock => {
                    let turn = Quat::from_rotation_x(b.t * 9.) * Quat::from_rotation_z(b.t * 7.);
                    let r = b.r * (1. - f * f * f);
                    self.fx.rock(b.at, r, turn, col(b.c))
                }
            }
        }
        for (k, (c, pic)) in race.karts.iter().zip(pics).enumerate() {
            if !near(pic.at) {
                continue;
            }
            let road = race.track.at(c.run).p.y + 0.03;
            let high = (pic.at.y - road).max(0.);
            let dark = 0.5 / (1. + high);
            let go = heading(c.yaw + c.lean);
            for (x, r) in [(0.45, 0.9), (-0.5, 0.95)] {
                let p = pic.at + go * x;
                self.fx.shade(vec3(p.x, road, p.z), r, dark)
            }
            if c.turbo > 0. && c.down.is_none() {
                for side in [-1., 1.] {
                    for n in 0..4 {
                        let f = (t * 7. + n as f32 / 4.).fract();
                        let p = vec3(PIPE.x - 0.9 * f, PIPE.y + 0.1 * f, PIPE.z * side);
                        let p = pic.place.transform_point3(p);
                        let c = [0xfff0a6, GOLD, HOT, 0xff7f6b][(f * 4.) as usize % 4];
                        self.fx.puff(p, 0.17 * (1.15 - f), clear(c, 0.9 - 0.5 * f))
                    }
                }
                let p = pic.place.transform_point3(vec3(-1.3, 0.6, 0.));
                self.fx.glow(p, 0.9, clear(HOT, 0.45))
            }
            if race.hunted(k) {
                // Everybody sees who is the target.
                let r = 1.75 + 0.15 * (t * 7.).sin();
                let p = vec3(pic.at.x, road + 0.02, pic.at.z);
                self.fx.ring(p, r, 0.34, clear(0xff5d6c, 0.9))
            }
            if c.star > 0. {
                for n in 0..5 {
                    let d = t * 5. + n as f32 * TAU / 5.;
                    let p = vec3(d.cos() * 1.3, 0.9 + 0.5 * (t * 3. + d).sin(), d.sin() * 1.3);
                    if !lens(pic.at + p, 0.2) {
                        self.fx.star(pic.at + p, 0.2, t * 4. + d, col(GOLD))
                    }
                }
            }
            if matches!(c.down, Some((Down::Boom, u)) if u < 0.3) {
                let u = c.down.map_or(0., |d| d.1);
                let p = pic.at + Vec3::Y * 0.9;
                self.fx
                    .burst(p, 1.9 * pop(u) * (1. - u * 2.), u * 3., col(HOT));
                self.fx
                    .ring(pic.at + Vec3::Y * 0.05, 1. + 9. * u, 0.5, clear(SNOW, 0.8))
            }
            if c.down.is_some() && !matches!(c.down, Some((Down::Tumble, _))) {
                let tall = if pic.whole { 2. } else { 1.55 };
                for n in 0..4 {
                    let d = t * 4.4 + n as f32 * TAU / 4.;
                    let p = vec3(d.cos() * 0.5, tall, d.sin() * 0.5);
                    let p = pic.sits.w_axis.truncate() + p;
                    if !lens(p, 0.13) {
                        self.fx.star(p, 0.13, t * 3. + d, col(GOLD))
                    }
                }
            }
            if c.slow > 0. && c.down.is_none() {
                for n in 0..3 {
                    let p = pic.at + vec3(0.4 * (n as f32 - 1.), 2.5 + 0.1 * (t * 3.).sin(), 0.);
                    self.fx.puff(p, 0.33, col(0x8d95c9))
                }
            }
        }
        for x in &race.shots {
            let p = race.track.place(x.s, x.d);
            if !near(p) {
                continue;
            }
            self.fx
                .shade(p + Vec3::Y * 0.03, if x.big { 0.8 } else { 0.5 }, 0.5);
            if x.kind == Item::Kite {
                // The tail shows the way it came.
                let way = if x.back() { -1. } else { 1. };
                let pts: Vec<Vec3> = (0..=10)
                    .map(|n| {
                        let back = n as f32 * 0.42;
                        let sway = 0.25 * (t * 9. - back * 3.).sin() * (back / 4.);
                        let s = x.s + way * (back - 4.2);
                        race.track.place(s, x.d + sway) + Vec3::Y * 1.5
                    })
                    .collect();
                self.fx.ribbon(&pts, 0.24, clear(0xff7fa8, 0.9))
            }
            if x.kind == Item::Rocket {
                let way = if x.back() { -1. } else { 1. };
                for n in 0..6 {
                    let f = (t * 6. + n as f32 / 6.).fract();
                    let p = race.track.place(x.s - way * (0.6 + 2.6 * f), x.d) + Vec3::Y * 0.9;
                    let c = [SNOW, GOLD, HOT, 0xff9db0][(f * 4.) as usize % 4];
                    self.fx.puff(p, 0.34 * (1.1 - f), clear(c, 0.9 - 0.6 * f))
                }
            }
        }
        for (n, b) in race.track.balls.iter().enumerate() {
            let p = race.track.place(b.x, b.y);
            if race.balls[n] <= 0.2 && near(p) {
                self.fx.shade(p + Vec3::Y * 0.03, 0.6, 0.4);
                self.fx.glow(p + Vec3::Y * 1., 1.1, clear(GOLD, 0.28))
            }
        }
    }
    /// The camera behind a player.
    fn look(&mut self, g: &Game, race: &Race, i: usize, k: usize, dt: f32, t: f32) -> Cam {
        let c = &race.karts[k];
        let v = &mut self.eyes[i];
        let goal = if c.v < -0.5 || c.down.is_some() {
            v.yaw
        } else {
            c.yaw - c.slide * 0.1
        };
        let off = (goal - v.yaw + PI).rem_euclid(TAU) - PI;
        v.yaw += off * (1. - (-dt * 5.5).exp());
        let at = vec3(c.at.x, c.y, c.at.y);
        // The kart runs a little ahead when it gets faster, and jumps less than it seems.
        let f = 1. - (-dt * 16.).exp();
        v.at += (at - v.at) * vec3(1., 0.55, 1.) * f;
        v.at +=
            (at - v.at).clamp_length_max(99.) * if (at - v.at).length() > 2.2 { 0.5 } else { 0. };
        let fast = if c.turbo > 0. { 9. } else { 0. };
        ease(&mut v.fov, fast, dt * 5.);
        v.shake = (v.shake - dt).max(0.);
        let wide = !g.duel;
        // The open card covers the lower part, so the kart goes up into the free one.
        let here = smooth(v.here);
        let (mut yaw, mut back, mut up, mut low) = (
            v.yaw,
            lerp(5., 6.4, here),
            lerp(2.35, 2.7, here),
            lerp(1.05, if wide { -0.55 } else { -0.75 }, here),
        );
        if race.t == 0. && g.count > 0. {
            // Once around the grid before the start.
            let u = smooth((g.count - 1.6) / 3.4);
            yaw += PI * 0.92 * u;
            back += 2.5 * u;
            up -= 0.6 * u
        }
        if let Some(end) = c.done {
            let u = smooth((race.t - end) / 1.4);
            yaw += u * (PI * 0.8 + 0.35 * (race.t - end));
            up -= 0.7 * u;
            low += 0.1 * u
        }
        // Behind a drop the cliff must not hide the kart.
        let hill = (1..5).fold(0., |high: f32, n| {
            let far = n as f32 * 2.;
            high.max((race.track.at(c.run - far).p.y + 0.4 - v.at.y) * back / far)
        });
        ease(&mut v.lift, (hill - up).clamp(0., 4.), dt * 12.);
        let mut eye = v.at - heading(yaw) * back + Vec3::Y * (up + v.lift);
        // Houses and boards begin behind the wall. A kart across the road would hide there.
        let (s, d) = race.track.near(eye.xz(), c.run);
        let out = d.abs() - race.track.at(s).half - 3.8;
        ease(&mut v.close, out.clamp(0., 4.), dt * 12.);
        eye += heading(yaw) * v.close + Vec3::Y * v.close * 0.35;
        let ground = race.track.at(c.run - 4.).p.y + 0.5;
        let off = vec3((t * 71.).sin(), (t * 93.).cos(), 0.) * v.shake * 0.35;
        v.eye = eye;
        Cam {
            eye: vec3(eye.x, eye.y.max(ground), eye.z) + off,
            at: v.at + heading(yaw) * (2.2 - v.close * 0.3) + Vec3::Y * low + off,
            fov: if wide { 52. } else { 60. } + v.fov,
            roll: 0.,
        }
    }
    pub fn draw(&mut self, g: &mut Game, a: &Art, laga: &Laga) {
        let Some(mut race) = g.race.take() else {
            return;
        };
        let news = std::mem::take(&mut race.news);
        let cast = (race.karts.iter().map(|c| c.hero).collect(), g.arena);
        let fresh = race.clock < self.clock || cast != self.cast;
        if fresh {
            self.cast = cast;
            self.begin(&race)
        }
        // The page before may have left another track on the stage.
        self.load(&self.cast.0.clone(), g.arena);
        let dt = (race.clock - self.clock).clamp(0., 0.1);
        self.clock = race.clock;
        let world = dt * race.pace;
        let mut sfx = vec![];
        self.hear(&race, news, &mut sfx);
        self.smoke(&race, world);
        let t = race.t + if race.t == 0. { a.t } else { 0. };
        let pics: Vec<Pic> = (0..KARTS).map(|k| self.pic(&race, k, world, t)).collect();
        self.air(&race, &pics, t);
        let n = g.n();
        let mut cams = vec![];
        for i in 0..n {
            let Some(k) = race.of(i) else { continue };
            let open = race.asks(i).is_some() || g.player[i].feedback > 0.;
            let v = &mut self.eyes[i];
            v.here = (v.here + if open { dt } else { -dt } / 0.28).clamp(0., 1.);
            if fresh {
                (v.here, v.hits) = (0., 0)
            }
            if race.karts[k].hits > v.hits {
                v.hits = race.karts[k].hits;
                v.word = Some(("Kena!".into(), GOLD, self.clock))
            }
            let cam = self.look(g, &race, i, k, dt, a.t);
            self.scene(a, &race, &pics, i, k, n, &cam, t);
            cams.push((k, cam))
        }
        a.flat();
        for (i, (k, cam)) in cams.iter().enumerate() {
            self.signs(g, a, laga, &race, i, *k, cam, &pics)
        }
        if n == 2 {
            draw_rectangle(637., a.bounds.y, 6., a.bounds.h, col(SNOW))
        }
        self.plan(&race, n);
        let wait = g.count > 0.;
        g.race = Some(race);
        if wait {
            lamps(g, a);
            return;
        }
        for i in 0..n {
            let here = smooth(self.eyes[i].here);
            if here > 0. {
                let card = Card::of(g, i);
                let tall = card.tall();
                let low = (1. - here) * (tall + 40.);
                clock(g, a, i, tall, low);
                question(g, a, i, &card, tall, low)
            }
        }
        g.sfx.append(&mut sfx);
        play::pause(g, a, center(640., 20., 122., 26.), "   ", 16., PAPER);
        play::stopwatch(g, a, 300.)
    }
    fn begin(&mut self, race: &Race) {
        self.bits.clear();
        self.mark = [None; KARTS];
        self.tilt = [0.; KARTS];
        self.clock = race.clock;
        let n = (race.track.len / 7.) as usize;
        let pts: Vec<Vec2> = (0..n)
            .map(|k| race.track.at(k as f32 * race.track.len / n as f32).p.xz())
            .collect();
        let low = pts.iter().copied().reduce(Vec2::min).unwrap_or_default();
        let top = pts.iter().copied().reduce(Vec2::max).unwrap_or_default();
        self.box0 = ((low + top) / 2., (top - low).max_element().max(1.));
        self.map = pts.iter().map(|p| self.spot(*p)).collect();
        for i in 0..2 {
            let Some(k) = race.of(i) else { continue };
            let c = &race.karts[k];
            self.eyes[i] = View {
                yaw: c.yaw,
                at: vec3(c.at.x, c.y, c.at.y),
                ..Default::default()
            }
        }
    }
    /// A point of the world on the small map, -0.5 to 0.5.
    fn spot(&self, p: Vec2) -> Vec2 {
        (p - self.box0.0) / self.box0.1
    }
    /// The 3D picture of one player.
    #[allow(clippy::too_many_arguments)]
    fn scene(
        &self,
        a: &Art,
        race: &Race,
        pics: &[Pic],
        i: usize,
        k: usize,
        n: usize,
        cam: &Cam,
        t: f32,
    ) {
        let (Some(stage), Some(kart)) = (&self.stage, &self.kart) else {
            a.scene(a.bounds, 0, 0);
            return;
        };
        let ahead = (cam.at - cam.eye).normalize_or_zero();
        let seen = |p: Vec3| {
            let d = p - cam.eye;
            d.length() < FAR && d.dot(ahead) > -3.
        };
        // Nobody stands between the lens and the own kart.
        let blocks = |p: Vec3| {
            let d = p + Vec3::Y * 0.9 - cam.eye;
            let deep = d.dot(ahead);
            deep < 4.7 && (d - ahead * deep).length() < 1.8
        };
        let mut actors = vec![];
        for (o, (c, pic)) in race.karts.iter().zip(pics).enumerate() {
            if !seen(pic.at) || o != k && blocks(pic.at) {
                continue;
            }
            if pic.whole {
                actors.push(Actor {
                    model: kart,
                    place: pic.place,
                    bones: &pic.bones,
                    show: 1 | 2 << c.hero,
                    flash: pic.flash,
                    glow: pic.glow,
                })
            }
            actors.push(Actor {
                model: stage.hero(c.hero),
                place: pic.sits,
                bones: &pic.skin,
                show: 1 | 3 << 1 | 1 << (5 + pic.mood) | 1 << 8,
                flash: pic.flash,
                glow: pic.glow,
            })
        }
        if let Some(model) = &self.thing {
            let mut add = |group: u32, place: Mat4| {
                actors.push(Actor {
                    model,
                    place,
                    bones: &[],
                    show: 1 << group,
                    flash: 0.,
                    glow: Vec4::ZERO,
                })
            };
            let put = |p: Vec3, yaw: f32, size: f32| {
                Mat4::from_translation(p)
                    * Mat4::from_rotation_y(-yaw)
                    * Mat4::from_scale(Vec3::splat(size))
            };
            for (n, b) in race.track.balls.iter().enumerate() {
                let p = race.track.place(b.x, b.y);
                let size = 1.45 * (1. - race.balls[n] / 0.3).clamp(0., 1.);
                if size > 0.01 && seen(p) {
                    let bob = 1.05 + 0.12 * (t * 2.6 + b.y).sin();
                    add(1, put(p + Vec3::Y * bob, t * 1.7 + b.y, size))
                }
            }
            for x in &race.shots {
                let p = race.track.place(x.s, x.d);
                if !seen(p) || cam.eye.distance(p) < 3.6 {
                    continue;
                }
                let way = race.track.at(x.s).dir;
                let yaw = way.y.atan2(way.x) + if x.back() { PI } else { 0. };
                let size = if x.big { 1.7 } else { 1. };
                let group = x.kind.group();
                match x.kind {
                    Item::Coconut => {
                        let r: f32 = 0.5 * size;
                        let roll = Mat4::from_rotation_z(-x.age * 15. / r.max(0.5) * 0.6);
                        add(group, put(p + Vec3::Y * r, yaw, size) * roll)
                    }
                    Item::Kite => add(group, put(p + Vec3::Y * 1.5, yaw, 1.5 * size)),
                    Item::Rocket => add(group, put(p + Vec3::Y * 0.9, yaw, 1.5 * size)),
                    _ => {
                        let p = p + Vec3::Y * (0.5 * size + x.high());
                        add(group, put(p, t + x.d, size))
                    }
                }
            }
            for (c, pic) in race.karts.iter().zip(pics).filter(|(_, p)| seen(p.at)) {
                if c.shield > 0. {
                    for n in 0..3 {
                        let d = t * 2.4 + n as f32 * TAU / 3.;
                        let p = pic.at + vec3(d.cos() * 1.5, 0.95, d.sin() * 1.5);
                        add(7, put(p, d, 0.8))
                    }
                }
                if let Some((Down::Boom, u)) = c.down.filter(|_| !pic.whole) {
                    // Pieces of the kart lie around until it pops up again.
                    let out = 1. - (1. - (u / 0.5).min(1.)).powi(2);
                    for n in 0..6 {
                        let d = n as f32 * TAU / 6. + 0.5;
                        let high = (6. * u - 9. * u * u).max(0.) + 0.25;
                        let p =
                            pic.at + vec3(d.cos(), high, d.sin()) * vec3(1.9 * out, 1., 1.9 * out);
                        if cam.eye.distance(p) > 3.6 {
                            add(9, put(p, d + u * 6. * (1. - out), 0.9))
                        }
                    }
                }
            }
        }
        let (w, h) = (screen_width(), screen_height());
        let r = if n == 2 {
            Rect::new(i as f32 * (w / 2.).floor(), 0., (w / 2.).ceil(), h)
        } else {
            Rect::new(0., 0., w, h)
        };
        stage.part(r, pics[k].at.extend(15.), cam, &actors, &self.fx, a.t, true)
    }
    /// Place, lap, weapon, slide and words of one player.
    #[allow(clippy::too_many_arguments)]
    fn signs(
        &self,
        g: &Game,
        a: &Art,
        laga: &Laga,
        race: &Race,
        i: usize,
        k: usize,
        cam: &Cam,
        pics: &[Pic],
    ) {
        let c = &race.karts[k];
        let duel = g.duel;
        let (x, wide) = if duel {
            (640. * i as f32, 640.)
        } else {
            (0., 1280.)
        };
        // The pause button hangs over the middle.
        let left = if i == 1 { x + 22. } else { x };
        let mid = x + wide / 2.;
        let b = a.bounds;
        let b = match (duel, i) {
            (false, _) => b,
            (_, 0) => rect(b.x, b.y, 640. - b.x, b.h),
            _ => rect(640., b.y, b.right() - 640., b.h),
        };
        let ahead = (cam.at - cam.eye).normalize_or_zero();
        // Signs over the heads of the others.
        for (o, pic) in pics.iter().enumerate().filter(|(o, _)| *o != k) {
            let (who, d) = (&race.karts[o], pic.at - cam.eye);
            let far = d.length();
            if far > 60. || d.dot(ahead) < 1. || race.t == 0. {
                continue;
            }
            let p = spot(cam, pic.at + Vec3::Y * 2.45, b);
            let size = (17. / far).clamp(0.45, 1.15);
            if p.x < b.x + 24. || p.x > b.right() - 24. {
                continue;
            }
            if let Some(n) = who.human {
                let r = center(p.x, p.y - 30. * size, 44. * size, 27. * size);
                round(grow(r, 2.5), 14. * size, col(INK));
                round(r, 12. * size, col(SIDES[n]));
                a.label(
                    ["P1", "P2"][n],
                    r.center().x,
                    r.center().y,
                    r.w,
                    21. * size,
                    INK,
                )
            }
            let age = self.mark[o]
                .map(|m| (m.0, self.clock - m.1))
                .filter(|m| m.1 < 1.1);
            if who.ask.is_some() || age.is_some() {
                let r = 23. * size;
                draw_circle(p.x, p.y, r + 2.5, col(INK));
                draw_circle(p.x, p.y, r, col(SNOW));
                match age.filter(|_| who.ask.is_none()) {
                    Some((true, _)) => star(p.x, p.y, r * 0.74, -0.31, col(GOLD)),
                    Some((false, _)) => a.label("X", p.x, p.y, 2. * r, 1.5 * r, 0xe0566a),
                    None => a.label("?", p.x, p.y, 2. * r, 1.6 * r, 0x5b6ee1),
                }
            }
        }
        if race.t == 0. {
            return;
        }
        // Streaks at the edge while a boost runs.
        if c.turbo > 0. && c.down.is_none() {
            let step = (a.t * 20.).floor();
            for n in 0..14 {
                let h = |m: f32| hash(step * 1.7 + n as f32 * m);
                let d = Vec2::from_angle(TAU * (n as f32 + h(3.1)) / 14.);
                let to = b.center() + d * b.size() * 0.5;
                let from = b.center() + d * b.size() * (0.36 + 0.06 * h(5.3));
                let side = d.perp() * 4.;
                draw_triangle(to + side, to - side, from, clear(SNOW, 0.5))
            }
        }
        let rank = race.rank(k);
        let colour = [GOLD, 0xe8eefb, 0xffb986]
            .get(rank)
            .copied()
            .unwrap_or(SNOW);
        shout(a, &(rank + 1).to_string(), left + 62., 66., 104., colour);
        shout(a, &format!("/{KARTS}"), left + 122., 88., 40., SNOW);
        let lap = (race.lap(k) + 1).min(LAPS);
        let text = format!("Putaran {lap}/{LAPS}");
        let edge = if duel { [158., 106.][i] } else { 124. };
        shout(
            a,
            &text,
            x + wide - edge,
            40.,
            if duel { 31. } else { 36. },
            SNOW,
        );
        if c.streak > 1 {
            a.flame(center(left + 40., 150., 32., 32.));
            shout(a, &format!("x{}", c.streak), left + 78., 152., 30., SNOW)
        }
        self.weapon(g, a, c, i, if duel { left + 226. } else { 250. });
        if c.slide != 0. && c.charge > 0.08 {
            let p = spot(cam, pics[k].at, b) + vec2(0., 34.);
            let (w, now) = (128., (c.charge / FULL).min(1.));
            let hot = c.charge >= RED;
            round(center(p.x, p.y, w + 10., 24.), 12., col(INK));
            round(center(p.x, p.y, w, 14.), 7., col(0x6c7896));
            let goal = rect(p.x - w / 2. + w * RED, p.y - 7., w * (1. - RED), 14.);
            round(goal, 7., col(0xffc9a1));
            let bar = rect(p.x - w / 2., p.y - 7., w * now, 14.);
            round(bar, 7., col(if hot { HOT } else { SNOW }));
            if hot {
                shout(a, "LEPAS!", p.x, p.y + 30., 26., SUN)
            }
        }
        // What comes for this kart, and why.
        let coming = race.shots.iter().find(|x| {
            let gap = race.track.gap(x.s, c.run) * if x.back() { -1. } else { 1. };
            x.target == Some(k) && (0. ..48.).contains(&gap)
        });
        let (y, free) = (if duel { 196. } else { 136. }, self.eyes[i].here < 0.5);
        if free && c.down.is_none() && (coming.is_some() || race.hunted(k)) {
            let blink = coming.is_some() && (a.t * 9.).sin() > 0.;
            let (text, w) = match coming {
                Some(_) => ("AWAS! Ada yang mengejar!", 372.),
                None => ("Kamu diincar! Ambil bola tanya", 372.),
            };
            let r = center(mid, y, w, 46.);
            round(grow(r, 3.), 21., col(INK));
            round(r, 18., col(if blink { SUN } else { 0xff7d86 }));
            let eye = vec2(r.x + 27., y);
            for (size, c) in [(16., SNOW), (11., 0xe0566a), (5.5, SNOW)] {
                draw_circle(eye.x, eye.y, size, col(c))
            }
            a.label(text, mid + 20., y, w - 64., 25., INK)
        }
        // Names of the road and of what stands beside it. The question card comes first.
        for side in [-1, 0, 1] {
            let Some((name, seen)) = race.track.sign(c.run, side) else {
                continue;
            };
            let y = if side == 0 { 690. } else { 644. };
            let drop = 110. * (1. - seen * (1. - self.eyes[i].here));
            let wide = (name.chars().count() as f32 * 11.5 + 40.).min(304.);
            let p = center(mid + side as f32 * 158., y + drop, wide, 38.);
            round(grow(p, 2.5), 13., col(INK));
            let (fill, ink) = if side == 0 {
                (0x3fb07f, SNOW)
            } else {
                (PAPER, INK)
            };
            round(p, 11., col(fill));
            a.label(name, p.center().x, p.center().y, wide - 16., 22., ink)
        }
        let big = vec2(mid, if duel { 250. } else { 236. });
        if c.lost > 0.8 {
            let size = 62. + 5. * (a.t * 8.).sin();
            shout(
                a,
                "PUTAR BALIK!",
                mid,
                big.y,
                if duel { size * 0.8 } else { size },
                HOT,
            )
        } else if let Some((s, c, at)) = &self.eyes[i].word {
            let size = if duel { 56. } else { 72. };
            let size = size * (16. / s.chars().count().max(16) as f32);
            // The card needs the eyes more than any cheer.
            if self.eyes[i].here < 0.5 || s == "DUAR!" {
                flash(a, s, big, size, *c, self.clock - at, 1.5)
            }
        }
        if race.t < 0.9 && self.eyes[i].word.is_none() {
            flash(
                a,
                "GAS!",
                big,
                if duel { 92. } else { 124. },
                SUN,
                race.t,
                0.9,
            )
        }
        if !duel {
            for (n, &o) in race.order.iter().enumerate() {
                let y = 206. + 50. * n as f32;
                let me = o == k;
                let who = &race.karts[o];
                let r = if me { 23. } else { 19. };
                draw_circle(44., y, r + 2.5, col(if me { SUN } else { INK }));
                draw_circle(44., y, r, col(mix(HEROES[who.hero].tint, SNOW, 0.45)));
                a.texture(center(44., y, 2. * r, 2. * r), laga.face(who.hero), false);
                shout(a, &(n + 1).to_string(), 78., y + 2., 22., SNOW)
            }
        }
    }
    fn weapon(&self, g: &Game, a: &Art, c: &Kart, i: usize, x: f32) {
        if c.item.is_none() && c.draw <= 0. {
            return;
        }
        let spin = c.draw > 0.;
        let (y, size) = (66., if c.big && !spin { 100. } else { 88. });
        let beat = if c.big {
            3. * (a.t * 8.).sin().abs()
        } else {
            0.
        };
        let r = center(x, y, size, size);
        round(
            grow(r, 5. + beat),
            28.,
            col(if c.big && !spin { HOT } else { INK }),
        );
        round(r, 24., col(SNOW));
        round(grow(r, -5.), 19., col(0xbfe4ff));
        // The wheel of weapons slows down and lands on the right one.
        let item = c.item.map_or(0, |i| i as usize);
        let k = if spin {
            (item + (c.draw * c.draw * 16.).ceil() as usize) % ITEMS.len()
        } else {
            item
        };
        a.texture(grow(r, -9.), &self.icon[k], false);
        if !spin {
            a.look.set(g.looks(Some(i)));
            let (key, back) = match (g.kb, g.looks(Some(i))) {
                (true, _) if i == 0 => ("Y", "U"),
                (_, Look::Keys) => ("Enter", "L"),
                _ => ("Ⓑ", "Ⓨ"),
            };
            // What is thrown has a button for each way.
            let low = y + size / 2. + 8.;
            let two = [(-41., key, 3, 78.), (41., back, 1, 78.)];
            let one = [(0., key, 0, 62.)];
            let aims = ITEMS[item].aims();
            for &(dx, key, turn, w) in if aims { &two[..] } else { &one[..] } {
                round(center(x + dx, low, w, 29.), 14., col(INK));
                round(center(x + dx, low, w - 4., 25.), 12., col(SUN));
                let text = if aims { dx - 9. } else { dx };
                a.label(key, x + text, low - 1., w - 26., 19., INK);
                if aims {
                    arrow(x + dx + w / 2. - 15., low, 8., turn, col(INK))
                }
            }
            let name = [
                "Kelapa",
                "Durian",
                "Layang-layang",
                "Cabai",
                "Petir",
                "Perisai",
                "Bintang",
                "Roket",
            ];
            let text = if c.big {
                format!("{} besar", name[item])
            } else {
                name[item].into()
            };
            shout(a, &text, x, y + size / 2. + 38., 23., SNOW)
        }
    }
    /// The small map with everyone on it.
    fn plan(&self, race: &Race, n: usize) {
        if race.t == 0. || self.map.is_empty() {
            return;
        }
        let (at, size) = if n == 2 {
            (vec2(640., 306.), 118.)
        } else {
            (vec2(1172., 168.), 168.)
        };
        if n == 2 {
            round(
                center(at.x, at.y, size + 26., size + 26.),
                26.,
                clear(SNOW, 0.82),
            )
        }
        for (w, c) in [(11., INK), (6.5, SNOW)] {
            for (k, p) in self.map.iter().enumerate() {
                let q = at + self.map[(k + 1) % self.map.len()] * size;
                let p = at + *p * size;
                draw_line(p.x, p.y, q.x, q.y, w * size / 168., col(c));
                draw_circle(p.x, p.y, w * size / 336., col(c))
            }
        }
        let start = at + self.map[0] * size;
        draw_circle(start.x, start.y, 5., col(HOT));
        for &k in race.order.iter().rev() {
            let c = &race.karts[k];
            let p = at + self.spot(c.at) * size;
            match c.human {
                Some(i) => {
                    draw_circle(p.x, p.y, 10., col(INK));
                    draw_circle(p.x, p.y, 7.5, col([SUN, SIDES[1]][i]))
                }
                None => {
                    draw_circle(p.x, p.y, 6.5, col(INK));
                    draw_circle(p.x, p.y, 4.5, col(HEROES[c.hero].tint))
                }
            }
        }
    }
}
/// Time that is left for the question, above its card.
fn clock(g: &Game, a: &Art, i: usize, tall: f32, low: f32) {
    let Some(q) = g.race.as_ref().and_then(|r| r.asks(i)) else {
        return;
    };
    let x = if g.duel { 328. + 624. * i as f32 } else { 640. };
    let y = 712. - tall + low - 27.;
    let hot = q.left <= 3.;
    let part = (q.left / q.full).clamp(0., 1.);
    round(center(x, y, 606., 26.), 13., col(INK));
    round(center(x, y, 598., 18.), 9., col(SNOW));
    round(
        rect(x - 299., y - 9., 598. * part, 18.),
        9.,
        col(if hot { 0xff8296 } else { 0x7fdcae }),
    );
    let beat = if hot {
        5. * (1. - q.left.fract()).powi(2)
    } else {
        0.
    };
    draw_circle(x, y, 25. + beat, col(INK));
    draw_circle(x, y, 22. + beat, col(if hot { 0xff8296 } else { SUN }));
    a.label(&q.left.ceil().to_string(), x, y, 44., 30. + beat, INK)
}
/// The lights before the start, and what each button does.
fn lamps(g: &Game, a: &Art) {
    let first = g.race.as_ref().is_some_and(|r| r.t == 0.);
    let n = g.count.ceil();
    let pop = (1. - (n - g.count) * 3.5).max(0.);
    if !first {
        draw_circle(640., 300., 92. + 14. * pop, col(INK));
        draw_circle(640., 300., 84. + 14. * pop, col(SUN));
        a.figure(&n.to_string(), 640., 300., 120. + 50. * pop, INK);
        return;
    }
    round(center(640., 84., 366., 118.), 34., col(INK));
    round(center(640., 84., 354., 106.), 29., col(0x4b5a80));
    for k in 0..3 {
        let x = 640. + (k as f32 - 1.) * 108.;
        let on = n <= 3. - k as f32;
        draw_circle(x, 84., 42., col(INK));
        draw_circle(x, 84., 36., col(if on { 0xff8296 } else { 0x7886ad }));
        if on {
            draw_circle(x - 11., 72., 9., clear(SNOW, 0.7))
        }
    }
    for i in 0..g.n() {
        let x = if g.duel { 322. + 636. * i as f32 } else { 640. };
        controls(g, a, i, center(x, 632., 600., 150.))
    }
}
/// What the buttons do while driving.
pub fn controls(g: &Game, a: &Art, i: usize, r: Rect) {
    a.look.set(g.looks(Some(i)));
    panel(r, PAPER);
    let keys = g.looks(Some(i)) == Look::Keys;
    let ps = g.looks(Some(i)) == Look::Ps;
    let list: [(&str, &str); 6] = match (g.kb, keys, i) {
        (true, _, 0) => [
            ("T", "gas"),
            ("G", "rem"),
            ("F H", "belok"),
            ("R", "lompat, tahan untuk selip"),
            ("Y", "lempar ke depan"),
            ("U", "lempar ke belakang"),
        ],
        (_, true, _) => [
            ("Panah atas", "gas"),
            ("Bawah", "rem"),
            ("Kiri kanan", "belok"),
            ("Shift", "lompat, tahan untuk selip"),
            ("Enter", "lempar ke depan"),
            ("L", "lempar ke belakang"),
        ],
        _ => [
            (if ps { "Ⓐ  R2" } else { "Ⓐ  RT" }, "gas"),
            (if ps { "Ⓧ  L2" } else { "Ⓧ  LT" }, "rem"),
            ("Analog", "belok"),
            (if ps { "L1  R1" } else { "LB  RB" }, "lompat, tahan untuk selip"),
            ("Ⓑ", "lempar ke depan"),
            ("Ⓨ", "lempar ke belakang"),
        ],
    };
    let who = format!(
        "{}. Tabrak bola tanya, jawab, dapat senjata!",
        HEROES[g.hero[i]].name
    );
    a.label(&who, r.center().x, r.y + 20., r.w - 30., 23., INK);
    for (k, (key, what)) in list.into_iter().enumerate() {
        // The long one gets the wider column.
        let (left, w) = [(r.x + 16., 244.), (r.x + 272., r.w - 288.)][usize::from(k > 2)];
        let y = r.y + 54. + (k % 3) as f32 * 37.;
        round(
            rect(left, y - 15., 112., 30.),
            14.,
            col([MINT, SKY, SUN, ROSE, ICE, ICE][k]),
        );
        a.label(key, left + 56., y, 104., 20., INK);
        a.label(what, left + 120. + (w - 120.) / 2., y, w - 124., 21., INK)
    }
}
