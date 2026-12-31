//! Shows a Tarung duel: camera, effects, health bars and the two question cards.
//! The rules live in `tarung`, the poses in `gerak` and the 3D drawing in `tiga`.
use crate::{app::*, gerak::*, menu::SIDES, paint::*, play, tarung::*, tiga, tokoh::*};
use macroquad::prelude::*;
use std::{f32::consts::TAU, path::Path};
use tiga::{Actor, Cam, Fx};

const GOLD: u32 = 0xffd257;
const DUST: u32 = 0xfff4e0;
const GRR: [&str; 5] = ["GRRR!", "HUH!", "ARGH!", "AAAH!", "UGH!"];
const BONK: [&str; 6] = ["DUAK!", "BUK!", "PLAK!", "BRAK!", "JEDER!", "TOENG!"];
/// Seconds that the question cards take to leave.
const LEAVE: f32 = 0.3;
type Stance = (Pose, Root);

pub struct Laga {
    stage: Option<tiga::Stage>,
    /// The map under the cursor, and since when.
    want: (usize, f32),
    /// Who fights, as a place in `HEROES`.
    hero: [usize; 2],
    face: Vec<Texture2D>,
    view: Vec<Texture2D>,
    fx: Fx,
    /// Round, question and phase on screen. Another one starts a new scene.
    scene: Option<(u8, u8, Phase)>,
    /// Seconds of this scene that were already played.
    now: f32,
    show: Option<Show>,
    /// Stances on the last frame, and those the current scene started from.
    last: [Stance; 2],
    from: [Stance; 2],
    cam: Cam,
    /// Health before this scene, and the pale trail behind the bars.
    old: [f32; 2],
    trail: [f32; 2],
    /// Part of the time bar that is shown. It runs after the real one.
    time: f32,
    sfx: Vec<&'static str>,
}
fn hash(n: f32) -> f32 {
    ((n * 12.9898).sin() * 43758.547).fract().abs()
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Camera that shows a fighter `tall` pixels high with the feet at `feet`.
fn lens(x: f32, feet: f32, tall: f32, b: Rect) -> Cam {
    let (px, fov) = (tall / 1.9, 27f32);
    let up = (feet - b.center().y) / px;
    let eye = 0.95 + 0.7 * ((1.2 - up) / 1.8).clamp(0., 1.);
    let far = b.h / (2. * px * (fov / 2.).to_radians().tan());
    Cam {
        eye: vec3(x, eye, far),
        at: vec3(x, up, 0.),
        fov,
        roll: 0.,
    }
}
/// Where a point of the world is on the 2D canvas.
fn spot(c: &Cam, p: Vec3, b: Rect) -> Vec2 {
    let q = Mat4::look_at_rh(c.eye, c.at, Vec3::Y).transform_point3(p);
    let s = b.h / (2. * (c.fov / 2.).to_radians().tan()) / -q.z.min(-0.1);
    b.center() + vec2(q.x, -q.y) * s
}
/// White letters with a dark edge, readable on any picture.
fn shout(a: &Art, s: &str, x: f32, y: f32, size: f32, c: u32) {
    for k in 0..12 {
        let d = Vec2::from_angle(k as f32 * TAU / 12.) * size * 0.085;
        a.figure(s, x + d.x, y + d.y + size * 0.03, size, INK)
    }
    a.figure(s, x, y, size, c)
}
/// Grows past its size and settles, `t` seconds after it came.
fn pop(t: f32) -> f32 {
    let u = (t / 0.22).clamp(0., 1.) - 1.;
    (1. + 2.7 * u * u * u + 1.7 * u * u).max(0.01)
}
/// Text that pops in and shrinks away `len` seconds later.
fn flash(a: &Art, s: &str, at: Vec2, size: f32, c: u32, t: f32, len: f32) {
    if (0. ..len).contains(&t) {
        let out = ((len - t) / 0.12).min(1.);
        shout(a, s, at.x, at.y, size * pop(t) * out, c)
    }
}
/// Layout of a question card, from top to bottom.
struct Card {
    ask: f32,
    pic: f32,
    /// The picture stands beside the text.
    side: bool,
    /// Height of a row of answers, and how many stand in it.
    row: f32,
    wide: usize,
}
impl Card {
    fn of(g: &Game, i: usize) -> Self {
        let q = &g.player[i].q;
        let v = &q.visual;
        let long = |s: &str, n: usize| -> f32 {
            s.lines()
                .map(|l| l.chars().count().div_ceil(n))
                .sum::<usize>() as f32
        };
        let side = v["photo"].is_string() || v["diagram"].is_string();
        let map =
            q.pins() || ["pin", "peraga"].iter().any(|k| v[k].is_object()) || v["route"].is_array();
        let pic = if side {
            160.
        } else if map {
            172.
        } else if q.audio().is_some() || v["shop"].is_object() {
            96.
        } else if let Some(s) = v["prompt"].as_str() {
            let tall = if s.chars().any(|c| c >= '\u{a980}') {
                58.
            } else {
                33.
            };
            (long(s, 40) * tall + if s.chars().count() < 14 { 30. } else { 17. }).clamp(50., 170.)
        } else {
            0.
        };
        let most = q.options.iter().map(|s| s.chars().count()).max();
        Self {
            ask: if side {
                0.
            } else {
                // The same box holds the lesson after a wrong answer.
                (6. + 30. * long(&q.text, 44)).max(if pic > 0. { 36. } else { 88. })
            },
            pic,
            side,
            row: if most > Some(15) { 52. } else { 46. },
            wide: g.wide(i),
        }
    }
    fn tall(&self) -> f32 {
        50. + self.ask + self.pic + (4 / self.wide) as f32 * (self.row + 9.) + 9.
    }
}
impl Laga {
    pub fn new(root: &Path) -> Self {
        let dir = root.join("assets/laga");
        let picture = |name: String| {
            let read = std::fs::read(dir.join(name)).ok();
            let image = read.and_then(|b| Image::from_file_with_format(&b, None).ok());
            image.map_or_else(Texture2D::empty, |i| Texture2D::from_image(&i))
        };
        let calm = idle(Idle::Ready, 0.);
        Self {
            stage: tiga::Stage::new(root)
                .map_err(|e| eprintln!("Panggung 3D: {e}"))
                .ok(),
            hero: [0, 1],
            face: HEROES
                .iter()
                .map(|h| picture(format!("{}.png", h.file)))
                .collect(),
            view: ARENAS
                .iter()
                .map(|a| picture(format!("kecil-{}.jpg", a.file)))
                .collect(),
            fx: Fx::new(),
            want: (0, 0.),
            scene: None,
            now: 0.,
            show: None,
            last: [calm; 2],
            from: [calm; 2],
            cam: lens(0., 690., 330., rect(0., 0., 1280., 720.)),
            old: [HP as f32; 2],
            trail: [HP as f32; 2],
            time: 1.,
            sfx: vec![],
        }
    }
    /// Portrait of an animal, 160 by 160.
    pub fn face(&self, hero: usize) -> &Texture2D {
        &self.face[hero]
    }
    /// Small picture of an arena, 320 by 180.
    pub fn view(&self, arena: usize) -> &Texture2D {
        &self.view[arena]
    }
    fn name(&self, i: usize) -> &'static str {
        HEROES[self.hero[i]].name
    }
    fn load(&mut self, heroes: &[usize], arena: usize) {
        if let Some(Err(e)) = self.stage.as_mut().map(|s| s.load(heroes, arena)) {
            eprintln!("Panggung 3D: {e}");
            self.stage = None
        }
    }
    /// Fills the window with an arena and the animals chosen so far, for the pages before
    /// a duel. Feet stand at `feet`, bodies are `tall` pixels high and `apart` from each other.
    #[allow(clippy::too_many_arguments)]
    pub fn stand(
        &mut self,
        a: &Art,
        hero: [Option<usize>; 2],
        arena: usize,
        ready: [bool; 2],
        feet: f32,
        tall: f32,
        apart: f32,
    ) {
        let list: Vec<usize> = hero.iter().flatten().copied().collect();
        // A map loads once the cursor rests on it, so flicking through them stays smooth.
        if self.want.0 != arena {
            self.want = (arena, a.t)
        }
        let now = self.stage.as_ref().and_then(tiga::Stage::arena);
        let soon = a.t - self.want.1 < 0.15;
        self.load(&list, now.filter(|_| soon).unwrap_or(arena));
        // The next duel starts a new scene.
        self.scene = None;
        let cam = lens(0., feet, tall, a.bounds);
        let x = GAP / 2. - apart * 1.9 / tall / 2.;
        let stance = [0, 1].map(|i| {
            let (mut p, r) = idle(if ready[i] { Idle::Winner } else { Idle::Ready }, a.t);
            alive(&mut p, a.t, i);
            (p, Root { x: x + r.x, ..r })
        });
        self.fx.clear();
        self.soles(&stance, hero);
        let drag = vec3(-0.25, 0.1 * (a.t * 2.3).sin(), 0.);
        self.bodies(a, &cam, hero, &stance, [drag; 2], [0.; 2], [Vec4::ZERO; 2])
    }
    /// Dark spots under the soles tie the feet to the floor.
    fn soles(&mut self, stance: &[Stance; 2], hero: [Option<usize>; 2]) {
        for (i, (p, r)) in stance
            .iter()
            .enumerate()
            .filter(|(i, _)| hero[*i].is_some())
        {
            for foot in p.foot {
                let f = r.place(i).transform_point3(foot);
                let near = 1. - (f.y - 0.1).max(0.) / 0.7;
                if near > 0. {
                    self.fx.shade(vec3(f.x, 0.005, f.z), 0.36, 0.5 * near)
                }
            }
        }
    }
    /// Draws the arena, the animals and all effects.
    #[allow(clippy::too_many_arguments)]
    fn bodies(
        &self,
        a: &Art,
        cam: &Cam,
        hero: [Option<usize>; 2],
        stance: &[Stance; 2],
        drag: [Vec3; 2],
        flash: [f32; 2],
        mut glow: [Vec4; 2],
    ) {
        let Some(stage) = &self.stage else {
            a.scene(a.bounds, 0, 0);
            return;
        };
        // Twins: the right one gets an outline.
        if hero[0].is_some() && hero[0] == hero[1] && glow[1] == Vec4::ZERO {
            glow[1] = clear(SIDES[1], 0.7).to_vec()
        }
        let bones = [0, 1].map(|i| {
            hero[i].map(|k| {
                let m = stage.hero(k);
                skin(&stance[i].0, &HEROES[k], &m.rest, &m.len, drag[i])
            })
        });
        let actor = |i: usize| {
            let (p, r) = &stance[i];
            let hands = if p.open { 3 << 3 } else { 3 << 1 };
            let eyes = 1 << (5 + p.mood as u32);
            Some(Actor {
                model: stage.hero(hero[i]?),
                place: r.place(i),
                bones: bones[i].as_ref()?,
                show: 1 | hands | eyes | 1 << 8,
                flash: 0.75 * flash[i],
                glow: glow[i],
            })
        };
        let actors: Vec<Actor> = [0, 1].into_iter().filter_map(actor).collect();
        stage.draw(cam, &actors, &self.fx, a.t)
    }
    /// Notices a new phase and gets its show ready.
    fn turn(&mut self, b: &Bout) {
        let scene = Some((b.round, b.asked, b.phase));
        if scene == self.scene && b.t >= self.now {
            return;
        }
        let hit = |act: Option<&Act>| match act {
            Some(&Act::Hit { who, dmg, .. }) => Some((1 - who, dmg)),
            _ => None,
        };
        self.scene = scene;
        self.now = 0.;
        self.from = self.last;
        self.old = b.side.map(|s| s.hp as f32);
        match b.phase {
            Phase::Intro => {
                self.show = Some(enter(b.len()));
                self.trail = self.old;
                self.cam = lens(0., 560., 200., rect(0., 0., 1280., 720.))
            }
            Phase::Act(k) => {
                self.show = Some(stage(&b.acts[k], self.hero));
                // The rules already took the health away. The bar waits for the blow.
                if let Some((foe, dmg)) = hit(b.acts.get(k)) {
                    self.old[foe] = (self.old[foe] + dmg as f32).min(HP as f32)
                }
            }
            // A beaten fighter stays down, so the last show goes on.
            Phase::Round => self.sfx.push("sorak"),
            Phase::Over => {
                let who = b.champ.unwrap_or(0);
                self.show = Some(win(self.hero, who, self.last, b.len()))
            }
            Phase::Ask | Phase::Reveal => self.show = None,
        }
    }
    fn stance(&self, b: &Bout, i: usize, s: f32, t: f32) -> Stance {
        let over = b.phase == Phase::Round;
        let down = over && matches!(b.acts.last(), Some(Act::Hit { ko: true, .. }));
        let kind = match b.side[i].right {
            _ if over && b.champ == Some(i) => Idle::Winner,
            _ if over => Idle::Sorry,
            Some(true) => Idle::Eager,
            Some(false) => Idle::Sorry,
            None => Idle::Ready,
        };
        let (p, r) = match &self.show {
            Some(show) if !over || down && kind == Idle::Sorry => show.track[i].at(s),
            _ => idle(kind, t),
        };
        // Every scene but the entrance takes over from the stance before it.
        let f = match b.phase {
            Phase::Intro => 1.,
            _ => smooth(b.t / 0.2),
        };
        (self.from[i].0.mix(&p, f), self.from[i].1.mix(&r, f))
    }
    pub fn draw(&mut self, g: &mut Game, a: &Art) {
        let Some(b) = &g.bout else { return };
        self.hero = g.hero;
        self.load(&g.hero, g.arena);
        self.turn(b);
        let t = b.t;
        let dt = (t - self.now).clamp(0., 0.05);
        // After the last blow the show stands still at its end. It must not start again.
        let over = b.phase == Phase::Round;
        let clock = |w: &Show, t: f32| w.clock(if over { w.len + t } else { t });
        let s = self.show.as_ref().map_or(t, |w| clock(w, t));
        if let Some(w) = &self.show {
            let was = clock(w, self.now);
            let new = w.sfx.iter().filter(|(at, _)| was < *at && *at <= s);
            self.sfx.extend(new.map(|(_, name)| *name))
        }
        self.now = t;
        let mut stance = [0, 1].map(|i| self.stance(b, i, s, a.t));
        self.last = stance;
        for (i, (p, _)) in stance.iter_mut().enumerate() {
            alive(p, a.t, i)
        }
        // Cards come and go around the fight.
        let cards = [0, 1].map(|i| Card::of(g, i));
        let tall = cards[0].tall().max(cards[1].tall());
        let here = match b.phase {
            Phase::Ask => smooth(t / 0.3),
            Phase::Reveal => smooth((b.len() - t) / LEAVE),
            _ => 0.,
        };
        self.look(b, a, s, dt, tall, here, &stance);
        self.world(b, a, s, &stance);
        if g.count > 0. {
            play::countdown(g, a);
            return;
        }
        let dance = b.phase == Phase::Over;
        if !dance {
            let held = (0..2).any(|i| b.open(i) && g.player[i].freeze > 0.);
            self.hud(b, a, s, dt, held)
        }
        self.words(b, a, s);
        if here > 0. {
            for (i, card) in cards.iter().enumerate() {
                question(g, a, i, card, tall, (1. - here) * (tall + 30.))
            }
        }
        g.sfx.append(&mut self.sfx);
        if !dance {
            play::pause(g, a, center(640., 110., 122., 25.), "   ", 16., PAPER)
        }
        play::stopwatch(g, a, 160.)
    }
    #[allow(clippy::too_many_arguments)]
    fn look(
        &mut self,
        b: &Bout,
        a: &Art,
        s: f32,
        dt: f32,
        tall: f32,
        here: f32,
        stance: &[Stance; 2],
    ) {
        let spot = [0, 1].map(|i| stance[i].1.place(i).transform_point3(vec3(0., 0.9, 0.)));
        let mid = (spot[0].x + spot[1].x) / 2.;
        let apart = (spot[0].x - spot[1].x).abs();
        let room = a.bounds;
        let act = match b.phase {
            Phase::Act(k) => Some(b.acts[k]),
            _ => None,
        };
        let mut cut = false;
        let mut want = match b.phase {
            Phase::Ask | Phase::Reveal if here > 0.5 => {
                // The fighters wait in the space between the bars and the cards.
                let feet = 698. - tall;
                lens(0., feet, (feet - 150.).clamp(105., 340.), room)
            }
            Phase::Intro => {
                let near = smooth(b.t / 1.4);
                lens(0., lerp(560., 668., near), lerp(190., 400., near), room)
            }
            Phase::Round => {
                let x = spot[b.champ.unwrap_or(0)].x;
                let mut c = lens(x * 0.45, 694., 320., room);
                c.eye.x += (b.t * 0.7).sin() * 1.1;
                c
            }
            Phase::Over => {
                // Walks around the dance, then close and from below for the last pose.
                let i = b.champ.unwrap_or(0);
                let x = lerp(spot[i].x, spot[1 - i].x, 0.13);
                let u = b.t - self.show.as_ref().map_or(0., |w| w.peak);
                let mut c = lens(x, 690., if u < 0. { 400. } else { 450. }, room);
                if u < 0. {
                    c.eye.x += 1.5 * (b.t * 1.2).sin()
                } else {
                    c.eye.x += 0.8 * (u * 0.6).cos();
                    c.eye.y = 0.55
                }
                c
            }
            _ => {
                let near = self
                    .show
                    .as_ref()
                    .map_or(0., |w| 1. - ((s - w.peak).abs() / 0.5).min(1.));
                let size = (520. - 62. * apart).clamp(300., 440.) + 50. * near;
                let high = (spot[0].y.max(spot[1].y) - 1.).max(0.);
                let mut c = lens(mid, 668. + 70. * high, size, room);
                c.eye.x += 0.5 * (s * 0.9).sin();
                c
            }
        };
        if let Some(Act::Hit { who, ult: true, .. }) = act {
            // The special move starts with a look into the eyes.
            if (0.12..1.5).contains(&s) {
                let d = 1. - 2. * who as f32;
                let x = spot[who].x;
                want.eye = vec3(x + d * 1.5, 1.35, 3.4 - 0.5 * s);
                want.at = vec3(x + d * 0.1, 1.38, 0.);
                want.roll = 0.07 * d;
                cut = s < 0.3
            } else {
                cut = (1.5..1.6).contains(&s)
            }
        }
        let f = if cut { 1. } else { 1. - (-dt * 7.).exp() };
        let c = &mut self.cam;
        c.eye += (want.eye - c.eye) * f;
        c.at += (want.at - c.at) * f;
        c.fov = lerp(c.fov, want.fov, f);
        c.roll = lerp(c.roll, want.roll, f)
    }
    /// The 3D picture. Everything in it follows from the time of the show.
    fn world(&mut self, b: &Bout, a: &Art, s: f32, stance: &[Stance; 2]) {
        self.fx.clear();
        let hero = self.hero.map(Some);
        self.soles(stance, hero);
        let mut shake = 0f32;
        let mut flash = [0f32; 2];
        let mut glow = [Vec4::ZERO; 2];
        if let Some(w) = &self.show {
            let ult =
                matches!(b.phase, Phase::Act(k) if matches!(b.acts[k], Act::Hit { ult: true, .. }));
            for (n, blow) in w.blows.iter().enumerate() {
                let u = s - blow.t;
                if !(0. ..0.7).contains(&u) {
                    continue;
                }
                let hit = blow.share > 0. || blow.size == 1.2;
                let at = mark(w, blow);
                // Moved towards the camera, or the bodies would hide it.
                let at = at + (self.cam.eye - at).normalize_or_zero() * 0.9;
                if hit {
                    shake += blow.size * 0.055 * (-u * 9.).exp();
                    if blow.share > 0. {
                        flash[1 - blow.who] = (1. - u / 0.13).max(flash[1 - blow.who]).max(0.)
                    }
                    if u < 0.2 {
                        let r = blow.size * 0.52 * pop(u * 2.2) * (1. - smooth((u - 0.1) / 0.1));
                        self.fx.burst(at, r, n as f32 * 1.3, col(GOLD));
                        self.fx.glow(at, r * 2.2, clear(SNOW, 0.5))
                    }
                }
                let many = if hit {
                    (6. + 9. * blow.size) as usize
                } else {
                    3
                };
                for k in 0..many {
                    let h = |m: f32| hash(n as f32 * 7.1 + k as f32 * m);
                    let d = TAU * (k as f32 + h(3.7)) / many as f32;
                    let v = (1.6 + 2.6 * h(5.3)) * (0.6 + 0.5 * blow.size);
                    let way = vec3(d.cos() * v, d.sin() * v + 0.8, 0.9 * h(9.1));
                    let p = at + way * u + vec3(0., -4.4 * u * u, 0.);
                    let r = (0.05 + 0.06 * h(2.9)) * (0.7 + 0.4 * blow.size) * (1. - u / 0.7);
                    let c = [GOLD, SNOW, 0xffa36b][k % 3];
                    if hit {
                        self.fx.star(p, r * 1.5, d + u * 9., col(c))
                    } else {
                        self.fx.puff(p, r, clear(SNOW, 0.6 * (1. - u / 0.7)))
                    }
                }
            }
            for &(at, who, e) in &w.extras {
                let u = s - at;
                if u < 0. {
                    continue;
                }
                let foot = |t: f32| {
                    let p = place(w, who, t);
                    vec3(p.x, 0.04, p.z)
                };
                match e {
                    Extra::Dust(k) if u < 0.65 => {
                        let f = u / 0.65;
                        for n in 0..9 {
                            let h = hash(n as f32 * 3.1 + at);
                            let d = TAU * (n as f32 + h) / 9.;
                            let out = k * (0.25 + 0.6 * (1. - (1. - f) * (1. - f)));
                            let p = vec3(d.cos() * out, 0.09 + 0.3 * h * f, d.sin() * out * 0.6);
                            let r = k * (0.1 + 0.08 * h) * (1. - 0.7 * f * f);
                            let c = clear(DUST, 0.95 * (1. - f * f));
                            self.fx.puff(foot(at) + p, r, c)
                        }
                    }
                    Extra::Wave(k) if u < 0.75 => {
                        let f = u / 0.75;
                        let d = 1. - 2. * who as f32;
                        let o = foot(at) + vec3(d * 0.25, 0., 0.);
                        for (lag, c) in [(0., SNOW), (0.16, GOLD)] {
                            let f = (f - lag).max(0.) / (1. - lag);
                            let c = clear(c, 0.9 * (1. - f));
                            self.fx
                                .ring(o, 0.3 + 2.6 * k * f.sqrt(), 0.3 * k * (1. - f), c)
                        }
                        for n in 0..10 {
                            let h = hash(n as f32 * 5.7 + at);
                            let d = TAU * (n as f32 + h) / 10.;
                            let out = k * (0.4 + (0.8 + h) * u * 1.6);
                            let up = u * (2.4 + 1.8 * h) - 5. * u * u;
                            let p = vec3(d.cos() * out, up.max(0.), d.sin() * out * 0.7);
                            let turn = Quat::from_rotation_x(u * 9.) * Quat::from_rotation_y(d);
                            let c = col([0xe9b58e, 0xf4d3ae][n % 2]);
                            self.fx
                                .rock(o + p, 0.07 * k * (0.7 + h) * (1. - f * f), turn, c)
                        }
                    }
                    Extra::Trail(l, d) if u < d + 0.14 => {
                        let end = s.min(at + d);
                        let from = (s - 0.15).max(at);
                        if end > from {
                            let pts: Vec<Vec3> = (0..=14)
                                .map(|k| limb(w, who, lerp(from, end, k as f32 / 14.), l))
                                .collect();
                            let big = if ult { 0.44 } else { 0.3 };
                            let c = if ult {
                                GOLD
                            } else {
                                HEROES[self.hero[who]].tint
                            };
                            let fade = 1. - ((u - d) / 0.14).max(0.);
                            self.fx.ribbon(&pts, big, clear(c, 0.9 * fade))
                        }
                    }
                    Extra::Charge(d) if u < d + 0.15 => {
                        let k = smooth(u / 0.4) * (1. - smooth((u - d) / 0.15));
                        let o = place(w, who, s);
                        let c = HEROES[self.hero[who]].tint;
                        glow[who] = clear(c, 0.9 * k).to_vec();
                        self.fx
                            .glow(o + vec3(0., 0.2, -0.3), 1.5, clear(c, 0.5 * k));
                        for n in 0..18 {
                            let h = hash(n as f32 * 4.3);
                            let f = 1. - (u * 1.7 + h).fract();
                            let d = TAU * hash(n as f32 * 8.9) + u * 3.;
                            let far = 0.35 + 1.3 * f;
                            let p = vec3(d.cos() * far, d.sin() * far, 0.5);
                            let r = 0.07 * k * (1.2 - f);
                            self.fx.star(o + p, r, u * 6. + d, col([GOLD, SNOW][n % 2]))
                        }
                        for n in 0..3 {
                            let pts: Vec<Vec3> = (0..=16)
                                .map(|m| {
                                    let f = m as f32 / 16.;
                                    let d = u * 9. + n as f32 * TAU / 3. + f * 3.4;
                                    let r = 0.85 - 0.25 * f;
                                    o + vec3(d.cos() * r, -0.85 + 1.7 * f, d.sin() * r)
                                })
                                .collect();
                            self.fx.ribbon(&pts, 0.12, clear(c, 0.7 * k))
                        }
                    }
                    Extra::Stars(d) if u < d => {
                        let k = (u / 0.15).min((d - u) / 0.15).min(1.);
                        let (p, r) = stance[who];
                        let o = r.place(who).transform_point3(p.head) + vec3(0., 0.42, 0.);
                        for n in 0..4 {
                            let d = a.t * 4.4 + n as f32 * TAU / 4.;
                            let p = vec3(d.cos() * 0.4, (a.t * 5. + d).sin() * 0.03, d.sin() * 0.3);
                            self.fx.star(o + p, 0.1 * k, a.t * 3. + d, col(GOLD))
                        }
                    }
                    Extra::Ghost(d) if u < d => {
                        let from = (s - 0.22).max(at);
                        let pts: Vec<Vec3> = (0..=12)
                            .map(|k| place(w, who, lerp(from, s, k as f32 / 12.)))
                            .collect();
                        self.fx.ribbon(
                            &pts,
                            0.7,
                            clear(HEROES[self.hero[who]].tint, 0.4 * (1. - u / d)),
                        )
                    }
                    Extra::Steam(d) if u < d + 0.5 => {
                        let (p, r) = stance[who];
                        let o = r.place(who).transform_point3(p.head) + vec3(0., 0.2, 0.1);
                        for n in 0..16 {
                            let f = (u - d * n as f32 / 16.) / 0.5;
                            if (0. ..1.).contains(&f) {
                                let d = 1. - 2. * (n % 2) as f32;
                                let p = o + vec3(d * (0.3 + 0.55 * f), 0.1 + 0.45 * f * f, 0.);
                                self.fx
                                    .puff(p, 0.1 + 0.17 * f, clear(SNOW, 0.95 * (1. - f * f)))
                            }
                        }
                    }
                    Extra::Toss(shot, hold) => {
                        let hand = |t| limb(w, who, t, Limb::Both) + vec3(0., 0.26, 0.);
                        let goal = w.blows.iter().find(|b| b.limb == Limb::Shot && b.t > at);
                        let gone = at + hold;
                        let Some(goal) = goal.filter(|_| s > gone) else {
                            thing(&mut self.fx, shot, hand(s), pop(u * 1.4), 0.);
                            continue;
                        };
                        let (from, to) = (hand(gone), mark(w, goal));
                        let f = (s - gone) / (goal.t - gone);
                        if f < 1. {
                            let p = from.lerp(to, f) + vec3(0., 1.2 * f * (1. - f), 0.);
                            thing(&mut self.fx, shot, p, 1., f * 9.)
                        } else {
                            pieces(&mut self.fx, shot, to, s - goal.t)
                        }
                    }
                    Extra::Stream(shot, l, d) if u < d + 0.4 => {
                        let goal = w.blows.iter().find(|b| b.limb == Limb::Shot && b.t > at);
                        let to = goal.map_or(foot(at), |b| mark(w, b));
                        let from = |t: f32| limb(w, who, t.min(at + d), l);
                        stream(&mut self.fx, shot, u, d, &|u| (from(at + u), to))
                    }
                    Extra::Fountain(shot, l, d) if u < d + 0.8 => {
                        let from = |t: f32| limb(w, who, t.min(at + d), l);
                        fountain(&mut self.fx, shot, u, d, &|u| from(at + u))
                    }
                    _ => {}
                }
            }
            if b.phase == Phase::Over {
                // Fireworks behind the last pose.
                for n in 0..9 {
                    let f = (s - w.peak - 0.45 * n as f32) / 1.2;
                    if !(0. ..1.).contains(&f) {
                        continue;
                    }
                    let h = |m: f32| hash(n as f32 * m + 0.7);
                    let o = vec3(-3.6 + 7.2 * h(3.1), 2.5 + 1.5 * h(5.7), -3.5);
                    let c = col([GOLD, 0xff9db0, 0x9fe0ff, 0xb6f0a8][n % 4]);
                    let far = 1.5 * (1. - (1. - f).powi(3));
                    self.fx.glow(
                        o,
                        far + 0.3,
                        Color {
                            a: 0.5 * (1. - f),
                            ..c
                        },
                    );
                    for k in 0..24 {
                        let d = TAU * k as f32 / 12.;
                        let far = far * [1., 0.55][k / 12];
                        let p = vec3(d.cos() * far, d.sin() * far - 0.7 * f * f, 0.);
                        self.fx.star(o + p, 0.17 * (1. - f * f), d + 5. * f, c)
                    }
                }
            }
        }
        let drag = [0, 1].map(|i| {
            // Ribbons and sash trail behind the way the body goes.
            let d = 1. - 2. * i as f32;
            let was = self.show.as_ref().map(|w| place(w, i, (s - 0.06).max(0.)));
            let go = was.map_or(Vec3::ZERO, |w| place_of(&stance[i].1, i) - w) * 3.2;
            let sway = 0.12 * (a.t * 2.3 + i as f32).sin();
            vec3(-go.x * d - 0.25, sway - go.y, 0.2 * sway).clamp_length_max(1.4)
        });
        let c = &self.cam;
        let off = vec3((a.t * 71.).sin(), (a.t * 93.).cos(), 0.) * shake.min(0.12);
        let cam = Cam {
            eye: c.eye + off,
            at: c.at + off,
            ..*c
        };
        self.bodies(a, &cam, hero, stance, drag, flash, glow)
    }
    /// Part of the damage that was dealt so far, for the one who takes it.
    fn landed(&self, s: f32) -> f32 {
        let blows = self.show.iter().flat_map(|w| &w.blows);
        blows
            .filter(|b| b.t <= s)
            .map(|b| b.share)
            .sum::<f32>()
            .min(1.)
    }
    fn hud(&mut self, b: &Bout, a: &Art, s: f32, dt: f32, held: bool) {
        let done = if matches!(b.phase, Phase::Act(_)) {
            self.landed(s)
        } else {
            1.
        };
        for i in 0..2 {
            let d = 1. - 2. * i as f32;
            let side = &b.side[i];
            let x = |n: f32| 640. - d * (640. - n);
            let hp = lerp(self.old[i], side.hp as f32, done);
            if self.trail[i] > hp {
                self.trail[i] = (self.trail[i] - dt * 34.).max(hp)
            } else {
                self.trail[i] = hp
            }
            let low = hp <= 30.;
            // Health runs out towards the middle of the screen.
            let bar = |n: f32, c: u32| {
                let w = 416. * (n / HP as f32).clamp(0., 1.);
                let left = if i == 0 { x(124.) } else { x(124.) - w };
                round(rect(left, 56., w, 25.), 11., col(c))
            };
            round(center(x(332.), 70.5, 428., 37.), 17., clear(INK, 0.35));
            round(center(x(332.), 68.5, 426., 35.), 17., col(SNOW));
            bar(HP as f32, 0xcfd9f0);
            bar(self.trail[i], 0xffb3a8);
            let pulse = low && (a.t * 7.).sin() > 0.;
            bar(
                hp,
                if pulse {
                    0xff7f8c
                } else if low {
                    0xffa0a0
                } else {
                    0x7fdcae
                },
            );
            shout(a, self.name(i), x(168.), 32., 36., SNOW);
            a.label(
                &((hp - 0.01).ceil() as i32).to_string(),
                x(516.),
                67.,
                44.,
                20.,
                INK,
            );
            draw_circle(x(66.), 68., 50., clear(INK, 0.35));
            draw_circle(x(66.), 66., 49., col(SNOW));
            draw_circle(x(66.), 66., 44., col([0xb9ecb4, 0xb9cdf8][i]));
            draw_texture_ex(
                self.face(self.hero[i]),
                x(66.) - 44.,
                22.,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(88., 88.)),
                    flip_x: false,
                    ..Default::default()
                },
            );
            round(center(x(66.), 113., 50., 25.), 12., col(INK));
            a.label(&format!("P{}", i + 1), x(66.), 112., 44., 19., SIDES[i]);
            // Three right answers fill the power for a special blow.
            for k in 0..POWER {
                let r = center(x(150. + 62. * k as f32), 99., 54., 13.);
                let full = side.power == POWER;
                let on = k < side.power;
                let beat = if full {
                    2. * (a.t * 9.).sin().abs()
                } else {
                    0.
                };
                round(
                    grow(r, 2.5 + beat),
                    9.,
                    col(if full { 0xff9d5c } else { SNOW }),
                );
                round(r, 6., col(if on { GOLD } else { 0xb9c6e4 }))
            }
            if side.combo > 1 {
                let f = 26. + 2. * (a.t * 8.).sin();
                a.flame(center(x(336.), 100., f, f));
                shout(a, &format!("x{}", side.combo), x(362.), 102., 22., SNOW)
            }
            if side.dodge {
                let r = center(x(452.), 101., 134., 25.);
                round(grow(r, 2.5), 15., col(SNOW));
                round(r, 12., col(MINT));
                a.label("Siap menghindar", x(452.), 100., 126., 16., INK)
            }
            for k in 0..STARS {
                let at = x(566. - 27. * k as f32);
                let won = side.stars > k;
                star(at, 34., 14., -0.31, col(INK));
                star(at, 34., 10., -0.31, col(if won { GOLD } else { SNOW }))
            }
        }
        // One clock for both: it burns from the two ends of the screen to the middle.
        let ask = b.phase == Phase::Ask;
        let tight = ask && b.left <= RUSH;
        let ring = if held {
            ICE
        } else if tight {
            0xff8296
        } else {
            SUN
        };
        let beat = if tight && !held {
            6. * (1. - b.left.fract()).powi(2)
        } else {
            0.
        };
        if ask {
            self.time += (b.left / LIMIT - self.time) * (1. - (-dt * 9.).exp());
            round(center(640., 9., 1262., 18.), 9., clear(INK, 0.45));
            round(center(640., 9., 1256., 12.), 6., col(SNOW));
            let c = if tight { ring } else { 0x7fdcae };
            round(center(640., 9., 1256. * self.time, 12.), 6., col(c))
        }
        draw_circle(640., 64., 52. + beat, clear(INK, 0.35));
        draw_circle(640., 62., 51. + beat, col(SNOW));
        draw_circle(640., 62., 45. + beat, col(ring));
        draw_circle(640., 62., 39. + beat / 2., col(PAPER));
        let (name, text) = match (ask, held) {
            (true, true) => ("Beku", b.left.ceil().to_string()),
            (true, _) if b.wait => ("Dengar", "...".into()),
            (true, _) => ("detik", b.left.ceil().to_string()),
            _ => ("Ronde", b.round.to_string()),
        };
        a.label(name, 640., 41., 60., 17., INK);
        a.label(&text, 640., 66., 66., 42. + beat, INK);
    }
    /// Comic words over the fight.
    fn words(&self, b: &Bout, a: &Art, s: f32) {
        let big = vec2(640., 250.);
        match b.phase {
            Phase::Intro => {
                let last = b.side.iter().all(|s| s.stars > 0);
                let text = if last {
                    "RONDE PENENTU".into()
                } else {
                    format!("RONDE {}", b.round)
                };
                flash(a, &text, big, 112., SUN, b.t - 0.15, 1.05);
                flash(a, "MULAI!", big, 128., SNOW, b.t - 1.3, 0.7)
            }
            Phase::Act(k) => self.cheer(b, a, k, s),
            Phase::Over => {
                let Some(i) = b.champ else { return };
                let end = self.show.as_ref().map_or(0., |w| w.peak);
                let name = format!("{} MENANG!", self.name(i).to_uppercase());
                let top = vec2(640., 104.);
                flash(a, &name, top, 100., SUN, b.t - 0.15, end - 0.25);
                let t = b.t - end;
                if t > 0. {
                    a.confetti(t);
                    lines(a, t, SIDES[i], (1. - t / 0.5).max(0.));
                    flash(a, "JUARA!", vec2(640., 624.), 150., SUN, t, 9.);
                    for k in 0..STARS {
                        let d = 2. * k as f32 - 1.;
                        let t = t - 0.2 - 0.15 * k as f32;
                        if t > 0. {
                            let r = pop(t) * (1. + 0.06 * (a.t * 6. + d).sin());
                            star(640. + d * 330., 624., 58. * r, -0.31, col(INK));
                            star(640. + d * 330., 624., 47. * r, -0.31, col(GOLD))
                        }
                    }
                }
            }
            Phase::Round => {
                let Some(i) = b.champ else { return };
                let text = format!("Ronde {} untuk {}!", b.round, self.name(i));
                flash(a, &text, vec2(640., 206.), 78., SUN, b.t - 0.1, 9.);
                for k in 0..STARS {
                    let t = b.t - 0.45 - 0.2 * k as f32;
                    let won = b.side[i].stars > k;
                    let new = k + 1 == b.side[i].stars;
                    let at = vec2(640. + (k as f32 - 0.5) * 84., 294.);
                    let grow = if new { pop(t.max(0.)) } else { 1. };
                    star(at.x, at.y, 44., -0.31, col(INK));
                    star(at.x, at.y, 35., -0.31, col(SNOW));
                    if won && t > 0. {
                        star(at.x, at.y, 35. * grow, -0.31, col(GOLD))
                    }
                }
            }
            _ => {}
        }
    }
    fn cheer(&self, b: &Bout, a: &Art, k: usize, s: f32) {
        let Some(w) = &self.show else { return };
        let see = |p: Vec3| {
            let p = spot(&self.cam, p, a.bounds);
            vec2(p.x.clamp(190., 1090.), p.y.clamp(210., 610.))
        };
        // Why this one may strike, so a quick right answer feels worth it.
        let note = |text: &str, c: u32| {
            let t = s - 0.08;
            if (0. ..1.15).contains(&t) {
                let w = 430. * smooth(t / 0.12) * smooth((1.15 - t) / 0.12);
                if w > 60. {
                    panel(center(640., 182., w, 46.), c)
                }
                if w > 400. {
                    a.label(text, 640., 181., 410., 30., INK)
                }
            }
        };
        match b.acts[k] {
            Act::Hit {
                who,
                seed,
                ult,
                dodged,
                dmg,
                ko,
            } => {
                let both = b.side.iter().all(|s| s.right == Some(true));
                let name = self.name(who);
                if !ult {
                    note(
                        &match (k, both) {
                            (0, true) => format!("{name} lebih cepat!"),
                            (0, _) => format!("{name} benar!"),
                            _ => format!("{name} membalas!"),
                        },
                        SIDES[who],
                    )
                } else if (0.1..1.6).contains(&s) {
                    lines(a, s, SIDES[who], 1.);
                    flash(
                        a,
                        "JURUS PAMUNGKAS!",
                        vec2(640., 600.),
                        100.,
                        SUN,
                        s - 0.25,
                        1.2,
                    )
                }
                let d = 1. - 2. * who as f32;
                // Blows that landed count up on the side of the attacker.
                let hits = w.blows.iter().filter(|b| b.t <= s && b.share > 0.);
                if let Some(last) = hits.clone().last().filter(|_| hits.clone().count() > 1) {
                    let n = hits.count();
                    let at = vec2(640. - d * 400., 300.);
                    if s < w.peak + 1.1 {
                        let size = 66. * (0.72 + 0.28 * pop(s - last.t));
                        shout(a, &format!("{n} pukulan!"), at.x, at.y, size, SUN)
                    }
                }
                let foe = 1 - who;
                let head = see(place(w, foe, w.peak) + vec3(0., 1.1, 0.));
                let t = s - w.peak;
                if dodged {
                    flash(a, "MELESET!", head, 84., SNOW, t, 1.);
                    return;
                }
                let word = BONK[seed as usize % BONK.len()];
                flash(
                    a,
                    word,
                    head + vec2(d * 60., -20.),
                    if ult { 118. } else { 88. },
                    SNOW,
                    t,
                    0.6,
                );
                let up = 60. * smooth(t / 0.9);
                let size = if ult { 92. } else { 72. };
                flash(
                    a,
                    &format!("-{dmg}"),
                    head + vec2(d * 150., 90. - up),
                    size,
                    0xff8f8f,
                    t - 0.12,
                    1.1,
                );
                if ko {
                    flash(a, "K.O.!", vec2(640., 270.), 190., SUN, t - 0.75, 9.)
                }
            }
            Act::Clash { .. } => {
                note("Sama-sama cepat!", SUN);
                flash(a, "BENTROK!", vec2(640., 250.), 128., SNOW, s - w.peak, 0.9)
            }
            Act::Slip { seed, mute } => {
                note(
                    match mute {
                        [true, true] => "Waktu habis!",
                        [false, false] => "Dua-duanya belum tepat",
                        _ => "Belum ada yang benar",
                    },
                    ICE,
                );
                if mute == [false; 2] {
                    flash(a, "Ups!", vec2(640., 260.), 120., SNOW, s - w.peak, 0.95)
                }
                for i in (0..2).filter(|&i| mute[i]) {
                    let text = GRR[(seed as usize / 8 + i * 2) % GRR.len()];
                    let head = see(place(w, i, s) + vec3(0., 1.1, 0.));
                    let shake = 5. * vec2((s * 61.).sin(), (s * 47.).cos());
                    let t = s - 0.5 - 0.12 * i as f32;
                    flash(a, text, head + shake + vec2(0., -30.), 84., SNOW, t, 1.3)
                }
            }
        }
    }
}
/// Rays from the edge that point at the middle.
fn lines(a: &Art, t: f32, c: u32, k: f32) {
    let step = (t * 18.).floor();
    let b = a.bounds;
    for n in 0..34 {
        let h = |m: f32| hash(step * 1.7 + n as f32 * m);
        let d = Vec2::from_angle(TAU * (n as f32 + h(3.1)) / 34.);
        let side = d.perp() * (6. + 16. * h(5.9));
        let far = b.center() + d * b.w;
        let near = b.center() + d * vec2(b.w * 0.36, b.h * 0.4) * (1. + 0.35 * h(7.7));
        draw_triangle(
            far + side,
            far - side,
            near,
            clear([SNOW, c][n % 2], 0.75 * k),
        )
    }
}
fn place_of(r: &Root, who: usize) -> Vec3 {
    r.place(who).transform_point3(vec3(0., 0.9, 0.))
}
/// Middle of a fighter at time `t` of the show.
fn place(w: &Show, who: usize, t: f32) -> Vec3 {
    place_of(&w.track[who].at(t).1, who)
}
fn limb(w: &Show, who: usize, t: f32, l: Limb) -> Vec3 {
    let (p, r) = w.track[who].at(t);
    r.place(who).transform_point3(p.tip(l))
}
/// Where a blow lands. A shot that misses comes down behind the other one.
fn mark(w: &Show, b: &Blow) -> Vec3 {
    let d = 1. - 2. * b.who as f32;
    if b.limb != Limb::Shot {
        limb(w, b.who, b.t, b.limb)
    } else if b.share > 0. {
        place(w, 1 - b.who, b.t) + vec3(-0.25 * d, 0.3, 0.)
    } else {
        vec3(2.7 * d, 0.2, 0.2)
    }
}
/// The egg and the durian, turned by `a`.
fn thing(fx: &mut Fx, shot: Shot, at: Vec3, k: f32, a: f32) {
    let turn = Quat::from_rotation_z(-a) * Quat::from_rotation_x(a * 0.4);
    if shot == Shot::Egg {
        // Two balls make an egg.
        fx.puff(at, 0.25 * k, col(0xfff3df));
        fx.puff(
            at + turn * vec3(0.03, 0.12, 0.) * k,
            0.19 * k,
            col(0xfff8ea),
        );
        return;
    }
    fx.rock(at, 0.21 * k, turn, col(0xb7cf62));
    for n in 0..14 {
        // Evenly spread spikes.
        let y = 1. - (2 * n + 1) as f32 / 14.;
        let (z, x) = (n as f32 * 2.4).sin_cos();
        let out = turn * vec3(x * (1. - y * y).sqrt(), y, z * (1. - y * y).sqrt());
        fx.rock(at + out * 0.21 * k, 0.07 * k, turn, col(0x8fb04a))
    }
}
/// What is left `u` seconds after it hit.
fn pieces(fx: &mut Fx, shot: Shot, at: Vec3, u: f32) {
    if u > 0.9 {
        return;
    }
    let fade = 1. - (u / 0.9).powi(3);
    for n in 0..14 {
        let h = |m: f32| hash(n as f32 * m + 0.3);
        let d = TAU * (n as f32 + h(3.7)) / 14.;
        let v = 0.9 + 1.5 * h(5.1);
        let p = at
            + vec3(
                d.cos() * v * u,
                (d.sin() * v + 1.5) * u - 5. * u * u,
                0.7 * h(7.9) * u,
            );
        let p = p.max(vec3(-9., 0.05, -9.));
        let turn = Quat::from_rotation_z(u * 9. + d) * Quat::from_rotation_x(d);
        let r = (0.05 + 0.05 * h(2.3)) * fade;
        match (shot, n % 3) {
            (Shot::Egg, 0) => fx.puff(p, r * 1.5, col(0xffc83d)),
            (Shot::Egg, _) => fx.rock(p, r, turn, col(0xfff3df)),
            (_, 0) => fx.puff(p, r * 1.3, col(0xfff0a6)),
            _ => fx.rock(p, r, turn, col(0x9dbd52)),
        }
    }
}
/// Sand, water, wind or a voice that flies from one point to another. `way` tells
/// where both are when a bit of it leaves, `u` seconds after the start.
fn stream(fx: &mut Fx, shot: Shot, u: f32, d: f32, way: &dyn Fn(f32) -> (Vec3, Vec3)) {
    const FLY: f32 = 0.3;
    if matches!(shot, Shot::Wind | Shot::Voice) {
        for n in 0..6 {
            let t0 = d * n as f32 / 6.;
            let f = (u - t0) / 0.4;
            if !(0. ..1.).contains(&f) {
                continue;
            }
            let (from, to) = way(t0);
            let go = to - from;
            let side = vec3(-go.y, go.x, 0.).normalize_or_zero();
            let voice = shot == Shot::Voice;
            let c = clear(
                if voice { [GOLD, 0xff9d5c][n % 2] } else { SNOW },
                1. - f * f * f,
            );
            let pts: Vec<Vec3> = (0..=14)
                .map(|k| {
                    let e = k as f32 / 7. - 1.;
                    if voice {
                        // Bows that grow on their way: ) ) )
                        let far = 0.25 + f * go.length();
                        let a = e * 0.8;
                        from + go.normalize_or_zero() * far * a.cos() + side * far * a.sin()
                    } else {
                        let at = f * 1.2 + e * 0.32;
                        let curl = 0.24 * (at * 7. + n as f32 * 2.1).sin();
                        let lane = 0.3 * (n as f32 - 2.5);
                        from + go * at + side * (curl + lane * 0.7) + vec3(0., 0., 0.4)
                    }
                })
                .collect();
            fx.ribbon(&pts, if voice { 0.3 } else { 0.16 }, c)
        }
        return;
    }
    let water = shot == Shot::Water;
    let many = if water { 60 } else { 30 };
    for n in 0..many {
        let t0 = d * n as f32 / many as f32;
        let f = (u - t0) / FLY;
        if !(0. ..1.25).contains(&f) {
            continue;
        }
        let h = |m: f32| hash(n as f32 * m + 0.7) - 0.5;
        let (from, to) = way(t0);
        let wide = if water { 0.34 } else { 0.75 };
        let off = vec3(0., h(3.1), h(5.3)) * wide * f;
        let p = from.lerp(to, f) + vec3(0., 1.1 * f * (1. - f), 0.) + off;
        let r = (if water { 0.13 } else { 0.09 } + 0.05 * h(9.7))
            * (0.7 + 0.6 * f)
            * (1.25 - f).min(0.25)
            * 4.;
        fx.puff(p, r, col(grain(shot, n)))
    }
}
fn grain(shot: Shot, n: usize) -> u32 {
    match shot {
        Shot::Sand => [0xf3d79b, 0xe8c27c, 0xfbe7bd][n % 3],
        _ => [0x8fd8ff, 0xc9efff, 0x6cc4f7][n % 3],
    }
}
/// The same for joy: it goes up and falls down again.
fn fountain(fx: &mut Fx, shot: Shot, u: f32, d: f32, from: &dyn Fn(f32) -> Vec3) {
    if matches!(shot, Shot::Wind | Shot::Voice) {
        for n in 0..5 {
            let t0 = d * n as f32 / 5.;
            let f = (u - t0) / 0.7;
            if !(0. ..1.).contains(&f) {
                continue;
            }
            let o = from(t0);
            let voice = shot == Shot::Voice;
            let c = clear(
                if voice { [GOLD, 0xff9d5c][n % 2] } else { SNOW },
                1. - f * f,
            );
            let pts: Vec<Vec3> = (0..=24)
                .map(|k| {
                    let a = k as f32 / 24. * TAU * if voice { 1. } else { 0.8 };
                    let (y, x) = (a + n as f32).sin_cos();
                    if voice {
                        o + vec3(x, y, 0.3) * (0.3 + 1.6 * f)
                    } else {
                        vec3(o.x, 0.1, o.z) + vec3(x * (0.5 + f), 1.5 * f, y * (0.5 + f))
                    }
                })
                .collect();
            fx.ribbon(&pts, if voice { 0.26 } else { 0.14 }, c)
        }
        return;
    }
    let many = 44;
    for n in 0..many {
        let t0 = d * n as f32 / many as f32;
        let f = (u - t0) / 0.8;
        if !(0. ..1.).contains(&f) {
            continue;
        }
        let h = |m: f32| hash(n as f32 * m + 0.7) - 0.5;
        let water = shot == Shot::Water;
        let o = from(t0) + vec3(0., if water { 0.55 } else { 0. }, 0.);
        let up = if water { 3.4 } else { 2.6 };
        let p = o + vec3(
            2. * h(3.1) * f,
            up * f * (1. - f) - 0.9 * f * f,
            1.4 * h(5.3) * f,
        );
        fx.puff(
            p,
            (0.08 + 0.05 * h(9.7)) * (1. - f * f * 0.7),
            col(grain(shot, n)),
        )
    }
}
/// One player's question, answers and help. `low` pushes it off the screen.
fn question(g: &mut Game, a: &Art, i: usize, card: &Card, tall: f32, low: f32) {
    let Some(b) = &g.bout else { return };
    let side = b.side[i];
    let tight = b.left <= RUSH;
    let q = &g.player[i].q;
    let x = 328. + 624. * i as f32;
    let (w, left) = (606., x - 303.);
    let top = 712. - tall + low;
    a.look.set(g.looks(Some(i)));
    let done = side.right.is_some();
    let win = side.right == Some(true);
    let body = rect(left, top, w, tall);
    if done {
        round(grow(body, 8.), 30., col(if win { MINT } else { ROSE }))
    } else if tight {
        let beat = 4. * (a.t * 9.).sin().abs();
        round(grow(body, 5. + beat), 30., col(SUN))
    }
    panel(body, PAPER);
    let tint = match side.right {
        Some(true) => MINT,
        Some(false) => ROSE,
        None => SIDES[i],
    };
    round(rect(left, top, w, 38.), 20., col(tint));
    draw_rectangle(left, top + 18., w, 20., col(tint));
    round(center(left + 70., top + 19., 122., 28.), 14., col(INK));
    let who = format!("P{}   {}", i + 1, HEROES[g.hero[i]].name);
    a.label(&who, left + 70., top + 18., 114., 19., SIDES[i]);
    // What the other card needs more goes to the picture, or else to the text.
    let spare = tall - card.tall();
    let (mut ask, mut pic) = (card.ask, card.pic);
    *if pic > 0. { &mut pic } else { &mut ask } += spare;
    let y = top + 50.;
    let (words, view) = if card.side {
        (
            rect(x + 16., y, 270., pic),
            rect(left + 14., y, 292., pic - 6.),
        )
    } else {
        (
            rect(left + 16., y, w - 32., ask),
            rect(left + 14., y + ask, w - 28., pic - 6.),
        )
    };
    let all = rect(left + 14., y, w - 28., ask + pic - 6.);
    let v = &q.visual;
    let seen = card.side
        || q.pins()
        || v["pin"].is_object()
        || v["route"].is_array()
        || v["peraga"].is_object();
    let mut hit = None;
    if side.right == Some(false) {
        // Reading why comes first now. Only pictures stay, they are part of it.
        let mut r = if seen { words } else { all };
        if seen {
            let more = (70. - r.h).max(0.);
            r.h += more;
            let view = rect(view.x, view.y + more, view.w, view.h - more);
            play::visual(a, g, i, view);
        }
        round(r, 14., col(0xfff3cc));
        a.text(&q.explain, grow(r, -8.), 27., INK, false)
    } else {
        a.text(&q.text, words, 28., INK, true);
        if let Some(s) = q.visual["prompt"].as_str() {
            let sum = s
                .chars()
                .all(|c| c.is_ascii_digit() || " .,()+-−–×÷:=?/·%".contains(c));
            round(view, 16., col(if sum { 0x4f9d8e } else { ICE }));
            let size = if s.chars().count() < 14 { 54. } else { 31. };
            a.text(
                s,
                grow(view, -8.),
                size,
                if sum { SNOW } else { INK },
                false,
            )
        } else if pic > 0. {
            hit = play::visual(a, g, i, view)
        }
    }
    let n = card.wide;
    let step = (w - 20.) / n as f32;
    let first = top + tall - 9. - (4 / n) as f32 * (card.row + 9.);
    for k in 0..4 {
        let x = left + 14. + (k % n) as f32 * step;
        let y = first + (k / n) as f32 * (card.row + 9.);
        if play::choice(g, a, i, k, rect(x, y, step - 8., card.row), done) {
            hit = Some(k)
        }
    }
    if done {
        let both = g
            .bout
            .as_ref()
            .is_some_and(|b| b.side.iter().all(|s| s.right.is_some()));
        let text = match (win, g.player[i].chosen) {
            (true, _) if both => "Benar!",
            (true, _) => "Benar! Siap menyerang...",
            (_, None) => "Waktu habis!",
            _ => "Belum tepat, baca dulu ya",
        };
        a.label(text, x + 65., top + 18., 430., 23., INK);
        return;
    }
    if low < 1. && play::aids(g, a, i, center(x + 65., top + 19., 456., 28.), all) {
        return;
    }
    if let Some(k) = hit.filter(|_| low < 1.) {
        if g.kb {
            g.answer(i, Some(k))
        } else if !g.player[i].hidden.contains(&k) {
            g.player[i].cursor = k;
            g.player[i].aim = None;
            g.player[i].moved = true
        }
    }
}
